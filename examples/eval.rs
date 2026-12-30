//! Check the pronunciation evaluation set. Does not need a voice model.

use kdspeak::eval::{check_cases, load_cases};

fn main() {
    let json = std::fs::read_to_string("eval/cases.json").unwrap_or_else(|error| {
        eprintln!("eval/cases.json: {error}");
        std::process::exit(1);
    });
    let cases = load_cases(&json).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(1);
    });
    let failures = check_cases(&cases);
    if failures.is_empty() {
        println!("{} cases passed", cases.len());
        return;
    }
    for failure in &failures {
        eprintln!("{failure}");
    }
    eprintln!("{} of {} cases failed", failures.len(), cases.len());
    std::process::exit(1);
}
