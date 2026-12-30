use std::{path::PathBuf, process::Command, sync::OnceLock};

fn profile_dir() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("target");
    path.push(if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    });
    path
}

fn bench_bin() -> PathBuf {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let mut path = profile_dir();
        path.push("examples");
        path.push(format!("bench{}", std::env::consts::EXE_SUFFIX));
        assert!(
            path.exists(),
            "build the example first: cargo build --example bench{}",
            if cfg!(debug_assertions) {
                ""
            } else {
                " --release"
            }
        );
        path
    })
    .clone()
}

fn say_bin() -> PathBuf {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let mut path = profile_dir();
        path.push("examples");
        path.push(format!("say{}", std::env::consts::EXE_SUFFIX));
        assert!(
            path.exists(),
            "build the example first: cargo build --example say{}",
            if cfg!(debug_assertions) {
                ""
            } else {
                " --release"
            }
        );
        path
    })
    .clone()
}

fn kdspeak_bin() -> PathBuf {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        let mut path = profile_dir();
        path.push(format!("kdspeak{}", std::env::consts::EXE_SUFFIX));
        assert!(
            path.exists(),
            "build the binary first: cargo build{}",
            if cfg!(debug_assertions) {
                ""
            } else {
                " --release"
            }
        );
        path
    })
    .clone()
}

fn say() -> Command {
    Command::new(say_bin())
}

fn kdspeak() -> Command {
    Command::new(kdspeak_bin())
}

fn bench() -> Command {
    Command::new(bench_bin())
}

#[test]
fn help_lists_flags() {
    let out = say().arg("--help").output().expect("run say --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--speed"));
    assert!(stdout.contains("--expressiveness"));
    assert!(stdout.contains("--volume"));
    assert!(stdout.contains("--pitch"));
    assert!(stdout.contains("--lexicon"));
    assert!(stdout.contains("--singlish"));
    assert!(stdout.contains("--spell-unknown"));
    assert!(stdout.contains("--ipa-lexicon"));
    assert!(stdout.contains("--srt"));
    assert!(stdout.contains("--phonemes"));
    assert!(stdout.contains("--json"));
    assert!(stdout.contains("--help"));
    assert!(stdout.contains("stdout"));
    assert!(stdout.contains("serve"));
    assert!(stdout.contains("batch"));
}

#[test]
fn kdspeak_help_lists_flags() {
    let out = kdspeak()
        .arg("--help")
        .output()
        .expect("run kdspeak --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("usage: kdspeak"));
    assert!(stdout.contains("--speed"));
    assert!(stdout.contains("--volume"));
    assert!(stdout.contains("--pitch"));
    assert!(stdout.contains("--lexicon"));
    assert!(stdout.contains("--singlish"));
    assert!(stdout.contains("--phonemes"));
    assert!(stdout.contains("--json"));
    assert!(stdout.contains("serve"));
}

#[test]
fn phonemes_flag_parses_without_output_path() {
    kdspeak::cli::parse_for_test(&["--phonemes", "voice.onnx", "voice.onnx.json", "ආයුබෝවන්"])
        .expect("phonemes form");
    kdspeak::cli::parse_for_test(&[
        "--json",
        "voice.onnx",
        "voice.onnx.json",
        "ආයුබෝවන්",
        "out.wav",
    ])
    .expect("json form");
}

#[test]
fn serve_help_succeeds() {
    let out = kdspeak()
        .args(["serve", "--help"])
        .output()
        .expect("run kdspeak serve --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("POST /speak"));
}

#[test]
fn batch_help_succeeds() {
    let out = kdspeak()
        .args(["batch", "--help"])
        .output()
        .expect("run kdspeak batch --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("batch"));
}

#[test]
fn batch_missing_folder_fails() {
    let out = kdspeak()
        .args([
            "batch",
            "--model",
            "missing.onnx",
            "--config",
            "missing.onnx.json",
            "--in",
            "no-such-kdspeak-folder",
            "--out",
            "no-such-kdspeak-out",
        ])
        .output()
        .expect("run kdspeak batch");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("input folder not found") || err.contains("No such file"),
        "{err}"
    );
}

#[test]
fn invalid_speak_json_is_rejected() {
    assert_eq!(kdspeak::serve::request_error_status(b"{"), Some(400));
    assert_eq!(kdspeak::serve::request_error_status(b"{}"), Some(400));
    assert_eq!(
        kdspeak::serve::request_error_status(br#"{"text":"hello"}"#),
        None
    );
}

#[test]
fn missing_arguments_print_usage() {
    let out = say().output().expect("run say");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("usage: say"));
}

#[test]
fn unknown_flag_is_rejected() {
    let out = say()
        .args(["--loud", "a", "b", "c", "d"])
        .output()
        .expect("run say");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown option --loud"));
}

#[test]
fn help_mentions_stdin() {
    let out = say().arg("--help").output().expect("run say --help");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("stdin"));
}

#[test]
fn bench_help_lists_json() {
    let out = bench().arg("--help").output().expect("run bench --help");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--json"));
    assert!(stdout.contains("real-time factor"));
}

#[test]
fn bench_json_skips_without_voice_files() {
    let out = bench()
        .args([
            "--json",
            "missing-kdspeak-voice.onnx",
            "missing-kdspeak-voice.onnx.json",
        ])
        .output()
        .expect("run bench --json");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("skip: voice files not found"), "{err}");
    assert!(out.stdout.is_empty());
}
