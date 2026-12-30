//! Time native synthesis of a fixed Sinhala paragraph.
//!
//!   cargo run --release --example bench -- voice.onnx voice.onnx.json
//!   cargo run --release --example bench -- --json voice.onnx voice.onnx.json
//!
//! Skips cleanly when the model files are missing.

use kdspeak::engine::Tts;
use std::{env, fs, path::Path, time::Instant};

const PARAGRAPH: &str = "ආයුබෝවන්. මම සිංහලෙන් කතා කරනවා. අද උදේ 7.30 ට කුරුණෑගල බස් එකේ සෙනඟ 45 ක් හිටියා. රු. 1,250.50 ක් ගෙවන්න ඕන. 2026-12-26 වෙනිදා එන්න.";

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

fn main() {
    let mut json = false;
    let mut positional = Vec::new();
    for arg in env::args().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => {
                println!(
                    "usage: bench [--json] [MODEL CONFIG]\n\nPrints synthesis time for a fixed Sinhala paragraph.\n--json prints model, sample rate, audio seconds, wall seconds, and real-time factor."
                );
                return;
            }
            "--json" => json = true,
            other => positional.push(other.to_string()),
        }
    }
    let model = positional
        .first()
        .cloned()
        .unwrap_or_else(|| "si_LK-dilu-medium.onnx".into());
    let config = positional
        .get(1)
        .cloned()
        .unwrap_or_else(|| "si_LK-dilu-medium.onnx.json".into());
    if !Path::new(&model).exists() || !Path::new(&config).exists() {
        eprintln!("skip: voice files not found ({model}, {config})");
        return;
    }
    let tts = Tts::new(
        fs::read(&model).expect("read model"),
        &fs::read_to_string(&config).expect("read config"),
    )
    .expect("load voice");
    let start = Instant::now();
    let audio = tts.synthesize(PARAGRAPH).expect("synthesize");
    let took = start.elapsed().as_secs_f32();
    let speech = audio.len() as f32 / tts.sample_rate as f32;
    let rtf = if speech > 0.0 { took / speech } else { 0.0 };
    if json {
        println!(
            "{{\"model\":{},\"sampleRate\":{},\"audioSeconds\":{:.4},\"wallSeconds\":{:.4},\"realTimeFactor\":{:.4}}}",
            json_escape(&model),
            tts.sample_rate,
            speech,
            took,
            rtf
        );
    } else {
        println!("{speech:.2} s of speech in {took:.2} s (real-time factor {rtf:.2})");
    }
}
