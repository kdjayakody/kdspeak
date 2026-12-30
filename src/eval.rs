//! Reproducible frontend evaluation: spoken words, phonemes, and pauses.

use crate::engine::ipa;
use crate::g2p::Style;
use crate::normalize::{pause_ms, sentences, Normalizer, Token};
use serde_json::Value;

/// One evaluation case loaded from `eval/cases.json`.
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub text: String,
    pub spoken: Option<String>,
    pub ipa: Option<String>,
    pub pause_ms: Option<u32>,
}

/// Load cases from JSON text.
pub fn load_cases(json: &str) -> Result<Vec<Case>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("eval JSON: {e}"))?;
    let rows = value
        .as_array()
        .ok_or_else(|| "eval JSON must be an array".to_string())?;
    let mut cases = Vec::new();
    for row in rows {
        let id = row["id"]
            .as_str()
            .ok_or_else(|| "eval case needs an id".to_string())?
            .to_string();
        let text = row["text"]
            .as_str()
            .ok_or_else(|| format!("eval case {id} needs text"))?
            .to_string();
        cases.push(Case {
            id,
            text,
            spoken: row["spoken"].as_str().map(str::to_string),
            ipa: row["ipa"].as_str().map(str::to_string),
            pause_ms: row["pause_ms"].as_u64().map(|n| n as u32),
        });
    }
    Ok(cases)
}

fn spoken_words(text: &str) -> String {
    Normalizer::default()
        .tokens(text)
        .0
        .iter()
        .filter_map(|token| match token {
            Token::Word(word) => Some(word.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn phonemes(text: &str) -> String {
    sentences(Normalizer::default().tokens(text).0)
        .iter()
        .map(|sentence| ipa(sentence, Style::Espeak))
        .collect::<Vec<_>>()
        .join("\n")
}

fn last_pause(text: &str) -> u32 {
    sentences(Normalizer::default().tokens(text).0)
        .last()
        .map(|sentence| pause_ms(sentence))
        .unwrap_or(220)
}

/// Compare every case. Returns a list of mismatch messages.
pub fn check_cases(cases: &[Case]) -> Vec<String> {
    let mut failures = Vec::new();
    for case in cases {
        if let Some(expected) = &case.spoken {
            let got = spoken_words(&case.text);
            if got != *expected {
                failures.push(format!(
                    "{} spoken: expected {expected:?}, got {got:?}",
                    case.id
                ));
            }
        }
        if let Some(expected) = &case.ipa {
            let got = phonemes(&case.text);
            if got != *expected {
                failures.push(format!(
                    "{} ipa: expected {expected:?}, got {got:?}",
                    case.id
                ));
            }
        }
        if let Some(expected) = case.pause_ms {
            let got = last_pause(&case.text);
            if got != expected {
                failures.push(format!("{} pause: expected {expected}, got {got}", case.id));
            }
        }
    }
    failures
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_cases_match() {
        let json = include_str!("../eval/cases.json");
        let cases = load_cases(json).expect("eval/cases.json");
        assert!(cases.len() >= 5, "evaluation set is too small");
        let failures = check_cases(&cases);
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
