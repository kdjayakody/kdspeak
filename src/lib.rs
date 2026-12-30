//! Sinhala text-to-speech on any CPU, in pure Rust.
//!
//! KDSpeak turns Sinhala (and mixed Sinhala-English) text into speech with a
//! Piper or tiny-voca ONNX voice. Synthesis stays on the caller's machine.
//!
//! ```no_run
//! use kdspeak::engine::Tts;
//!
//! let mut tts = Tts::new(
//!     std::fs::read("voice.onnx")?,
//!     std::fs::read_to_string("voice.onnx.json")?,
//! )?;
//! tts.speed = 1.0;
//! tts.volume = 1.0;
//! let audio = tts.synthesize("ආයුබෝවන්")?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! The same engine builds to WebAssembly; see the `KDSpeak` class in the
//! browser bindings.

pub mod chapters;
pub mod engine;
pub mod eval;
pub mod g2p;
pub mod normalize;
pub mod ssml;
pub mod subtitles;
pub mod tamil;

#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
pub mod wav;

#[cfg(not(target_arch = "wasm32"))]
pub mod ffi;
#[cfg(not(target_arch = "wasm32"))]
pub mod serve;

#[cfg(target_arch = "wasm32")]
mod wasm {
    use crate::engine::Tts;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub struct KDSpeak(Tts);

    #[wasm_bindgen]
    impl KDSpeak {
        /// `model`: bytes of the .onnx file. `config`: text of its .json file.
        #[wasm_bindgen(constructor)]
        pub fn new(model: Vec<u8>, config: &str) -> Result<KDSpeak, String> {
            Tts::new(model, config).map(KDSpeak)
        }

        #[wasm_bindgen(getter, js_name = sampleRate)]
        pub fn sample_rate(&self) -> u32 {
            self.0.sample_rate
        }

        #[wasm_bindgen(setter)]
        pub fn set_speed(&mut self, v: f32) {
            self.0.speed = v;
        }

        #[wasm_bindgen(setter)]
        pub fn set_volume(&mut self, v: f32) {
            self.0.volume = v;
        }

        #[wasm_bindgen(setter)]
        pub fn set_pitch(&mut self, v: f32) {
            self.0.pitch = v;
        }

        #[wasm_bindgen(setter)]
        pub fn set_expressiveness(&mut self, v: f32) {
            self.0.expressiveness = Some(v);
        }

        /// Silence after sentence `index`, in milliseconds.
        #[wasm_bindgen(js_name = sentencePause)]
        pub fn sentence_pause(&self, text: &str, index: usize) -> u32 {
            self.0
                .plan(text)
                .0
                .get(index)
                .map(|s| self.0.pause_ms(s))
                .unwrap_or(220)
        }

        /// How many sentences `text` has; speak them one at a time to stream.
        #[wasm_bindgen(js_name = sentenceCount)]
        pub fn sentence_count(&self, text: &str) -> usize {
            self.0.plan(text).0.len()
        }

        #[wasm_bindgen(js_name = speakSentence)]
        pub fn speak_sentence(&self, text: &str, index: usize) -> Result<Vec<f32>, String> {
            let plan = self.0.plan(text).0;
            self.0.speak(plan.get(index).ok_or("no such sentence")?)
        }

        pub fn synthesize(&self, text: &str) -> Result<Vec<f32>, String> {
            self.0.synthesize(text)
        }

        /// The phonemes the voice is given, for checking a pronunciation.
        pub fn phonemes(&self, text: &str) -> String {
            self.0
                .plan(text)
                .0
                .iter()
                .map(|s| self.0.ipa(s))
                .collect::<Vec<_>>()
                .join("\n")
        }

        /// English words with no known Sinhala spelling; these are not spoken.
        #[wasm_bindgen(js_name = skippedWords)]
        pub fn skipped_words(&self, text: &str) -> Vec<String> {
            self.0.plan(text).1
        }

        /// Teach a pronunciation: addWord("Colombo", "කලම්බෝ").
        #[wasm_bindgen(js_name = addWord)]
        pub fn add_word(&mut self, word: &str, sinhala: &str) {
            self.0.add_word(word, sinhala);
        }

        /// Drop a taught pronunciation. Built-in words go back to their default spelling.
        #[wasm_bindgen(js_name = removeWord)]
        pub fn remove_word(&mut self, word: &str) {
            self.0.remove_word(word);
        }

        /// Current lexicon as a JSON object of word to Sinhala spelling.
        #[wasm_bindgen(js_name = lexiconJson)]
        pub fn lexicon_json(&self) -> String {
            let map: std::collections::BTreeMap<_, _> = self.0.words().into_iter().collect();
            serde_json::to_string(&map).unwrap_or_else(|_| "{}".into())
        }

        /// Merge a JSON object of word to Sinhala spelling into the lexicon.
        #[wasm_bindgen(js_name = loadLexicon)]
        pub fn load_lexicon(&mut self, json: &str) -> Result<usize, String> {
            self.0.normalizer.load_lexicon_json(json)
        }

        /// Read unknown Latin words as romanised Sinhala when `on` is true.
        #[wasm_bindgen(setter, js_name = singlish)]
        pub fn set_singlish(&mut self, on: bool) {
            self.0.set_singlish(on);
        }

        /// Spell leftover unknown Latin words with letter names when `on` is true.
        #[wasm_bindgen(setter, js_name = spellUnknown)]
        pub fn set_spell_unknown(&mut self, on: bool) {
            self.0.set_spell_unknown(on);
        }

        /// Pin IPA phonemes: addPhonemes("Colombo", "kˈoɭəmboː").
        #[wasm_bindgen(js_name = addPhonemes)]
        pub fn add_phonemes(&mut self, word: &str, ipa: &str) {
            self.0.add_phonemes(word, ipa);
        }

        /// Drop a phoneme override.
        #[wasm_bindgen(js_name = removePhonemes)]
        pub fn remove_phonemes(&mut self, word: &str) {
            self.0.remove_phonemes(word);
        }

        /// Current phoneme overrides as a JSON object of word to IPA.
        #[wasm_bindgen(js_name = phonemesJson)]
        pub fn phonemes_json(&self) -> String {
            let map: std::collections::BTreeMap<_, _> =
                self.0.normalizer.phoneme_overrides().into_iter().collect();
            serde_json::to_string(&map).unwrap_or_else(|_| "{}".into())
        }

        /// Merge a JSON object of word to IPA into the phoneme overrides.
        #[wasm_bindgen(js_name = loadPhonemes)]
        pub fn load_phonemes(&mut self, json: &str) -> Result<usize, String> {
            self.0.normalizer.load_phonemes_json(json)
        }

        /// SRT (`"srt"`) or WebVTT (`"vtt"`) for `text`.
        pub fn subtitles(&self, text: &str, format: &str) -> Result<String, String> {
            let format = crate::subtitles::Format::parse(format)
                .ok_or_else(|| "format must be srt or vtt".to_string())?;
            self.0.subtitles(text, format)
        }

        /// Spoken words of sentence `index`, for highlighting in the demo.
        #[wasm_bindgen(js_name = sentenceText)]
        pub fn sentence_text(&self, text: &str, index: usize) -> String {
            self.0
                .plan(text)
                .0
                .get(index)
                .map(|sentence| {
                    sentence
                        .iter()
                        .filter_map(|token| match token {
                            crate::normalize::Token::Word(word) => Some(word.as_str()),
                            _ => None,
                        })
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .unwrap_or_default()
        }

        /// JSON word timings for sentence `index` over `durationMs`.
        #[wasm_bindgen(js_name = wordTimings)]
        pub fn word_timings(&self, text: &str, index: usize, duration_ms: u32) -> String {
            let plan = self.0.plan(text).0;
            let Some(sentence) = plan.get(index) else {
                return "[]".into();
            };
            let rows = crate::engine::word_timings(
                sentence,
                duration_ms,
                self.0.style(),
                Some(&self.0.normalizer),
            );
            let json: Vec<serde_json::Value> = rows
                .into_iter()
                .map(|(word, start, end)| {
                    serde_json::json!({
                        "word": word,
                        "startMs": start,
                        "endMs": end,
                    })
                })
                .collect();
            serde_json::to_string(&json).unwrap_or_else(|_| "[]".into())
        }
    }
}
