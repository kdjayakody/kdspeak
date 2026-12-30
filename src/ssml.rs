//! A tiny SSML subset. Input that does not start with `<speak>` is left alone.
//! Unknown tags are dropped; their inner text is kept. Malformed markup never panics.

/// One piece of expanded SSML: spoken text, a pause, or a speaking-rate change.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    Break(u32),
    /// Speaking-rate multiplier. 1.0 is the engine default.
    Rate(f32),
}

/// Expand SSML when `text` starts with `<speak>`. Otherwise return the original text.
pub fn expand(text: &str) -> Vec<Piece> {
    if !looks_like_ssml(text) {
        return vec![Piece::Text(text.to_string())];
    }
    parse(text)
}

fn looks_like_ssml(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed
        .get(..6)
        .is_some_and(|head| head.eq_ignore_ascii_case("<speak"))
}

fn parse(text: &str) -> Vec<Piece> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut pieces = Vec::new();
    let mut buf = String::new();
    let mut rates = vec![1.0f32];
    while i < chars.len() {
        if chars[i] != '<' {
            buf.push(chars[i]);
            i += 1;
            continue;
        }
        flush_text(&mut pieces, &mut buf);
        let Some((tag, next)) = read_tag(&chars, i) else {
            buf.push('<');
            i += 1;
            continue;
        };
        i = next;
        match tag {
            Tag::Break(ms) => pieces.push(Piece::Break(ms)),
            Tag::SayAs { interpret, inner } => {
                buf.push_str(&say_as(&interpret, &inner));
            }
            Tag::Sub { alias } => buf.push_str(&alias),
            Tag::Emphasis { inner } => {
                buf.push('*');
                buf.push_str(&inner);
                buf.push('*');
            }
            Tag::Prosody { rate } => {
                rates.push(rate);
                pieces.push(Piece::Rate(rate));
            }
            Tag::ProsodyEnd => {
                if rates.len() > 1 {
                    rates.pop();
                }
                pieces.push(Piece::Rate(*rates.last().unwrap_or(&1.0)));
            }
            Tag::Skip => {}
        }
    }
    flush_text(&mut pieces, &mut buf);
    if pieces.is_empty() {
        pieces.push(Piece::Text(String::new()));
    }
    pieces
}

fn flush_text(pieces: &mut Vec<Piece>, buf: &mut String) {
    if !buf.is_empty() {
        pieces.push(Piece::Text(std::mem::take(buf)));
    }
}

enum Tag {
    Break(u32),
    SayAs { interpret: String, inner: String },
    Sub { alias: String },
    Emphasis { inner: String },
    Prosody { rate: f32 },
    ProsodyEnd,
    Skip,
}

fn read_tag(chars: &[char], start: usize) -> Option<(Tag, usize)> {
    if chars.get(start) != Some(&'<') {
        return None;
    }
    let mut i = start + 1;
    let closing = chars.get(i) == Some(&'/');
    if closing {
        i += 1;
    }
    let name_start = i;
    while chars
        .get(i)
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == '-')
    {
        i += 1;
    }
    if i == name_start {
        return None;
    }
    let name: String = chars[name_start..i]
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    let mut attrs = Vec::new();
    loop {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        if chars.get(i) == Some(&'/') {
            i += 1;
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
        }
        if chars.get(i) == Some(&'>') {
            i += 1;
            break;
        }
        if i >= chars.len() {
            return Some((Tag::Skip, chars.len()));
        }
        let attr_start = i;
        while chars
            .get(i)
            .is_some_and(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
        {
            i += 1;
        }
        if i == attr_start {
            i += 1;
            continue;
        }
        let attr: String = chars[attr_start..i]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        let mut value = String::new();
        if chars.get(i) == Some(&'=') {
            i += 1;
            while chars.get(i).is_some_and(|c| c.is_whitespace()) {
                i += 1;
            }
            if let Some(&q) = chars.get(i).filter(|c| **c == '"' || **c == '\'') {
                i += 1;
                while chars.get(i).is_some_and(|c| *c != q) {
                    value.push(chars[i]);
                    i += 1;
                }
                if chars.get(i) == Some(&q) {
                    i += 1;
                }
            } else {
                while chars
                    .get(i)
                    .is_some_and(|c| !c.is_whitespace() && *c != '>' && *c != '/')
                {
                    value.push(chars[i]);
                    i += 1;
                }
            }
        }
        attrs.push((attr, value));
    }
    if closing {
        if name == "prosody" {
            return Some((Tag::ProsodyEnd, i));
        }
        return Some((Tag::Skip, i));
    }
    match name.as_str() {
        "speak" => Some((Tag::Skip, i)),
        "break" => Some((Tag::Break(break_ms(&attrs)), i)),
        "say-as" => {
            let interpret = attr(&attrs, "interpret-as").unwrap_or_default();
            let (inner, end) = take_until_close(chars, i, "say-as");
            Some((Tag::SayAs { interpret, inner }, end))
        }
        "sub" => {
            let alias = attr(&attrs, "alias").unwrap_or_default();
            let (_, end) = take_until_close(chars, i, "sub");
            Some((Tag::Sub { alias }, end))
        }
        "emphasis" => {
            let (inner, end) = take_until_close(chars, i, "emphasis");
            Some((Tag::Emphasis { inner }, end))
        }
        "prosody" => Some((
            Tag::Prosody {
                rate: parse_rate(attr(&attrs, "rate").as_deref()),
            },
            i,
        )),
        _ => Some((Tag::Skip, i)),
    }
}

fn attr(attrs: &[(String, String)], name: &str) -> Option<String> {
    attrs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.clone())
}

fn take_until_close(chars: &[char], start: usize, name: &str) -> (String, usize) {
    let close = format!("</{name}");
    let mut i = start;
    let mut inner = String::new();
    while i < chars.len() {
        if chars[i] == '<' {
            let rest: String = chars[i..]
                .iter()
                .take(close.len())
                .collect::<String>()
                .to_ascii_lowercase();
            if rest == close {
                while i < chars.len() && chars[i] != '>' {
                    i += 1;
                }
                if i < chars.len() {
                    i += 1;
                }
                return (inner, i);
            }
        }
        inner.push(chars[i]);
        i += 1;
    }
    (inner, chars.len())
}

fn break_ms(attrs: &[(String, String)]) -> u32 {
    if let Some(time) = attr(attrs, "time") {
        return parse_time(&time).unwrap_or(300);
    }
    match attr(attrs, "strength").as_deref() {
        Some("none") => 0,
        Some("x-weak" | "weak") => 120,
        Some("medium") => 300,
        Some("strong" | "x-strong") => 500,
        _ => 300,
    }
}

fn parse_time(raw: &str) -> Option<u32> {
    let t = raw.trim().to_ascii_lowercase();
    if let Some(ms) = t.strip_suffix("ms") {
        return ms.trim().parse().ok();
    }
    if let Some(s) = t.strip_suffix('s') {
        let secs: f32 = s.trim().parse().ok()?;
        return Some((secs * 1000.0).round().clamp(0.0, 10_000.0) as u32);
    }
    t.parse().ok()
}

fn parse_rate(raw: Option<&str>) -> f32 {
    let Some(raw) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return 1.0;
    };
    let lower = raw.to_ascii_lowercase();
    let rate = match lower.as_str() {
        "x-slow" => 0.6,
        "slow" => 0.8,
        "medium" | "default" => 1.0,
        "fast" => 1.25,
        "x-fast" => 1.5,
        other if other.ends_with('%') => other
            .trim_end_matches('%')
            .trim()
            .parse::<f32>()
            .map(|n| n / 100.0)
            .unwrap_or(1.0),
        other => other.parse::<f32>().unwrap_or(1.0),
    };
    rate.clamp(0.4, 2.5)
}

fn say_as(interpret: &str, inner: &str) -> String {
    match interpret.trim().to_ascii_lowercase().as_str() {
        "characters" | "spell-out" => spell(inner),
        "cardinal" => inner
            .chars()
            .filter(|c| c.is_ascii_digit() || crate::normalize::sinhala_digit(*c).is_some())
            .map(|c| crate::normalize::sinhala_digit(c).unwrap_or(c))
            .collect::<String>(),
        "ordinal" => {
            let digits: String = inner
                .chars()
                .filter_map(|c| {
                    crate::normalize::sinhala_digit(c).or(c.is_ascii_digit().then_some(c))
                })
                .collect();
            digits
                .parse::<u64>()
                .map(crate::normalize::ordinal)
                .unwrap_or_else(|_| inner.to_string())
        }
        "telephone" => inner
            .chars()
            .filter_map(|c| {
                if c == '+' {
                    Some('+')
                } else {
                    crate::normalize::sinhala_digit(c).or(c.is_ascii_digit().then_some(c))
                }
            })
            .flat_map(|c| [c, ' '])
            .collect::<String>(),
        "date" | "time" => inner.to_string(),
        _ => inner.to_string(),
    }
}

fn spell(inner: &str) -> String {
    inner
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| {
            if c.is_ascii_alphabetic() {
                c.to_ascii_uppercase().to_string()
            } else {
                c.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_unchanged() {
        assert_eq!(expand("ආයුබෝවන්"), vec![Piece::Text("ආයුබෝවන්".into())]);
    }

    #[test]
    fn break_and_say_as() {
        let pieces = expand(r#"<speak>ආයුබෝවන්<break time="400ms"/>මම</speak>"#);
        assert!(pieces.iter().any(|p| matches!(p, Piece::Break(400))));
        let spelled = expand(r#"<speak><say-as interpret-as="characters">ab12</say-as></speak>"#);
        let text: String = spelled
            .iter()
            .filter_map(|p| match p {
                Piece::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert!(text.contains('A') && text.contains('1'));
    }

    #[test]
    fn say_as_ordinal_and_telephone() {
        let ordinal = expand(r#"<speak><say-as interpret-as="ordinal">2</say-as></speak>"#);
        let text: String = ordinal
            .iter()
            .filter_map(|p| match p {
                Piece::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert!(text.contains("දෙවෙනි"), "{text}");
        let phone = expand(r#"<speak><say-as interpret-as="telephone">077</say-as></speak>"#);
        let digits: String = phone
            .iter()
            .filter_map(|p| match p {
                Piece::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert!(digits.contains('0') && digits.contains('7'), "{digits}");
    }

    #[test]
    fn prosody_rate_marks_the_span() {
        let pieces = expand(r#"<speak>මම <prosody rate="slow">හෙමින්</prosody> කියවමි.</speak>"#);
        assert!(pieces
            .iter()
            .any(|p| matches!(p, Piece::Rate(r) if (*r - 0.8).abs() < 0.001)));
        assert!(pieces
            .iter()
            .any(|p| matches!(p, Piece::Rate(r) if (*r - 1.0).abs() < 0.001)));
    }

    #[test]
    fn malformed_does_not_panic() {
        let _ = expand("<speak>");
        let _ = expand("<speak><break");
        let _ = expand("<speak><say-as>12");
        let _ = expand("<speak><unknown>මම</unknown></speak>");
        let _ = expand("<speak><prosody rate=\"slow\">මම");
        let emphasised = expand("<speak>මෙය <emphasis>වැදගත්</emphasis> ය.</speak>");
        let text: String = emphasised
            .iter()
            .filter_map(|p| match p {
                Piece::Text(t) => Some(t.as_str()),
                _ => None,
            })
            .collect();
        assert!(text.contains("*වැදගත්*"), "{text}");
    }
}
