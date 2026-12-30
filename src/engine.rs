//! Voice model runner. Detects the voice type from the graph inputs:
//! Piper VITS (`input`, `input_lengths`, `scales`) or tiny-voca
//! (`tokens`, `stress`, `voice`, `speed`, `pitch_shift`, `pitch_range`).

use crate::g2p::{self, Style, Word};
use crate::normalize::{pause_ms, sentences, Normalizer, Token};
use crate::subtitles::{self, Cue};
use rten::{Model, NodeId, ValueOrView};
use rten_tensor::prelude::*;
use rten_tensor::NdTensor;
use serde_json::Value as Json;
use std::collections::HashMap;

enum Kind {
    Piper {
        ids: HashMap<char, Vec<i32>>,
        noise: f32,
        length: f32,
        noise_w: f32,
        speakers: i64,
    },
    TinyVoca {
        ids: HashMap<String, i32>,
    },
}

/// Loaded voice, ready to turn Sinhala text into PCM samples.
pub struct Tts {
    model: Model,
    kind: Kind,
    /// Output sample rate in Hz, from the voice config.
    pub sample_rate: u32,
    /// Text normalizer and pronunciation lexicon used before phonemes.
    pub normalizer: Normalizer,
    /// 1.0 = as trained, larger is faster.
    pub speed: f32,
    /// 1.0 = the loudness after peak normalisation, 0.0 = silence.
    pub volume: f32,
    /// Piper only. 0 = flat and repeatable, 0.667 = Piper's default.
    pub expressiveness: Option<f32>,
    /// Speaker index for multi-speaker voices. Single-speaker voices use 0.
    pub voice: i32,
    /// 1.0 = unchanged. tiny-voca maps this onto `pitch_shift`; Piper uses a duration-preserving pitch shift.
    pub pitch: f32,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

impl Tts {
    /// Load a Piper or Sinhala tiny-voca voice from ONNX bytes and its JSON config.
    pub fn new(model: Vec<u8>, config: &str) -> Result<Self, String> {
        let cfg: Json = serde_json::from_str(config).map_err(|e| format!("voice config: {e}"))?;
        let model = Model::load(model).map_err(|e| format!("voice model: {e}"))?;
        let (kind, sample_rate) =
            if model.find_node("tokens").is_some() && cfg["symbols"].is_array() {
                let ids: HashMap<String, i32> = cfg["symbols"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .enumerate()
                    .filter_map(|(i, s)| Some((s.as_str()?.to_string(), i as i32)))
                    .collect();
                // A stock tiny-voca voice is English and has no Sinhala phonemes.
                let missing: Vec<_> = ["ʈ", "ɖ", "ɭ", "aː"]
                    .into_iter()
                    .filter(|s| !ids.contains_key(*s))
                    .collect();
                if !missing.is_empty() {
                    return Err(format!(
                        "this tiny-voca voice was not trained for Sinhala: it has no {}",
                        missing.join(" ")
                    ));
                }
                (Kind::TinyVoca { ids }, cfg["sample_rate"].as_u64())
            } else {
                let map = cfg["phoneme_id_map"]
                    .as_object()
                    .ok_or("config has no phoneme_id_map (is this a Piper .onnx.json?)")?;
                let ids = map
                    .iter()
                    .filter_map(|(k, v)| {
                        let list = v
                            .as_array()?
                            .iter()
                            .filter_map(|n| n.as_i64().map(|n| n as i32))
                            .collect();
                        Some((k.chars().next()?, list))
                    })
                    .collect();
                let inf = |k: &str, d: f64| cfg["inference"][k].as_f64().unwrap_or(d) as f32;
                (
                    Kind::Piper {
                        ids,
                        noise: inf("noise_scale", 0.667),
                        length: inf("length_scale", 1.0),
                        noise_w: inf("noise_w", 0.8),
                        speakers: cfg["num_speakers"].as_i64().unwrap_or(1),
                    },
                    cfg["audio"]["sample_rate"].as_u64(),
                )
            };
        let first = if matches!(kind, Kind::Piper { .. }) {
            "input_lengths"
        } else {
            "tokens"
        };
        if model.find_node(first).is_none() {
            return Err("the .onnx and .json files are not from the same voice".into());
        }
        Ok(Self {
            model,
            kind,
            sample_rate: sample_rate.ok_or("config has no sample rate")? as u32,
            normalizer: Normalizer::default(),
            speed: 1.0,
            volume: 1.0,
            expressiveness: None,
            voice: 0,
            pitch: 1.0,
        })
    }

    pub(crate) fn style(&self) -> Style {
        match self.kind {
            Kind::Piper { .. } => Style::Espeak,
            Kind::TinyVoca { .. } => Style::Natural,
        }
    }

    /// Sentences ready for [`Self::speak`], and Latin words that will be skipped.
    pub fn plan(&self, text: &str) -> (Vec<Vec<Token>>, Vec<String>) {
        let (tokens, unknown) = self.normalizer.tokens(text);
        (sentences(tokens), unknown)
    }

    /// Phoneme string for one planned sentence, in the style this voice expects.
    pub fn ipa(&self, sentence: &[Token]) -> String {
        ipa_with(sentence, self.style(), Some(&self.normalizer))
    }

    /// Silence to insert after `sentence`, in milliseconds.
    pub fn pause_ms(&self, sentence: &[Token]) -> u32 {
        pause_ms(sentence)
    }

    /// Teach a pronunciation used by later [`Self::plan`] and [`Self::synthesize`] calls.
    pub fn add_word(&mut self, word: &str, sinhala: &str) {
        self.normalizer.add_word(word, sinhala);
    }

    /// Turn romanised Sinhala (Singlish) reading on or off. Off by default.
    pub fn set_singlish(&mut self, on: bool) {
        self.normalizer.singlish = on;
    }

    /// Spell leftover unknown Latin words with letter names. Off by default.
    pub fn set_spell_unknown(&mut self, on: bool) {
        self.normalizer.spell_unknown = on;
    }

    /// Pin the IPA phonemes of a written word.
    pub fn add_phonemes(&mut self, word: &str, ipa: &str) {
        self.normalizer.add_phonemes(word, ipa);
    }

    /// Drop a phoneme override.
    pub fn remove_phonemes(&mut self, word: &str) {
        self.normalizer.remove_phonemes(word);
    }

    /// Remove a taught pronunciation, restoring a built-in word if there is one.
    pub fn remove_word(&mut self, word: &str) {
        self.normalizer.remove_word(word);
    }

    /// Current lexicon entries as `(written, spoken)` pairs.
    pub fn words(&self) -> Vec<(String, String)> {
        self.normalizer.words()
    }

    /// Speak one planned sentence and return mono PCM samples.
    /// In-sentence commas get a short pause even when the sentence is not split.
    pub fn speak(&self, sentence: &[Token]) -> Result<Vec<f32>, String> {
        let mut out = Vec::new();
        let mut start = 0;
        let mut rate = 1.0f32;
        for (i, token) in sentence.iter().enumerate() {
            let last = i + 1 == sentence.len();
            let comma = matches!(token, Token::Mark(',')) && !last;
            let split = comma || matches!(token, Token::Rate(_));
            if split {
                let end = if comma { i + 1 } else { i };
                if start < end {
                    out.extend(self.speak_clause(&sentence[start..end], rate)?);
                    if comma {
                        let pause = self.sample_rate as usize
                            * crate::normalize::COMMA_PAUSE_MS as usize
                            / 1000;
                        out.extend(std::iter::repeat_n(0.0, pause));
                    }
                }
                if let Token::Rate(value) = token {
                    rate = *value;
                }
                start = i + 1;
            }
        }
        if start < sentence.len() {
            out.extend(self.speak_clause(&sentence[start..], rate)?);
        } else if out.is_empty() {
            out.extend(self.speak_clause(sentence, 1.0)?);
        }
        Ok(out)
    }

    fn speak_clause(&self, sentence: &[Token], rate: f32) -> Result<Vec<f32>, String> {
        let speed = (self.speed * rate).clamp(0.4, 2.5);
        match &self.kind {
            Kind::Piper {
                ids,
                noise,
                length,
                noise_w,
                speakers,
            } => {
                let id = |c: char| ids.get(&c).map(|v| v.as_slice()).unwrap_or(&[]);
                let mut x: Vec<i32> = [id('^'), id('_')].concat();
                let spoken = self.ipa(sentence);
                self.check_override_symbols(sentence, &spoken)?;
                for c in spoken.chars() {
                    if let Some(v) = ids.get(&c) {
                        x.extend(v);
                        x.extend(id('_'));
                    }
                }
                x.extend(id('$'));
                let n = x.len();
                let scale = self.expressiveness.map(|e| e.clamp(0.0, 1.0));
                let (a, w) = match scale {
                    Some(e) => (e, e * noise_w / noise.max(1e-3)),
                    None => (*noise, *noise_w),
                };
                let mut inputs: Vec<(NodeId, ValueOrView)> = vec![
                    (self.node("input")?, NdTensor::from_data([1, n], x).into()),
                    (
                        self.node("input_lengths")?,
                        NdTensor::from_data([1], vec![n as i32]).into(),
                    ),
                    (
                        self.node("scales")?,
                        NdTensor::from_data([3], vec![a, length / speed, w]).into(),
                    ),
                ];
                if *speakers > 1 {
                    inputs.push((
                        self.node("sid")?,
                        NdTensor::from_data([1], vec![self.voice]).into(),
                    ));
                }
                self.run(inputs)
            }
            Kind::TinyVoca { ids } => {
                let spoken = self.ipa(sentence);
                self.check_override_symbols(sentence, &spoken)?;
                let (x, stress) = tiny_voca_tokens(sentence, ids, &self.normalizer)?;
                let n = x.len();
                let one = |v: f32| NdTensor::from_data([1], vec![v]);
                self.run(vec![
                    (self.node("tokens")?, NdTensor::from_data([1, n], x).into()),
                    (
                        self.node("stress")?,
                        NdTensor::from_data([1, n], stress).into(),
                    ),
                    (
                        self.node("voice")?,
                        NdTensor::from_data([1], vec![self.voice]).into(),
                    ),
                    (self.node("speed")?, one(speed).into()),
                    (
                        self.node("pitch_shift")?,
                        one(pitch_shift(self.pitch)).into(),
                    ),
                    (self.node("pitch_range")?, one(1.0).into()),
                ])
            }
        }
    }

    fn node(&self, name: &str) -> Result<NodeId, String> {
        self.model.node_id(name).map_err(err)
    }

    fn run(&self, inputs: Vec<(NodeId, ValueOrView)>) -> Result<Vec<f32>, String> {
        let out = self.model.output_ids()[0];
        let mut result = self.model.run(inputs, &[out], None).map_err(err)?;
        let audio: rten_tensor::Tensor<f32> = result
            .remove(0)
            .try_into()
            .map_err(|_| "voice returned no audio")?;
        let mut audio = audio.to_vec();
        if audio.iter().any(|v| !v.is_finite()) {
            return Err("voice returned invalid audio".into());
        }
        // Even loudness between sentences, without boosting near-silence.
        let peak = audio.iter().fold(0f32, |m, v| m.max(v.abs()));
        if peak > 0.05 {
            audio.iter_mut().for_each(|v| *v *= 0.9 / peak);
        }
        let volume = self.volume.clamp(0.0, 2.0);
        if volume != 1.0 {
            audio
                .iter_mut()
                .for_each(|v| *v = (*v * volume).clamp(-1.0, 1.0));
        }
        // Piper has no pitch input. Resample, then stretch back to the original length.
        if matches!(self.kind, Kind::Piper { .. }) {
            audio = shift_pitch(&audio, self.pitch);
        }
        Ok(audio)
    }

    /// Whole text to one waveform, with pauses that follow the punctuation.
    pub fn synthesize(&self, text: &str) -> Result<Vec<f32>, String> {
        Ok(self.synthesize_timed(text)?.0)
    }

    /// Synthesize `text` and return the waveform plus sentence cues.
    pub fn synthesize_timed(&self, text: &str) -> Result<(Vec<f32>, Vec<Cue>), String> {
        let mut out = Vec::new();
        let mut cues = Vec::new();
        for s in self.plan(text).0 {
            let start = samples_to_ms(out.len(), self.sample_rate);
            let audio = self.speak(&s)?;
            out.extend(audio);
            let spoken_end = samples_to_ms(out.len(), self.sample_rate);
            let pause = self.sample_rate as usize * pause_ms(&s) as usize / 1000;
            out.extend(std::iter::repeat_n(0.0, pause));
            let label = sentence_label(&s);
            if !label.is_empty() {
                cues.push(Cue {
                    start_ms: start,
                    end_ms: spoken_end.max(start),
                    text: label,
                });
            }
        }
        Ok((out, cues))
    }

    /// SRT or WebVTT for `text`, timed from a fresh synthesis.
    pub fn subtitles(&self, text: &str, format: subtitles::Format) -> Result<String, String> {
        let (_, cues) = self.synthesize_timed(text)?;
        Ok(subtitles::format(&cues, format))
    }

    fn check_override_symbols(&self, sentence: &[Token], spoken: &str) -> Result<(), String> {
        let used = sentence.iter().any(|token| match token {
            Token::Word(word) => self.normalizer.phonemes_for(word).is_some(),
            _ => false,
        });
        if !used {
            return Ok(());
        }
        match &self.kind {
            Kind::Piper { ids, .. } => {
                for c in spoken.chars() {
                    if matches!(c, 'ˈ' | 'ˌ' | ' ' | '.' | ',' | '?' | '!' | ';' | ':') {
                        continue;
                    }
                    if !ids.contains_key(&c) {
                        return Err(format!("voice has no phoneme symbol {c}"));
                    }
                }
            }
            Kind::TinyVoca { ids } => {
                for word in sentence {
                    let Token::Word(text) = word else {
                        continue;
                    };
                    let Some(ipa) = self.normalizer.phonemes_for(text) else {
                        continue;
                    };
                    for part in ipa.split_whitespace() {
                        let bare: String =
                            part.chars().filter(|c| *c != 'ˈ' && *c != 'ˌ').collect();
                        if !bare.is_empty() && !ids.contains_key(&bare) {
                            return Err(format!("voice has no phoneme symbol {bare}"));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

fn samples_to_ms(samples: usize, sample_rate: u32) -> u32 {
    if sample_rate == 0 {
        return 0;
    }
    ((samples as u64 * 1000) / sample_rate as u64) as u32
}

fn sentence_label(sentence: &[Token]) -> String {
    sentence
        .iter()
        .filter_map(|token| match token {
            Token::Word(word) => Some(word.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// tiny-voca `pitch_shift` is added to log F0. `ln(pitch)` keeps 1.0 unchanged.
pub fn pitch_shift(pitch: f32) -> f32 {
    pitch.clamp(0.5, 2.0).ln()
}

/// Raise or lower pitch while keeping duration.
///
/// Piper has no pitch input. The waveform is time-stretched with WSOLA, which
/// keeps pitch, and then resampled back to the original length, which moves
/// pitch by the requested factor. Formants move with the pitch.
pub fn shift_pitch(audio: &[f32], pitch: f32) -> Vec<f32> {
    let pitch = pitch.clamp(0.5, 2.0);
    if audio.is_empty() || (pitch - 1.0).abs() < 0.001 {
        return audio.to_vec();
    }
    let stretched = time_stretch(audio, pitch);
    resample(&stretched, audio.len())
}

/// Change duration by factor while keeping pitch, using waveform-similarity
/// overlap-add. A factor above 1 makes the audio longer.
fn time_stretch(audio: &[f32], factor: f32) -> Vec<f32> {
    let n = audio.len();
    if n < 128 || (factor - 1.0).abs() < 0.001 {
        return audio.to_vec();
    }
    let frame = if n >= 2048 { 1024 } else { (n / 2).max(128) };
    let hop_s = (frame / 2).max(1);
    let hop_a = hop_s as f32 / factor;
    let search = 256usize;
    let window: Vec<f32> = (0..frame)
        .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (frame - 1) as f32).cos())
        .collect();
    let out_len = ((n as f32) * factor).round().max(1.0) as usize;
    let mut out = vec![0.0f32; out_len + frame];
    let mut norm = vec![0.0f32; out_len + frame];
    let mut pos_out = 0usize;
    let mut prev_in = 0usize;
    let mut k = 0usize;
    while pos_out < out_len {
        let target = (k as f32 * hop_a).round() as usize;
        let best = if k == 0 {
            0
        } else {
            let lo = target.saturating_sub(search);
            let hi = (target + search).min(n.saturating_sub(1));
            let overlap = frame.saturating_sub(hop_s);
            let mut best = target.min(n.saturating_sub(1));
            let mut best_score = f32::NEG_INFINITY;
            let mut cand = lo;
            while cand <= hi {
                let mut score = 0.0f32;
                let mut i = 0usize;
                while i < overlap {
                    let a_idx = prev_in + hop_s + i;
                    let b_idx = cand + i;
                    if a_idx >= n || b_idx >= n {
                        break;
                    }
                    score += audio[a_idx] * audio[b_idx];
                    i += 4;
                }
                if score > best_score {
                    best_score = score;
                    best = cand;
                }
                cand += 2;
            }
            best
        };
        for (i, &w) in window.iter().enumerate() {
            let src = best + i;
            let dst = pos_out + i;
            if src >= n || dst >= out.len() {
                break;
            }
            out[dst] += audio[src] * w;
            norm[dst] += w;
        }
        prev_in = best;
        pos_out += hop_s;
        k += 1;
    }
    (0..out_len)
        .map(|i| {
            if norm[i] > 1e-6 {
                out[i] / norm[i]
            } else {
                0.0
            }
        })
        .collect()
}

fn resample(input: &[f32], out_len: usize) -> Vec<f32> {
    if input.is_empty() || out_len == 0 {
        return Vec::new();
    }
    if input.len() == 1 || out_len == 1 {
        return vec![input[0]; out_len];
    }
    let scale = (input.len() - 1) as f32 / (out_len - 1) as f32;
    (0..out_len)
        .map(|i| {
            let src = i as f32 * scale;
            let j = src.floor() as usize;
            let frac = src - j as f32;
            let a = input[j.min(input.len() - 1)];
            let b = input[(j + 1).min(input.len() - 1)];
            a + (b - a) * frac
        })
        .collect()
}

/// Scale PCM samples by `volume`, clamped to 0.0–2.0. Used by tests and callers
/// that already hold a waveform.
pub fn apply_volume(audio: &mut [f32], volume: f32) {
    let volume = volume.clamp(0.0, 2.0);
    if volume != 1.0 {
        audio
            .iter_mut()
            .for_each(|v| *v = (*v * volume).clamp(-1.0, 1.0));
    }
}

pub fn ipa(sentence: &[Token], style: Style) -> String {
    ipa_with(sentence, style, None)
}

/// Phonemes for `sentence`, honouring any IPA overrides on `normalizer`.
pub fn ipa_with(sentence: &[Token], style: Style, normalizer: Option<&Normalizer>) -> String {
    let mut s = String::new();
    for t in sentence {
        match t {
            Token::Word(w) => {
                if let Some(ipa) = normalizer.and_then(|n| n.phonemes_for(w)) {
                    if !s.is_empty() {
                        s.push(' ');
                    }
                    s.push_str(ipa);
                    continue;
                }
                let words = g2p::word(w, style);
                if words.is_empty() {
                    continue;
                }
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push_str(&g2p::to_ipa(&words));
            }
            Token::Mark('\n') => s.push('.'),
            Token::Break(_) | Token::Rate(_) => {}
            Token::Mark(c) => s.push(*c),
        }
    }
    s
}

/// tiny-voca's token layout: <bos> phones, <sp> between words, marks, <eos>.
fn tiny_voca_tokens(
    sentence: &[Token],
    ids: &HashMap<String, i32>,
    normalizer: &Normalizer,
) -> Result<(Vec<i32>, Vec<i32>), String> {
    let id = |s: &str| {
        ids.get(s)
            .copied()
            .ok_or(format!("voice has no symbol {s}"))
    };
    let (mut x, mut stress, mut after_phone) = (vec![id("<bos>")?], vec![0], false);
    for t in sentence {
        match t {
            Token::Word(w) => {
                if let Some(ipa) = normalizer.phonemes_for(w) {
                    if after_phone {
                        x.push(id("<sp>")?);
                        stress.push(0);
                    }
                    for part in ipa.split_whitespace() {
                        let bare: String =
                            part.chars().filter(|c| *c != 'ˈ' && *c != 'ˌ').collect();
                        if bare.is_empty() {
                            continue;
                        }
                        x.push(id(&bare)?);
                        stress.push(if part.contains('ˈ') { 1 } else { 0 });
                    }
                    after_phone = true;
                    continue;
                }
                let words: Vec<Word> = g2p::word(w, Style::Natural);
                for p in words {
                    if after_phone {
                        x.push(id("<sp>")?);
                        stress.push(0);
                    }
                    for phone in p {
                        x.push(id(phone.ipa)?);
                        stress.push(phone.stress as i32);
                    }
                    after_phone = true;
                }
            }
            Token::Break(_) | Token::Rate(_) => {}
            Token::Mark(c) => {
                x.push(id(&c.to_string())?);
                stress.push(0);
                after_phone = false;
            }
        }
    }
    x.push(id("<eos>")?);
    stress.push(0);
    Ok((x, stress))
}

/// Word start and end times for one spoken sentence, in milliseconds.
/// Durations follow each word's phoneme length. The times are estimates.
pub fn word_timings(
    sentence: &[Token],
    duration_ms: u32,
    style: Style,
    normalizer: Option<&Normalizer>,
) -> Vec<(String, u32, u32)> {
    let words: Vec<(String, usize)> = sentence
        .iter()
        .filter_map(|token| match token {
            Token::Word(word) => {
                let ipa = ipa_with(std::slice::from_ref(token), style, normalizer);
                let weight = ipa.chars().filter(|c| !c.is_whitespace()).count().max(1);
                Some((word.clone(), weight))
            }
            _ => None,
        })
        .collect();
    if words.is_empty() || duration_ms == 0 {
        return Vec::new();
    }
    let total: usize = words.iter().map(|(_, weight)| *weight).sum();
    let mut at = 0u32;
    let mut out = Vec::new();
    for (i, (word, weight)) in words.iter().enumerate() {
        let end = if i + 1 == words.len() {
            duration_ms
        } else {
            at + ((duration_ms as u64 * *weight as u64) / total as u64) as u32
        };
        out.push((word.clone(), at, end.max(at)));
        at = end;
    }
    out
}
