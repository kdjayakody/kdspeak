//! Shared command-line entry used by the `kdspeak` binary and the `say` example.

use crate::engine::Tts;
use crate::wav::wav_bytes;
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    time::Instant,
};

const USAGE: &str = "\
usage: kdspeak [OPTIONS] MODEL CONFIG TEXT OUT.wav
       kdspeak serve --model MODEL --config CONFIG [--bind 127.0.0.1:59125]
       kdspeak batch --model MODEL --config CONFIG --in DIR --out DIR [OPTIONS]
       kdspeak audiobook --model MODEL --config CONFIG --in BOOK.txt --out DIR [OPTIONS]

Options:
  --speed <value>           Speech speed (default 1.0; larger is faster)
  --expressiveness <value>  Piper expressiveness from 0 to 1
  --volume <value>          Loudness (default 1.0; 0 is silence)
  --pitch <value>           Pitch (default 1.0; larger is higher)
  --lexicon <file.json>     Extra pronunciations as a JSON object
  --ipa-lexicon <file.json> Phoneme overrides as a JSON object of word to IPA
  --singlish                Read unknown Latin words as romanised Sinhala
  --spell-unknown           Spell leftover unknown Latin words with letter names
  --srt <file.srt>          Write sentence timings as SRT
  --vtt <file.vtt>          Write sentence timings as WebVTT
  --phonemes                Print phoneme lines and skip WAV synthesis
  --json                    Print phonemes, skipped words, and the output path as JSON
  --help                    Show this help

TEXT is the Sinhala (or mixed) text to speak. Use - or omit TEXT to read it from stdin.
Put -- before arguments to treat all following arguments as positional, for example text that starts with -.
OUT.wav is the output path. Use - to write the WAV to stdout.

The EXPRESSIVENESS environment variable is still read when --expressiveness is omitted.

`kdspeak serve` keeps the voice loaded and answers POST /speak with JSON
{\"text\":\"...\",\"speed\":1.0} as audio/wav. It binds to 127.0.0.1 unless --bind is set.

`kdspeak batch` loads the voice once and writes one WAV for every .txt file in --in.

`kdspeak audiobook` splits --in at Markdown headings or --- lines and writes chapter-01.wav and chapters.json.
";

#[derive(Debug)]
struct Args {
    model: String,
    config: String,
    text: String,
    out: String,
    speed: Option<f32>,
    expressiveness: Option<f32>,
    volume: Option<f32>,
    pitch: Option<f32>,
    lexicon: Option<String>,
    ipa_lexicon: Option<String>,
    singlish: bool,
    spell_unknown: bool,
    srt: Option<String>,
    vtt: Option<String>,
    phonemes: bool,
    json: bool,
}

fn parse_args(raw: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut speed = None;
    let mut expressiveness = None;
    let mut volume = None;
    let mut pitch = None;
    let mut lexicon = None;
    let mut ipa_lexicon = None;
    let mut singlish = false;
    let mut spell_unknown = false;
    let mut srt = None;
    let mut vtt = None;
    let mut phonemes = false;
    let mut json = false;
    let mut positional = Vec::new();
    let mut args = raw.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--" => {
                positional.extend(args.by_ref());
                break;
            }
            "--help" | "-h" => return Err("help".into()),
            "--speed" => {
                let value = args.next().ok_or("--speed needs a value")?;
                speed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --speed value: {value}"))?,
                );
            }
            "--expressiveness" => {
                let value = args.next().ok_or("--expressiveness needs a value")?;
                expressiveness = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --expressiveness value: {value}"))?,
                );
            }
            "--volume" => {
                let value = args.next().ok_or("--volume needs a value")?;
                volume = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --volume value: {value}"))?,
                );
            }
            "--pitch" => {
                let value = args.next().ok_or("--pitch needs a value")?;
                pitch = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --pitch value: {value}"))?,
                );
            }
            "--lexicon" => {
                lexicon = Some(args.next().ok_or("--lexicon needs a file path")?);
            }
            "--ipa-lexicon" => {
                ipa_lexicon = Some(args.next().ok_or("--ipa-lexicon needs a file path")?);
            }
            "--srt" => {
                srt = Some(args.next().ok_or("--srt needs a file path")?);
            }
            "--vtt" => {
                vtt = Some(args.next().ok_or("--vtt needs a file path")?);
            }
            "--singlish" => singlish = true,
            "--spell-unknown" => spell_unknown = true,
            "--phonemes" => phonemes = true,
            "--json" => json = true,
            other if other.starts_with("--speed=") => {
                let value = &other["--speed=".len()..];
                speed = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --speed value: {value}"))?,
                );
            }
            other if other.starts_with("--expressiveness=") => {
                let value = &other["--expressiveness=".len()..];
                expressiveness = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --expressiveness value: {value}"))?,
                );
            }
            other if other.starts_with("--volume=") => {
                let value = &other["--volume=".len()..];
                volume = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --volume value: {value}"))?,
                );
            }
            other if other.starts_with("--pitch=") => {
                let value = &other["--pitch=".len()..];
                pitch = Some(
                    value
                        .parse()
                        .map_err(|_| format!("invalid --pitch value: {value}"))?,
                );
            }
            other if other.starts_with("--lexicon=") => {
                lexicon = Some(other["--lexicon=".len()..].to_string());
            }
            other if other.starts_with("--ipa-lexicon=") => {
                ipa_lexicon = Some(other["--ipa-lexicon=".len()..].to_string());
            }
            other if other.starts_with("--srt=") => {
                srt = Some(other["--srt=".len()..].to_string());
            }
            other if other.starts_with("--vtt=") => {
                vtt = Some(other["--vtt=".len()..].to_string());
            }
            other if other.starts_with('-') && other != "-" => {
                return Err(format!("unknown option {other}\n{USAGE}"));
            }
            other => positional.push(other.to_string()),
        }
    }
    let (model, config, text, out) = match positional.as_slice() {
        [model, config, text, out] => (model.clone(), config.clone(), text.clone(), out.clone()),
        [model, config, text] if phonemes => {
            (model.clone(), config.clone(), text.clone(), String::new())
        }
        [model, config, out] => (model.clone(), config.clone(), "-".into(), out.clone()),
        [model, config] if phonemes => (model.clone(), config.clone(), "-".into(), String::new()),
        _ => return Err(USAGE.into()),
    };
    Ok(Args {
        model,
        config,
        text,
        out,
        speed,
        expressiveness,
        volume,
        pitch,
        lexicon,
        ipa_lexicon,
        singlish,
        spell_unknown,
        srt,
        vtt,
        phonemes,
        json,
    })
}

fn read_text(text: &str) -> Result<String, Box<dyn std::error::Error>> {
    if text != "-" {
        return Ok(text.to_string());
    }
    let mut buf = String::new();
    io::Read::read_to_string(&mut io::stdin(), &mut buf)?;
    Ok(buf)
}

/// Run the command-line synthesizer. `program` is only used in messages.
pub fn run(program: &str) -> Result<(), Box<dyn std::error::Error>> {
    let raw: Vec<String> = env::args().skip(1).collect();
    if raw.first().map(String::as_str) == Some("serve") {
        return run_serve(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("batch") {
        return run_batch(&raw[1..]);
    }
    if raw.first().map(String::as_str) == Some("audiobook") {
        return run_audiobook(&raw[1..]);
    }
    let parsed = match parse_args(raw) {
        Ok(args) => args,
        Err(msg) if msg == "help" => {
            print!(
                "{}",
                USAGE.replace("usage: kdspeak", &format!("usage: {program}"))
            );
            return Ok(());
        }
        Err(msg) => {
            return Err(msg
                .replace("usage: kdspeak", &format!("usage: {program}"))
                .into())
        }
    };
    let mut tts = Tts::new(
        fs::read(&parsed.model)?,
        &fs::read_to_string(&parsed.config)?,
    )?;
    if let Some(speed) = parsed.speed {
        tts.speed = speed;
    }
    if let Some(volume) = parsed.volume {
        tts.volume = volume;
    }
    if let Some(pitch) = parsed.pitch {
        tts.pitch = pitch;
    }
    if let Some(expressiveness) = parsed.expressiveness {
        tts.expressiveness = Some(expressiveness);
    } else if let Ok(e) = env::var("EXPRESSIVENESS") {
        tts.expressiveness = Some(e.parse()?);
    }
    apply_voice_options(
        &mut tts,
        parsed.lexicon.as_deref(),
        parsed.ipa_lexicon.as_deref(),
        parsed.singlish,
        parsed.spell_unknown,
    )?;
    let text = read_text(&parsed.text)?;
    let (plan, skipped) = tts.plan(&text);
    let phoneme_lines: Vec<String> = plan.iter().map(|s| tts.ipa(s)).collect();
    if parsed.phonemes || parsed.json {
        if parsed.json {
            let output = if parsed.phonemes || parsed.out.is_empty() {
                None
            } else {
                Some(parsed.out.as_str())
            };
            println!("{}", phoneme_json(&phoneme_lines, &skipped, output));
        } else {
            for line in &phoneme_lines {
                println!("{line}");
            }
            if !skipped.is_empty() {
                println!("skipped (add to the lexicon): {skipped:?}");
            }
        }
        if parsed.phonemes {
            return Ok(());
        }
    }
    let to_stdout = parsed.out == "-";
    let mut log: Box<dyn Write> = if to_stdout || parsed.json {
        Box::new(io::stderr())
    } else {
        Box::new(io::stdout())
    };
    if !parsed.json {
        for line in &phoneme_lines {
            writeln!(log, "{line}")?;
        }
        if !skipped.is_empty() {
            writeln!(log, "skipped (add to the lexicon): {skipped:?}")?;
        }
    }
    let start = Instant::now();
    let (audio, cues) = tts.synthesize_timed(&text)?;
    let (took, long) = (
        start.elapsed().as_secs_f32(),
        audio.len() as f32 / tts.sample_rate as f32,
    );
    writeln!(log, "{long:.2} s of speech in {took:.2} s")?;
    let wav = wav_bytes(tts.sample_rate, &audio);
    if to_stdout {
        io::stdout().write_all(&wav)?;
    } else {
        fs::write(&parsed.out, wav)?;
    }
    if let Some(path) = parsed.srt {
        fs::write(
            path,
            crate::subtitles::format(&cues, crate::subtitles::Format::Srt),
        )?;
    }
    if let Some(path) = parsed.vtt {
        fs::write(
            path,
            crate::subtitles::format(&cues, crate::subtitles::Format::Vtt),
        )?;
    }
    Ok(())
}

fn json_escape(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn phoneme_json(phonemes: &[String], skipped: &[String], output: Option<&str>) -> String {
    let phonemes = phonemes
        .iter()
        .map(|line| json_escape(line))
        .collect::<Vec<_>>()
        .join(",");
    let skipped = skipped
        .iter()
        .map(|word| json_escape(word))
        .collect::<Vec<_>>()
        .join(",");
    match output {
        Some(path) => format!(
            "{{\"phonemes\":[{phonemes}],\"skipped\":[{skipped}],\"output\":{}}}",
            json_escape(path)
        ),
        None => format!("{{\"phonemes\":[{phonemes}],\"skipped\":[{skipped}]}}"),
    }
}

fn apply_voice_options(
    tts: &mut Tts,
    lexicon: Option<&str>,
    ipa_lexicon: Option<&str>,
    singlish: bool,
    spell_unknown: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(path) = lexicon {
        tts.normalizer
            .load_lexicon_json(&fs::read_to_string(path)?)?;
    }
    if let Some(path) = ipa_lexicon {
        tts.normalizer
            .load_phonemes_json(&fs::read_to_string(path)?)?;
    }
    if singlish {
        tts.set_singlish(true);
    }
    if spell_unknown {
        tts.set_spell_unknown(true);
    }
    Ok(())
}

fn run_audiobook(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut model = None;
    let mut config = None;
    let mut input = None;
    let mut output = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!(
                    "usage: kdspeak audiobook --model MODEL --config CONFIG --in BOOK.txt --out DIR"
                );
                return Ok(());
            }
            "--model" => {
                i += 1;
                model = Some(args.get(i).ok_or("--model needs a path")?.clone());
            }
            "--config" => {
                i += 1;
                config = Some(args.get(i).ok_or("--config needs a path")?.clone());
            }
            "--in" => {
                i += 1;
                input = Some(args.get(i).ok_or("--in needs a file")?.clone());
            }
            "--out" => {
                i += 1;
                output = Some(args.get(i).ok_or("--out needs a directory")?.clone());
            }
            other => return Err(format!("unknown audiobook option {other}").into()),
        }
        i += 1;
    }
    let model = model.ok_or("audiobook needs --model")?;
    let config = config.ok_or("audiobook needs --config")?;
    let input = input.ok_or("audiobook needs --in")?;
    let output = output.ok_or("audiobook needs --out")?;
    let tts = Tts::new(fs::read(&model)?, &fs::read_to_string(&config)?)?;
    let text = fs::read_to_string(&input)?;
    let chapters = crate::chapters::split(&text);
    fs::create_dir_all(&output)?;
    for (index, chapter) in chapters.iter().enumerate() {
        let audio = tts.synthesize(&chapter.text)?;
        let path = PathBuf::from(&output).join(format!("chapter-{:02}.wav", index + 1));
        fs::write(path, wav_bytes(tts.sample_rate, &audio))?;
    }
    fs::write(
        PathBuf::from(&output).join("chapters.json"),
        crate::chapters::index_json(&chapters),
    )?;
    println!("{} chapters", chapters.len());
    Ok(())
}

fn run_batch(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut model = None;
    let mut config = None;
    let mut input = None;
    let mut output = None;
    let mut speed = None;
    let mut expressiveness = None;
    let mut volume = None;
    let mut pitch = None;
    let mut lexicon = None;
    let mut ipa_lexicon = None;
    let mut singlish = false;
    let mut spell_unknown = false;
    let mut write_srt = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--model" => {
                i += 1;
                model = Some(args.get(i).ok_or("--model needs a path")?.clone());
            }
            "--config" => {
                i += 1;
                config = Some(args.get(i).ok_or("--config needs a path")?.clone());
            }
            "--in" => {
                i += 1;
                input = Some(args.get(i).ok_or("--in needs a folder")?.clone());
            }
            "--out" => {
                i += 1;
                output = Some(args.get(i).ok_or("--out needs a folder")?.clone());
            }
            "--speed" => {
                i += 1;
                speed = Some(args.get(i).ok_or("--speed needs a value")?.parse()?);
            }
            "--expressiveness" => {
                i += 1;
                expressiveness = Some(
                    args.get(i)
                        .ok_or("--expressiveness needs a value")?
                        .parse()?,
                );
            }
            "--volume" => {
                i += 1;
                volume = Some(args.get(i).ok_or("--volume needs a value")?.parse()?);
            }
            "--pitch" => {
                i += 1;
                pitch = Some(args.get(i).ok_or("--pitch needs a value")?.parse()?);
            }
            "--lexicon" => {
                i += 1;
                lexicon = Some(args.get(i).ok_or("--lexicon needs a file path")?.clone());
            }
            "--ipa-lexicon" => {
                i += 1;
                ipa_lexicon = Some(
                    args.get(i)
                        .ok_or("--ipa-lexicon needs a file path")?
                        .clone(),
                );
            }
            "--singlish" => singlish = true,
            "--spell-unknown" => spell_unknown = true,
            "--srt" => write_srt = true,
            other => return Err(format!("unknown batch option {other}\n{USAGE}").into()),
        }
        i += 1;
    }
    let model = model.ok_or("batch needs --model")?;
    let config = config.ok_or("batch needs --config")?;
    let input = input.ok_or("batch needs --in")?;
    let output = output.ok_or("batch needs --out")?;
    if !std::path::Path::new(&input).is_dir() {
        return Err(format!("input folder not found: {input}").into());
    }
    fs::create_dir_all(&output)?;
    let mut tts = Tts::new(fs::read(&model)?, &fs::read_to_string(&config)?)?;
    if let Some(speed) = speed {
        tts.speed = speed;
    }
    if let Some(volume) = volume {
        tts.volume = volume;
    }
    if let Some(pitch) = pitch {
        tts.pitch = pitch;
    }
    if let Some(expressiveness) = expressiveness {
        tts.expressiveness = Some(expressiveness);
    }
    apply_voice_options(
        &mut tts,
        lexicon.as_deref(),
        ipa_lexicon.as_deref(),
        singlish,
        spell_unknown,
    )?;
    let mut failed = false;
    let mut wrote = 0usize;
    for entry in fs::read_dir(&input)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("txt") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("text file name is not UTF-8")?;
        let text = fs::read_to_string(&path)?;
        match tts.synthesize_timed(&text) {
            Ok((audio, cues)) => {
                let wav_path = std::path::Path::new(&output).join(format!("{stem}.wav"));
                fs::write(&wav_path, wav_bytes(tts.sample_rate, &audio))?;
                if write_srt {
                    let srt_path = std::path::Path::new(&output).join(format!("{stem}.srt"));
                    fs::write(
                        srt_path,
                        crate::subtitles::format(&cues, crate::subtitles::Format::Srt),
                    )?;
                }
                wrote += 1;
            }
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                failed = true;
            }
        }
    }
    println!("wrote {wrote} WAV file(s) to {output}");
    if failed {
        return Err("one or more files failed".into());
    }
    Ok(())
}

fn run_serve(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let mut model = None;
    let mut config = None;
    let mut bind = "127.0.0.1:59125".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return Ok(());
            }
            "--model" => {
                i += 1;
                model = Some(args.get(i).ok_or("--model needs a path")?.clone());
            }
            "--config" => {
                i += 1;
                config = Some(args.get(i).ok_or("--config needs a path")?.clone());
            }
            "--bind" => {
                i += 1;
                bind = args.get(i).ok_or("--bind needs an address")?.clone();
            }
            other if other.starts_with("--model=") => {
                model = Some(other["--model=".len()..].to_string());
            }
            other if other.starts_with("--config=") => {
                config = Some(other["--config=".len()..].to_string());
            }
            other if other.starts_with("--bind=") => {
                bind = other["--bind=".len()..].to_string();
            }
            other => return Err(format!("unknown serve option {other}\n{USAGE}").into()),
        }
        i += 1;
    }
    let model = model.ok_or("serve needs --model")?;
    let config = config.ok_or("serve needs --config")?;
    let tts = Tts::new(fs::read(model)?, &fs::read_to_string(config)?)?;
    crate::serve::run(tts, &bind)?;
    Ok(())
}

/// Parse-only helper for tests.
pub fn parse_for_test(args: &[&str]) -> Result<(), String> {
    parse_args(args.iter().map(|s| s.to_string())).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        parse_args(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn keeps_positional_form() {
        let a = parse(&["voice.onnx", "voice.onnx.json", "ආයුබෝවන්", "out.wav"]).unwrap();
        assert_eq!(a.model, "voice.onnx");
        assert_eq!(a.config, "voice.onnx.json");
        assert_eq!(a.text, "ආයුබෝවන්");
        assert_eq!(a.out, "out.wav");
        assert_eq!(a.speed, None);
        assert_eq!(a.expressiveness, None);
        assert_eq!(a.volume, None);
        assert_eq!(a.pitch, None);
    }

    #[test]
    fn reads_flags_and_stdout_path() {
        let a = parse(&[
            "--speed",
            "1.2",
            "--expressiveness=0.2",
            "--volume",
            "0.5",
            "--pitch",
            "1.2",
            "--lexicon",
            "words.json",
            "voice.onnx",
            "voice.onnx.json",
            "ආයුබෝවන්",
            "-",
        ])
        .unwrap();
        assert_eq!(a.speed, Some(1.2));
        assert_eq!(a.expressiveness, Some(0.2));
        assert_eq!(a.volume, Some(0.5));
        assert_eq!(a.pitch, Some(1.2));
        assert_eq!(a.lexicon.as_deref(), Some("words.json"));
        assert_eq!(a.out, "-");
    }

    #[test]
    fn reads_subtitle_and_spelling_flags() {
        let a = parse(&[
            "--spell-unknown",
            "--ipa-lexicon",
            "ipa.json",
            "--srt",
            "out.srt",
            "--vtt",
            "out.vtt",
            "voice.onnx",
            "voice.onnx.json",
            "ආයුබෝවන්",
            "out.wav",
        ])
        .unwrap();
        assert!(a.spell_unknown);
        assert_eq!(a.ipa_lexicon.as_deref(), Some("ipa.json"));
        assert_eq!(a.srt.as_deref(), Some("out.srt"));
        assert_eq!(a.vtt.as_deref(), Some("out.vtt"));
    }

    #[test]
    fn reads_phoneme_and_json_flags() {
        let a = parse(&[
            "--phonemes",
            "--json",
            "voice.onnx",
            "voice.onnx.json",
            "ආයුබෝවන්",
        ])
        .unwrap();
        assert!(a.phonemes);
        assert!(a.json);
        assert_eq!(a.text, "ආයුබෝවන්");
        assert!(a.out.is_empty());
        let json = phoneme_json(&["ˈaːjubˌoːwən".into()], &["hello".into()], None);
        assert!(json.contains("\"phonemes\""));
        assert!(json.contains("\"skipped\""));
        assert!(json.contains("hello"));
    }
}
