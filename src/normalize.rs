//! Written text -> speakable Sinhala: numbers, money, percent, units,
//! abbreviations, acronyms, and splitting into sentences.

use crate::g2p::is_sinhala;
use crate::ssml::{self, Piece};
use crate::tamil;
use std::collections::HashMap;

/// Short pause after an in-sentence comma, in milliseconds.
pub const COMMA_PAUSE_MS: u32 = 120;

const UNITS: [&str; 20] = [
    "බින්දුව",
    "එක",
    "දෙක",
    "තුන",
    "හතර",
    "පහ",
    "හය",
    "හත",
    "අට",
    "නවය",
    "දහය",
    "එකොළහ",
    "දොළහ",
    "දහතුන",
    "දාහතර",
    "පහළොව",
    "දහසය",
    "දාහත",
    "දහඅට",
    "දහනවය",
];
/// Forms used in front of සිය / දහස් / ලක්ෂ.
const JOINED: [&str; 20] = [
    "",
    "එක්",
    "දෙ",
    "තුන්",
    "හාර",
    "පන්",
    "හය",
    "හත්",
    "අට",
    "නව",
    "දස",
    "එකොළොස්",
    "දොළොස්",
    "දහතුන්",
    "දාහතර",
    "පහළොස්",
    "දහසය",
    "දාහත්",
    "දහඅට",
    "දහනව",
];
const TENS: [&str; 10] = [
    "",
    "",
    "විස්ස",
    "තිහ",
    "හතළිහ",
    "පනහ",
    "හැට",
    "හැත්තෑව",
    "අසූව",
    "අනූව",
];
const TENS_JOINED: [&str; 10] = [
    "",
    "",
    "විසි",
    "තිස්",
    "හතළිස්",
    "පනස්",
    "හැට",
    "හැත්තෑ",
    "අසූ",
    "අනූ",
];

fn under_100(n: u64) -> String {
    match n {
        0..=19 => UNITS[n as usize].into(),
        _ if n.is_multiple_of(10) => TENS[(n / 10) as usize].into(),
        _ => format!(
            "{}{}",
            TENS_JOINED[(n / 10) as usize],
            UNITS[(n % 10) as usize]
        ),
    }
}

fn joined_under_100(n: u64) -> String {
    match n {
        0..=19 => JOINED[n as usize].into(),
        _ if n.is_multiple_of(10) => TENS_JOINED[(n / 10) as usize].into(),
        _ => format!(
            "{}{}",
            TENS_JOINED[(n / 10) as usize],
            JOINED[(n % 10) as usize]
        ),
    }
}

fn hundreds_prefix(h: u64) -> String {
    match h {
        1 => "එකසිය".into(),
        _ => format!("{}සිය", JOINED[h as usize]),
    }
}

pub fn number(n: u64) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut rest = n;
    if rest >= 1_000_000 {
        parts.push(format!("මිලියන {}", number(rest / 1_000_000)));
        rest %= 1_000_000;
        if rest == 0 {
            return parts.join(" ");
        }
    }
    if rest >= 100_000 {
        let l = rest / 100_000;
        rest %= 100_000;
        parts.push(format!(
            "{}ලක්ෂ{}",
            joined_under_100(l),
            if rest == 0 { "ය" } else { "" }
        ));
    }
    if rest >= 1000 {
        let t = rest / 1000;
        rest %= 1000;
        parts.push(format!(
            "{}{}",
            joined_under_100(t),
            if rest == 0 {
                "දහස"
            } else {
                "දහස්"
            }
        ));
    }
    if rest >= 100 {
        let h = rest / 100;
        rest %= 100;
        if rest == 0 {
            parts.push(if n == 100 {
                "සියය".into()
            } else {
                format!("{}ය", hundreds_prefix(h))
            });
        } else {
            parts.push(hundreds_prefix(h));
        }
    }
    if rest > 0 || parts.is_empty() {
        parts.push(under_100(rest));
    }
    parts.join(" ")
}

fn digits(s: &str) -> String {
    s.chars()
        .filter_map(ascii_digit)
        .map(|d| UNITS[d as usize])
        .collect::<Vec<_>>()
        .join(" ")
}

/// Sinhala digits `෦`–`෯` map to ASCII `0`–`9`. Other characters stay as they are.
pub fn sinhala_digit(c: char) -> Option<char> {
    let n = (c as u32).checked_sub(0x0DE6)?;
    (n <= 9).then_some(char::from(b'0' + n as u8))
}

fn ascii_digit(c: char) -> Option<u32> {
    sinhala_digit(c).unwrap_or(c).to_digit(10)
}

fn is_digit(c: char) -> bool {
    ascii_digit(c).is_some()
}

fn map_sinhala_digits(text: &str) -> String {
    text.chars()
        .map(|c| sinhala_digit(c).unwrap_or(c))
        .collect()
}

const MONTHS: [&str; 12] = [
    "ජනවාරි",
    "පෙබරවාරි",
    "මාර්තු",
    "අප්‍රේල්",
    "මැයි",
    "ජූනි",
    "ජූලි",
    "අගෝස්තු",
    "සැප්තැම්බර්",
    "ඔක්තෝබර්",
    "නොවැම්බර්",
    "දෙසැම්බර්",
];

/// Stems used before වෙනි. Days of the month use the same forms.
const ORDINAL_STEM: [&str; 32] = [
    "",
    "පළ",
    "දෙ",
    "තුන්",
    "හතර",
    "පස්",
    "හය",
    "හත්",
    "අට",
    "නව",
    "දහ",
    "එකොළොස්",
    "දොළොස්",
    "දහතුන්",
    "දාහතර",
    "පහළොස්",
    "දහසය",
    "දාහත්",
    "දහඅට",
    "දහනව",
    "විසි",
    "විසිඑක්",
    "විසිදෙ",
    "විසිතුන්",
    "විසිහතර",
    "විසිපස්",
    "විසිහය",
    "විසිහත්",
    "විසිඅට",
    "විසිනව",
    "තිස්",
    "තිස්එක්",
];

/// Spoken ordinal: 1 → පළවෙනි, 26 → විසිහයවෙනි.
pub fn ordinal(n: u64) -> String {
    if (1..=31).contains(&n) {
        format!("{}වෙනි", ORDINAL_STEM[n as usize])
    } else if n == 0 {
        "බින්දුවවෙනි".into()
    } else {
        format!("{}වෙනි", number(n))
    }
}

fn leap_year(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn days_in_month(year: u64, month: u64) -> u64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn valid_date(day: u64, month: u64, year: u64) -> bool {
    (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month)
}

fn read_uint(c: &[char], mut i: usize, max_digits: usize) -> Option<(u64, usize)> {
    let start = i;
    while i < c.len() && is_digit(c[i]) && i - start < max_digits {
        i += 1;
    }
    if i == start {
        return None;
    }
    let n = c[start..i]
        .iter()
        .map(|ch| sinhala_digit(*ch).unwrap_or(*ch))
        .collect::<String>()
        .parse()
        .ok()?;
    Some((n, i))
}

/// Numeric dates: `2026-12-26`, `26/12/2026`, `26.12.2026`, and the same with `/` or `-`.
/// Day-month-year is the Sri Lankan order when the year is last.
fn parse_date(c: &[char], start: usize) -> Option<(u64, u64, u64, usize)> {
    let first_start = start;
    let (a, i) = read_uint(c, start, 4)?;
    let sep = *c.get(i)?;
    if !matches!(sep, '-' | '/' | '.') {
        return None;
    }
    let (b, j) = read_uint(c, i + 1, 2)?;
    if c.get(j) != Some(&sep) {
        return None;
    }
    let third_start = j + 1;
    let (d, k) = read_uint(c, third_start, 4)?;
    if c.get(k).is_some_and(|ch| is_digit(*ch)) {
        return None;
    }
    let first_len = i - first_start;
    let last_len = k - third_start;
    let (day, month, year) = if first_len == 4 && last_len <= 2 {
        (d, b, a)
    } else if last_len == 4 && first_len <= 2 {
        (a, b, d)
    } else {
        return None;
    };
    valid_date(day, month, year).then_some((day, month, year, k))
}

fn speak_date(day: u64, month: u64, year: u64) -> String {
    // Sinhala reads dates as year, month, then day.
    format!(
        "{} {} {}දා",
        number(year),
        MONTHS[(month - 1) as usize],
        ordinal(day)
    )
}

fn ordinal_suffix(n: u64) -> &'static str {
    match n % 100 {
        11..=13 => "th",
        _ => match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    }
}

fn take_ordinal_suffix(c: &[char], i: usize, n: u64) -> Option<usize> {
    let suffix = ordinal_suffix(n);
    let got: String = c
        .get(i..i + 2)?
        .iter()
        .collect::<String>()
        .to_ascii_lowercase();
    if got == suffix && !c.get(i + 2).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        Some(i + 2)
    } else {
        None
    }
}

/// "1,250.50" / "0771234567" / "12"
fn numeral(s: &str) -> String {
    let (whole, fraction) = match s.split_once('.') {
        Some((w, f)) => (w, Some(f)),
        None => (s, None),
    };
    let plain: String = whole
        .chars()
        .filter(|c| *c != ',')
        .map(|c| sinhala_digit(c).unwrap_or(c))
        .collect();
    let fraction = fraction.map(|f| {
        f.chars()
            .map(|c| sinhala_digit(c).unwrap_or(c))
            .collect::<String>()
    });
    let fraction = fraction.as_deref();
    // Phone numbers and codes are read digit by digit.
    let mut out = if (plain.len() > 1 && plain.starts_with('0')) || plain.len() >= 12 {
        digits(&plain)
    } else {
        number(plain.parse().unwrap_or(0))
    };
    if let Some(f) = fraction {
        out.push_str(" දශම ");
        out.push_str(&digits(f));
    }
    out
}

fn letter_name(c: char) -> &'static str {
    match c.to_ascii_uppercase() {
        'A' => "ඒ",
        'B' => "බී",
        'C' => "සී",
        'D' => "ඩී",
        'E' => "ඊ",
        'F' => "එෆ්",
        'G' => "ජී",
        'H' => "එච්",
        'I' => "අයි",
        'J' => "ජේ",
        'K' => "කේ",
        'L' => "එල්",
        'M' => "එම්",
        'N' => "එන්",
        'O' => "ඕ",
        'P' => "පී",
        'Q' => "කිව්",
        'R' => "ආර්",
        'S' => "එස්",
        'T' => "ටී",
        'U' => "යූ",
        'V' => "වී",
        'W' => "ඩබ්ලිව්",
        'X' => "එක්ස්",
        'Y' => "වයි",
        'Z' => "ඉසෙඩ්",
        _ => "",
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Token {
    Word(String),
    Mark(char),
    /// Explicit silence from SSML `<break>`, in milliseconds.
    Break(u32),
    /// Speaking-rate multiplier from SSML `<prosody rate>`. 1.0 is the default.
    Rate(f32),
}

pub struct Normalizer {
    pub lexicon: HashMap<String, String>,
    /// Written word to IPA phonemes. These win over the spelling lexicon.
    pub phonemes: HashMap<String, String>,
    /// When true, unknown Latin tokens may be read as romanised Sinhala.
    pub singlish: bool,
    /// When true, leftover unknown Latin words are spelled with letter names.
    pub spell_unknown: bool,
}

impl Default for Normalizer {
    fn default() -> Self {
        let lexicon = [
            ("computer", "කොම්පියුටර්"),
            ("phone", "ෆෝන්"),
            ("mobile", "මොබයිල්"),
            ("internet", "ඉන්ටර්නෙට්"),
            ("online", "ඔන්ලයින්"),
            ("video", "වීඩියෝ"),
            ("facebook", "ෆේස්බුක්"),
            ("youtube", "යූටියුබ්"),
            ("whatsapp", "වට්ස්ඇප්"),
            ("google", "ගූගල්"),
            ("email", "ඊමේල්"),
            ("bus", "බස්"),
            ("app", "ඇප්"),
            ("website", "වෙබ්සයිට්"),
            ("web", "වෙබ්"),
            ("software", "සොෆ්ට්වෙයාර්"),
            ("rust", "රස්ට්"),
            ("ok", "ඕකේ"),
            ("km", "කිලෝමීටර්"),
            ("kg", "කිලෝග්‍රෑම්"),
            ("cm", "සෙන්ටිමීටර්"),
            ("m", "මීටර්"),
            ("g", "ග්‍රෑම්"),
            ("january", "ජනවාරි"),
            ("february", "පෙබරවාරි"),
            ("march", "මාර්තු"),
            ("april", "අප්‍රේල්"),
            ("may", "මැයි"),
            ("june", "ජූනි"),
            ("july", "ජූලි"),
            ("august", "අගෝස්තු"),
            ("september", "සැප්තැම්බර්"),
            ("october", "ඔක්තෝබර්"),
            ("november", "නොවැම්බර්"),
            ("december", "දෙසැම්බර්"),
            ("monday", "සඳුදා"),
            ("tuesday", "අඟහරුවාදා"),
            ("wednesday", "බදාදා"),
            ("thursday", "බ්‍රහස්පතින්දා"),
            ("friday", "සිකුරාදා"),
            ("saturday", "සෙනසුරාදා"),
            ("sunday", "ඉරිදා"),
            ("laptop", "ලැප්ටොප්"),
            ("keyboard", "කීබෝඩ්"),
            ("mouse", "මවුස්"),
            ("screen", "ස්ක්‍රීන්"),
            ("download", "ඩවුන්ලෝඩ්"),
            ("upload", "අප්ලෝඩ්"),
            ("password", "පාස්වර්ඩ්"),
            ("browser", "බ්‍රවුසර්"),
            ("server", "සර්වර්"),
            ("wifi", "වයිෆයි"),
            ("bluetooth", "බ්ලූටූත්"),
            ("android", "ඇන්ඩ්‍රොයිඩ්"),
            ("windows", "වින්ඩෝස්"),
            ("linux", "ලිනක්ස්"),
            ("github", "ගිට්හබ්"),
            ("camera", "කැමරා"),
            ("photo", "ෆොටෝ"),
            ("message", "මැසේජ්"),
            ("chat", "චැට්"),
            ("link", "ලින්ක්"),
            ("file", "ෆයිල්"),
            ("folder", "ෆෝල්ඩර්"),
            ("update", "අප්ඩේට්"),
            ("login", "ලොගින්"),
            ("account", "අකවුන්ට්"),
            ("office", "ඔෆිස්"),
            ("ticket", "ටිකට්"),
            ("train", "ට්‍රේන්"),
            ("taxi", "ටැක්සි"),
            ("airport", "එයාපෝට්"),
            ("radio", "රේඩියෝ"),
            ("tv", "ටීවී"),
            ("bank", "බැංකුව"),
            ("school", "පාසල"),
            ("hospital", "රෝහල"),
            ("doctor", "ඩොක්ටර්"),
            ("hotel", "හෝටල්"),
            ("shop", "ෂොප්"),
            ("market", "මාකට්"),
            ("news", "නිවුස්"),
            ("sport", "ක්‍රීඩා"),
            ("team", "කණ්ඩායම"),
            ("match", "මැච්"),
            ("score", "ස්කෝර්"),
            ("covid", "කොවිඩ්"),
            ("chapter", "පරිච්ඡේදය"),
            ("order", "ඕඩර්"),
            ("ready", "රෙඩි"),
            ("please", "ප්ලීස්"),
            ("sorry", "සොරි"),
            ("price", "මිල"),
            ("open", "ඕපන්"),
            ("close", "ක්ලෝස්"),
            ("start", "ස්ටාර්ට්"),
            ("stop", "ස්ටොප්"),
            ("next", "නෙක්ස්ට්"),
            ("back", "බැක්"),
            ("help", "හෙල්ප්"),
            ("name", "නම"),
            ("number", "නම්බර්"),
            ("time", "වේලාව"),
            ("day", "දවස"),
            ("week", "සතිය"),
            ("month", "මාසය"),
            ("year", "අවුරුද්ද"),
        ];
        Self {
            lexicon: lexicon
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            phonemes: HashMap::new(),
            singlish: false,
            spell_unknown: false,
        }
    }
}

impl Normalizer {
    fn lexicon_key(word: &str) -> String {
        if word.is_ascii() {
            word.to_lowercase()
        } else {
            word.to_string()
        }
    }

    /// Teach a pronunciation: `add_word("Colombo", "කොළඹ")`.
    pub fn add_word(&mut self, word: &str, sinhala: &str) {
        self.lexicon
            .insert(Self::lexicon_key(word), sinhala.to_string());
    }

    /// Drop a taught pronunciation. Built-in words are restored to their default spelling.
    pub fn remove_word(&mut self, word: &str) {
        let key = Self::lexicon_key(word);
        match Normalizer::default().lexicon.get(&key) {
            Some(spoken) => {
                self.lexicon.insert(key, spoken.clone());
            }
            None => {
                self.lexicon.remove(&key);
            }
        }
    }

    /// Taught and built-in pronunciations, sorted by the written word.
    pub fn words(&self) -> Vec<(String, String)> {
        let mut rows: Vec<_> = self
            .lexicon
            .iter()
            .map(|(word, sinhala)| (word.clone(), sinhala.clone()))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    }

    /// Pin the IPA phonemes of a written word: `add_phonemes("Colombo", "kˈoɭəmboː")`.
    pub fn add_phonemes(&mut self, word: &str, ipa: &str) {
        self.phonemes
            .insert(Self::lexicon_key(word), ipa.trim().to_string());
    }

    /// Drop a phoneme override.
    pub fn remove_phonemes(&mut self, word: &str) {
        self.phonemes.remove(&Self::lexicon_key(word));
    }

    /// Phoneme overrides, sorted by the written word.
    pub fn phoneme_overrides(&self) -> Vec<(String, String)> {
        let mut rows: Vec<_> = self
            .phonemes
            .iter()
            .map(|(word, ipa)| (word.clone(), ipa.clone()))
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        rows
    }

    /// IPA override for `word`, if one has been taught.
    pub fn phonemes_for(&self, word: &str) -> Option<&str> {
        self.phonemes
            .get(word)
            .or_else(|| self.phonemes.get(&Self::lexicon_key(word)))
            .map(String::as_str)
    }

    /// Load a JSON object of `{ "word": "ipa phonemes" }` entries.
    pub fn load_phonemes_json(&mut self, json: &str) -> Result<usize, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("phoneme JSON: {e}"))?;
        let object = value
            .as_object()
            .ok_or_else(|| "phoneme JSON must be an object of word to IPA".to_string())?;
        let mut added = 0;
        for (word, ipa) in object {
            let Some(spoken) = ipa.as_str() else {
                return Err(format!("phoneme entry {word} must be a string"));
            };
            if word.trim().is_empty() || spoken.trim().is_empty() {
                return Err("phoneme words and IPA must not be empty".into());
            }
            self.add_phonemes(word, spoken);
            added += 1;
        }
        Ok(added)
    }

    /// Load a JSON object of `{ "word": "සිංහල spelling" }` entries.
    pub fn load_lexicon_json(&mut self, json: &str) -> Result<usize, String> {
        let value: serde_json::Value =
            serde_json::from_str(json).map_err(|e| format!("lexicon JSON: {e}"))?;
        let object = value
            .as_object()
            .ok_or_else(|| "lexicon JSON must be an object of word to spelling".to_string())?;
        let mut added = 0;
        for (word, sinhala) in object {
            let Some(spoken) = sinhala.as_str() else {
                return Err(format!("lexicon entry {word} must be a string"));
            };
            if word.trim().is_empty() || spoken.trim().is_empty() {
                return Err("lexicon words and spellings must not be empty".into());
            }
            self.add_word(word, spoken);
            added += 1;
        }
        Ok(added)
    }

    /// Tokens, plus the Latin words nobody taught us to say.
    pub fn tokens(&self, text: &str) -> (Vec<Token>, Vec<String>) {
        let (mut out, mut unknown) = (Vec::new(), Vec::new());
        for piece in ssml::expand(text) {
            match piece {
                Piece::Break(ms) => out.push(Token::Break(ms)),
                Piece::Rate(rate) => out.push(Token::Rate(rate)),
                Piece::Text(part) => {
                    let mapped = map_sinhala_digits(&part);
                    let (tokens, skipped) = self.tokens_plain(&mapped);
                    out.extend(tokens);
                    unknown.extend(skipped);
                }
            }
        }
        (out, unknown)
    }

    fn tokens_plain(&self, text: &str) -> (Vec<Token>, Vec<String>) {
        let c: Vec<char> = text.chars().collect();
        let (mut out, mut unknown) = (Vec::new(), Vec::new());
        let say = |out: &mut Vec<Token>, s: &str| {
            out.extend(s.split_whitespace().map(|w| Token::Word(w.into())))
        };
        let mut i = 0;
        let mut in_money = false;
        while i < c.len() {
            let start = i;
            let ch = c[i];
            if ch == '*' {
                if let Some(end) = c[i + 1..].iter().position(|&x| x == '*') {
                    let inner: String = c[i + 1..i + 1 + end].iter().collect();
                    if !inner.trim().is_empty() {
                        out.push(Token::Break(90));
                        let (tokens, skipped) = self.tokens_plain(&inner);
                        out.extend(tokens);
                        unknown.extend(skipped);
                        out.push(Token::Break(90));
                        i = i + 1 + end + 1;
                        continue;
                    }
                }
                i += 1;
                continue;
            }
            if let Some((spoken, end)) = day_part(&c, i) {
                say(&mut out, spoken);
                i = end;
                continue;
            }
            if let Some((spoken, end)) = take_era(&c, i) {
                say(&mut out, spoken);
                i = end;
                continue;
            }
            // Money: රු. 250 / Rs. 250 / Rs 250 / LKR 250 / රුපියල් 250
            let money = money_prefix(&c, i);
            if let Some(j) = money {
                say(&mut out, "රුපියල්");
                i = j;
                in_money = true;
                continue;
            }
            if let Some((spoken, end)) = take_url(&c, i) {
                say(&mut out, &spoken);
                i = end;
                continue;
            }
            if ch == '+' {
                if let Some((spoken, end)) = take_intl_phone(&c, i) {
                    say(&mut out, &spoken);
                    i = end;
                    continue;
                }
            }
            if let Some((spoken, end)) = take_email(self, &c, i) {
                say(&mut out, &spoken);
                i = end;
                continue;
            }
            if ch == '-' && c.get(i + 1).is_some_and(|d| is_digit(*d)) {
                say(&mut out, "ඍණ");
                i += 1;
                continue;
            }
            if tamil::is_tamil(ch) {
                while i < c.len() && tamil::is_tamil(c[i]) {
                    i += 1;
                }
                let raw: String = c[start..i].iter().collect();
                let spoken = tamil::to_sinhala(&raw);
                if spoken.is_empty() {
                    continue;
                }
                let (tokens, skipped) = self.tokens_plain(&spoken);
                out.extend(tokens);
                unknown.extend(skipped);
                continue;
            }
            if is_digit(ch) {
                if let Some((spoken, end)) = take_list_marker(&c, start) {
                    say(&mut out, &spoken);
                    i = end;
                    continue;
                }
                if let Some((spoken, end)) = take_phone(&c, start) {
                    say(&mut out, &spoken);
                    i = end;
                    continue;
                }
                if let Some((spoken, end)) = take_grouped_identifier(&c, start) {
                    say(&mut out, &spoken);
                    i = end;
                    continue;
                }
                if let Some((day, month, year, end)) =
                    parse_date(&c, start).or_else(|| parse_named_date(&c, start))
                {
                    say(&mut out, &speak_date(day, month, year));
                    i = end;
                    let mut j = i;
                    while c.get(j) == Some(&' ') {
                        j += 1;
                    }
                    let ending_end = (j..c.len()).find(|&k| !is_sinhala(c[k])).unwrap_or(c.len());
                    let ending: String = c[j..ending_end].iter().collect();
                    // "2026-12-26 දා": the spoken date already ends in දා.
                    if ending == "දා" {
                        i = ending_end;
                    } else if ["ක්", "කට", "කි", "ට", "යි", "න්", "ම"].contains(&ending.as_str())
                    {
                        if let Some(Token::Word(w)) = out.last_mut() {
                            w.push_str(&ending);
                        }
                        i = ending_end;
                    }
                    continue;
                }
                while i < c.len()
                    && (c[i].is_ascii_digit()
                        || (matches!(c[i], ',' | '.')
                            && c.get(i + 1).is_some_and(|d| d.is_ascii_digit())))
                {
                    i += 1;
                }
                // Clock times: 7:30, and 7.30 when a separate "ට" (at) follows.
                let hour: String = c[start..]
                    .iter()
                    .take_while(|x| x.is_ascii_digit())
                    .collect();
                let at = start + hour.len();
                let minute: String = c[at..]
                    .iter()
                    .skip(1)
                    .take_while(|x| x.is_ascii_digit())
                    .collect();
                let after_at = (at + 1 + minute.len()).min(c.len());
                let mut after = c[after_at..].iter().skip_while(|x| **x == ' ');
                let day_follows =
                    day_part(&c, after_at).is_some() || latin_day_part(&c, after_at).is_some() || {
                        let mut k = after_at;
                        while c.get(k) == Some(&' ') {
                            k += 1;
                        }
                        day_part(&c, k).is_some()
                    };
                let is_time = minute.len() == 2
                    && match c.get(at) {
                        Some(':') => true,
                        Some('.') => {
                            !in_money
                                && (day_follows
                                    || (after.next() == Some(&'ට')
                                        && after.next().is_none_or(|x| !is_sinhala(*x))))
                        }
                        _ => false,
                    };
                let time = hour
                    .parse::<u64>()
                    .ok()
                    .zip(minute.parse::<u64>().ok())
                    .filter(|(h, m)| is_time && *h <= 24 && *m < 60);
                if time.is_some() {
                    i = at + 3;
                }
                let s: String = c[start..i].iter().collect();
                let several = s.matches('.').count() > 1;
                let cents = s
                    .split_once('.')
                    .filter(|(_, f)| std::mem::take(&mut in_money) && f.len() == 2);
                in_money = false;
                let spoken = if let Some((h, m)) = time {
                    if m == 0 {
                        number(h)
                    } else {
                        format!("{}යි {}", number(h), number(m))
                    }
                } else if let Some((whole, f)) = cents {
                    match f.parse() {
                        Ok(0) => numeral(whole),
                        Ok(n) => format!("{}යි සත {}", numeral(whole), number(n)),
                        Err(_) => numeral(&s),
                    }
                } else if several {
                    s.split('.').map(numeral).collect::<Vec<_>>().join(" ")
                } else {
                    numeral(&s)
                };
                if c.get(i) == Some(&'%') {
                    say(&mut out, "සියයට");
                    i += 1;
                }
                let plain_int = time.is_none()
                    && cents.is_none()
                    && !several
                    && !s.contains('.')
                    && !s.contains(',')
                    && s.chars().all(|ch| ch.is_ascii_digit());
                if plain_int {
                    if let Ok(n) = s.parse::<u64>() {
                        if let Some(end) = take_ordinal_suffix(&c, i, n) {
                            say(&mut out, &ordinal(n));
                            i = end;
                            continue;
                        }
                    }
                }
                if time.is_none() && cents.is_none() && !several {
                    if let Some((frac, end)) = take_fraction(&c, start, i) {
                        say(&mut out, &frac);
                        i = end;
                        continue;
                    }
                    if let Some((spoken, end)) = take_hyphen_sequence(&c, start) {
                        say(&mut out, &spoken);
                        i = end;
                        continue;
                    }
                    if let Some((range, end)) = take_range(&c, start, i) {
                        say(&mut out, &range);
                        i = end;
                        continue;
                    }
                }
                say(&mut out, &spoken);
                if time.is_some() {
                    if let Some((spoken_part, end)) = latin_day_part(&c, i) {
                        say(&mut out, spoken_part);
                        i = end;
                    }
                }
                if let Some((unit, end)) = take_unit(&c, i) {
                    say(&mut out, unit);
                    i = end;
                }
                // "250 ක්", "5ට", "10යි": the ending belongs to the number word.
                let mut j = i;
                while c.get(j) == Some(&' ') {
                    j += 1;
                }
                let end = (j..c.len()).find(|&k| !is_sinhala(c[k])).unwrap_or(c.len());
                let ending: String = c[j..end].iter().collect();
                if ["ක්", "කට", "කි", "ට", "යි", "න්", "ම"].contains(&ending.as_str())
                {
                    if let Some(Token::Word(w)) = out.last_mut() {
                        w.push_str(&ending);
                    }
                    i = end;
                }
                continue;
            }
            if is_sinhala(ch) {
                while i < c.len() && (is_sinhala(c[i]) || matches!(c[i], '\u{200d}' | '\u{200c}')) {
                    i += 1;
                }
                let s: String = c[start..i].iter().collect();
                if self.phonemes_for(&s).is_some() {
                    out.push(Token::Word(s));
                } else {
                    match self.lexicon.get(&s) {
                        Some(v) => say(&mut out, v),
                        None => out.push(Token::Word(s)),
                    }
                }
                continue;
            }
            if ch.is_ascii_alphabetic() {
                if let Some((day, month, year, end)) = parse_named_date(&c, start) {
                    say(&mut out, &speak_date(day, month, year));
                    i = end;
                    continue;
                }
                while i < c.len() && c[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let s: String = c[start..i].iter().collect();
                if self.phonemes_for(&s).is_some() {
                    out.push(Token::Word(s));
                } else if let Some(v) = self
                    .lexicon
                    .get(&s)
                    .or_else(|| self.lexicon.get(&s.to_lowercase()))
                {
                    say(&mut out, v);
                } else if s.len() <= 6 && s.chars().all(|x| x.is_ascii_uppercase()) {
                    if let Some(n) = roman_numeral(&s) {
                        let chapter = previous_word(&out).is_some_and(is_chapter_word);
                        say(&mut out, &if chapter { ordinal(n) } else { number(n) });
                    } else {
                        s.chars().for_each(|x| say(&mut out, letter_name(x)));
                    }
                } else if matches!(s.as_str(), "x" | "X") {
                    say(&mut out, "ගුණ කිරීම");
                } else if self.singlish {
                    if let Some(spoken) = singlish_word(&s) {
                        say(&mut out, spoken);
                    } else if self.spell_unknown {
                        s.chars().for_each(|x| say(&mut out, letter_name(x)));
                    } else {
                        unknown.push(s);
                    }
                } else if self.spell_unknown {
                    s.chars().for_each(|x| say(&mut out, letter_name(x)));
                } else {
                    unknown.push(s);
                }
                continue;
            }
            if ch == '\n' {
                match out.last_mut() {
                    Some(Token::Word(_)) => out.push(Token::Mark('\n')),
                    Some(Token::Mark(mark))
                        if matches!(*mark, '.' | '?' | '!' | ',' | ';' | ':') =>
                    {
                        *mark = '\n';
                    }
                    _ => {}
                }
                i += 1;
                continue;
            }
            let mark = match ch {
                '.' | '…' | '\u{0df4}' => Some('.'),
                ',' | '–' | '—' | '(' | ')' => Some(','),
                '?' | '!' | ';' | ':' => Some(ch),
                _ => None,
            };
            if let Some(m) = mark {
                if matches!(out.last(), Some(Token::Word(_))) {
                    out.push(Token::Mark(m));
                }
            }
            if ch == '+' {
                say(&mut out, "එකතු කිරීම")
            }
            if ch == '=' {
                say(&mut out, "සමානයි")
            }
            if matches!(ch, '×' | '*' | 'x' | 'X')
                && (i == 0 || !c[i - 1].is_ascii_alphabetic())
                && c.get(i + 1).is_none_or(|n| !n.is_ascii_alphabetic())
            {
                say(&mut out, "ගුණ කිරීම");
            }
            if ch == '/' {
                let prev_digit = i > 0 && is_digit(c[i - 1]);
                let next_digit = c.get(i + 1).is_some_and(|n| is_digit(*n));
                if !(prev_digit && next_digit) {
                    say(&mut out, "බෙදීම");
                }
            }
            i += 1;
        }
        (out, unknown)
    }
}

/// Split tokens into utterances: at . ? ! and paragraph breaks, and at a
/// comma (or a word gap) when a sentence grows past what the voice handles well.
pub fn sentences(tokens: Vec<Token>) -> Vec<Vec<Token>> {
    const SOFT: usize = 22;
    const HARD: usize = 40;
    let (mut out, mut now, mut words) = (Vec::new(), Vec::new(), 0);
    for t in tokens {
        let end = match &t {
            Token::Word(_) => {
                words += 1;
                words >= HARD
            }
            Token::Mark('.' | '?' | '!' | '\n') => true,
            Token::Break(_) => true,
            Token::Rate(_) => false,
            Token::Mark(_) => words >= SOFT,
        };
        now.push(t);
        if end {
            out.push(std::mem::take(&mut now));
            words = 0;
        }
    }
    out.push(now);
    out.retain(|s| s.iter().any(|t| matches!(t, Token::Word(_))));
    out
}

/// True when the last spoken word is a Sinhala question ending in ද.
pub fn is_question(sentence: &[Token]) -> bool {
    if matches!(sentence.last(), Some(Token::Mark('?'))) {
        return true;
    }
    sentence.iter().rev().find_map(|token| match token {
        Token::Word(word) => Some(word.ends_with('ද')),
        Token::Mark('.' | '!' | '\n') => None,
        _ => None,
    }) == Some(true)
}

/// Silence after a spoken sentence, in milliseconds.
pub fn pause_ms(sentence: &[Token]) -> u32 {
    match sentence.last() {
        Some(Token::Mark(',' | ';' | ':')) => COMMA_PAUSE_MS,
        Some(Token::Break(ms)) => *ms,
        Some(Token::Mark('?' | '!')) => 320,
        Some(Token::Mark('\n')) => 450,
        Some(Token::Rate(_)) => pause_ms(&sentence[..sentence.len().saturating_sub(1)]),
        _ if is_question(sentence) => 320,
        _ => 220,
    }
}

fn money_prefix(c: &[char], i: usize) -> Option<usize> {
    const MARKS: [&[char]; 6] = [
        &['ර', 'ු', 'ප', 'ි', 'ය', 'ල', '්'],
        &['ර', 'ු'],
        &['R', 's'],
        &['R', 'S'],
        &['L', 'K', 'R'],
        &['l', 'k', 'r'],
    ];
    for mark in MARKS {
        if !c[i..].starts_with(mark) {
            continue;
        }
        if i > 0 && (is_sinhala(c[i - 1]) || c[i - 1].is_ascii_alphabetic()) {
            continue;
        }
        let mut j = i + mark.len();
        while j < c.len() && matches!(c[j], '.' | ' ' | '\u{a0}') {
            j += 1;
        }
        if j < c.len() && is_digit(c[j]) {
            return Some(j);
        }
    }
    None
}

fn take_era(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    const FORMS: [(&[char], &str); 4] = [
        (&['ක', '්', '‍', 'ර', 'ි', '.', 'ව', '.'], "ක්‍රිස්තු වර්ෂ"),
        (&['ක', '්', 'ර', 'ි', '.', 'ව', '.'], "ක්‍රිස්තු වර්ෂ"),
        (&['ක', '්', '‍', 'ර', 'ි', '.', 'ප', 'ූ', '.'], "ක්‍රිස්තු පූර්ව"),
        (&['ක', '්', 'ර', 'ි', '.', 'ප', 'ූ', '.'], "ක්‍රිස්තු පූර්ව"),
    ];
    for (form, spoken) in FORMS {
        if c[i..].starts_with(form) {
            return Some((spoken, i + form.len()));
        }
    }
    None
}

fn month_index(name: &str) -> Option<u64> {
    let lower = name.to_ascii_lowercase();
    const ENGLISH: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    if let Some(i) = ENGLISH.iter().position(|m| *m == lower) {
        return Some(i as u64 + 1);
    }
    MONTHS.iter().position(|m| *m == name).map(|i| i as u64 + 1)
}

fn read_month_name(c: &[char], mut i: usize) -> Option<(u64, usize)> {
    i = skip_spaces(c, i);
    let start = i;
    if c.get(i).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        while c.get(i).is_some_and(|ch| ch.is_ascii_alphabetic()) {
            i += 1;
        }
    } else if c.get(i).is_some_and(|ch| is_sinhala(*ch)) {
        while c
            .get(i)
            .is_some_and(|ch| is_sinhala(*ch) || matches!(ch, '\u{200d}' | '\u{200c}'))
        {
            i += 1;
        }
    } else {
        return None;
    }
    let name: String = c[start..i].iter().collect();
    month_index(&name).map(|month| (month, i))
}

/// `26 December 2026`, `26 දෙසැම්බර් 2026`, `December 26, 2026`.
fn parse_named_date(c: &[char], start: usize) -> Option<(u64, u64, u64, usize)> {
    if let Some((day, after_day)) = read_uint(c, start, 2) {
        if let Some((month, after_month)) = read_month_name(c, after_day) {
            let year_at = skip_spaces(c, after_month);
            if let Some((year, end)) = read_uint(c, year_at, 4) {
                if (year_at < end && end - year_at == 4) && valid_date(day, month, year) {
                    return Some((day, month, year, end));
                }
            }
        }
    }
    let (month, after_month) = read_month_name(c, start)?;
    let day_at = skip_spaces(c, after_month);
    let (day, after_day) = read_uint(c, day_at, 2)?;
    let mut year_at = skip_spaces(c, after_day);
    if c.get(year_at) == Some(&',') {
        year_at = skip_spaces(c, year_at + 1);
    }
    let (year, end) = read_uint(c, year_at, 4)?;
    if end - year_at == 4 && valid_date(day, month, year) {
        Some((day, month, year, end))
    } else {
        None
    }
}

fn day_part(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    const FORMS: [(&[char], &str); 4] = [
        (&['ප', 'ෙ', '.', 'ව', '.'], "පෙරවරු"),
        (&['ප', 'ෙ', '.', 'ව'], "පෙරවරු"),
        (&['ප', '.', 'ව', '.'], "පස්වරු"),
        (&['ප', '.', 'ව'], "පස්වරු"),
    ];
    for (form, spoken) in FORMS {
        if c[i..].starts_with(form) {
            let end = i + form.len();
            if c.get(end).is_none_or(|ch| !is_sinhala(*ch) && *ch != '.') {
                return Some((spoken, end));
            }
        }
    }
    None
}

fn latin_day_part(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    let mut j = i;
    while c.get(j) == Some(&' ') {
        j += 1;
    }
    let start = j;
    while c.get(j).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        j += 1;
    }
    if j == start {
        return None;
    }
    let word: String = c[start..j].iter().collect::<String>().to_ascii_lowercase();
    match word.as_str() {
        "am" => Some(("පෙරවරු", j)),
        "pm" => Some(("පස්වරු", j)),
        _ => None,
    }
}

fn take_unit(c: &[char], i: usize) -> Option<(&'static str, usize)> {
    let mut j = i;
    while c.get(j) == Some(&' ') {
        j += 1;
    }
    if c.get(j) == Some(&'°') {
        j += 1;
        if matches!(c.get(j), Some('C' | 'c')) {
            return Some(("සෙල්සියස්", j + 1));
        }
        return Some(("අංශක", j));
    }
    let start = j;
    while c.get(j).is_some_and(|ch| ch.is_ascii_alphabetic()) {
        j += 1;
    }
    if j == start {
        return None;
    }
    let unit: String = c[start..j].iter().collect::<String>().to_ascii_lowercase();
    let spoken = match unit.as_str() {
        "km" => "කිලෝමීටර්",
        "mm" => "මිලිමීටර්",
        "cm" => "සෙන්ටිමීටර්",
        "kg" => "කිලෝග්‍රෑම්",
        "ml" => "මිලිලීටර්",
        "m" => "මීටර්",
        "g" => "ග්‍රෑම්",
        "l" => "ලීටර්",
        _ => return None,
    };
    Some((spoken, j))
}

fn skip_spaces(c: &[char], mut i: usize) -> usize {
    while c.get(i) == Some(&' ') {
        i += 1;
    }
    i
}

fn take_fraction(c: &[char], start: usize, after_first: usize) -> Option<(String, usize)> {
    if start > 0 && c[start - 1] == '/' {
        return None;
    }
    let slash = skip_spaces(c, after_first);
    if c.get(slash) != Some(&'/') {
        return None;
    }
    let denom_at = skip_spaces(c, slash + 1);
    let (den, end) = read_uint(c, denom_at, 6)?;
    if den == 0 || c.get(end).is_some_and(|ch| is_digit(*ch) || *ch == '/') {
        return None;
    }
    let num: u64 = c[start..after_first]
        .iter()
        .filter(|ch| **ch != ',')
        .map(|ch| sinhala_digit(*ch).unwrap_or(*ch))
        .collect::<String>()
        .parse()
        .ok()?;
    Some((speak_fraction(num, den), end))
}

fn speak_fraction(num: u64, den: u64) -> String {
    match (num, den) {
        (1, 2) => "අඩ".into(),
        (1, 4) => "කාල".into(),
        (3, 4) => "තුන්කාල්".into(),
        _ => format!("{} බෙදීම {}", number(num), number(den)),
    }
}

fn take_range(c: &[char], start: usize, after_first: usize) -> Option<(String, usize)> {
    let dash = skip_spaces(c, after_first);
    if !matches!(c.get(dash), Some('-' | '–' | '—')) {
        return None;
    }
    let second_at = skip_spaces(c, dash + 1);
    let (b, end) = read_uint(c, second_at, 12)?;
    if c.get(end).is_some_and(|ch| matches!(ch, '-' | '/' | '.'))
        && c.get(end + 1).is_some_and(|ch| is_digit(*ch))
    {
        return None;
    }
    let a: u64 = c[start..after_first]
        .iter()
        .filter(|ch| **ch != ',')
        .map(|ch| sinhala_digit(*ch).unwrap_or(*ch))
        .collect::<String>()
        .parse()
        .ok()?;
    Some((format!("{}ේ සිට {} දක්වා", number(a), number(b)), end))
}

fn take_hyphen_sequence(c: &[char], start: usize) -> Option<(String, usize)> {
    if start > 0 && (is_digit(c[start - 1]) || c[start - 1] == '-') {
        return None;
    }
    let mut i = start;
    let mut groups: Vec<String> = Vec::new();
    loop {
        let group_start = i;
        while i < c.len() && is_digit(c[i]) {
            i += 1;
        }
        if i == group_start {
            return None;
        }
        groups.push(c[group_start..i].iter().collect());
        if c.get(i) == Some(&'-') && c.get(i + 1).is_some_and(|ch| is_digit(*ch)) {
            i += 1;
            continue;
        }
        break;
    }
    // Two groups stay a range (`10-20`). Three or more are a list, not a date or a range.
    if groups.len() < 3 {
        return None;
    }
    if c.get(i).is_some_and(|ch| is_digit(*ch) || *ch == '-') {
        return None;
    }
    let identifier = groups.iter().any(|group| group.len() >= 4);
    let spoken = groups
        .iter()
        .map(|group| {
            if identifier {
                digits(group)
            } else {
                numeral(group)
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Some((spoken, i))
}

fn take_intl_phone(c: &[char], start: usize) -> Option<(String, usize)> {
    if c.get(start) != Some(&'+') {
        return None;
    }
    let mut i = start + 1;
    if !c.get(i).is_some_and(|ch| is_digit(*ch)) {
        return None;
    }
    let mut digits_only = String::new();
    while i < c.len() {
        if is_digit(c[i]) {
            digits_only.push(sinhala_digit(c[i]).unwrap_or(c[i]));
            i += 1;
            continue;
        }
        if matches!(c[i], '-' | ' ')
            && c.get(i + 1).is_some_and(|ch| is_digit(*ch))
            && !digits_only.is_empty()
        {
            i += 1;
            continue;
        }
        break;
    }
    // Country code plus a national number, read digit by digit.
    if !(8..=15).contains(&digits_only.len()) {
        return None;
    }
    Some((format!("ප්ලස් {}", digits(&digits_only)), i))
}

/// Space-separated digit groups such as `1234 5678 9012`, read digit by digit.
fn take_grouped_identifier(c: &[char], start: usize) -> Option<(String, usize)> {
    if start > 0 && (is_digit(c[start - 1]) || c[start - 1] == ',' || c[start - 1] == '.') {
        return None;
    }
    let mut i = start;
    let mut groups: Vec<String> = Vec::new();
    loop {
        let group_start = i;
        while i < c.len() && is_digit(c[i]) {
            i += 1;
        }
        let len = i - group_start;
        if !(2..=6).contains(&len) {
            return None;
        }
        groups.push(
            c[group_start..i]
                .iter()
                .map(|ch| sinhala_digit(*ch).unwrap_or(*ch))
                .collect(),
        );
        if c.get(i) == Some(&' ') && c.get(i + 1).is_some_and(|ch| is_digit(*ch)) {
            i += 1;
            continue;
        }
        break;
    }
    let total: usize = groups.iter().map(String::len).sum();
    if groups.len() < 2 || total < 8 {
        return None;
    }
    if c.get(i)
        .is_some_and(|ch| is_digit(*ch) || matches!(ch, '-' | '/' | '.' | ','))
    {
        return None;
    }
    Some((
        groups
            .iter()
            .map(|group| digits(group))
            .collect::<Vec<_>>()
            .join(" "),
        i,
    ))
}

fn at_line_start(c: &[char], start: usize) -> bool {
    let mut i = start;
    while i > 0 && c[i - 1] == ' ' {
        i -= 1;
    }
    i == 0 || c[i - 1] == '\n'
}

/// `1.` / `2.` at the start of a line, not a decimal such as `3.14`.
fn take_list_marker(c: &[char], start: usize) -> Option<(String, usize)> {
    if !at_line_start(c, start) {
        return None;
    }
    let mut i = start;
    while i < c.len() && c[i].is_ascii_digit() && i - start < 2 {
        i += 1;
    }
    if i == start || c.get(i) != Some(&'.') {
        return None;
    }
    if c.get(i + 1).is_some_and(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let n: u64 = c[start..i].iter().collect::<String>().parse().ok()?;
    if n == 0 {
        return None;
    }
    Some((ordinal(n), i + 1))
}

fn roman_numeral(token: &str) -> Option<u64> {
    if token.is_empty() || !token.chars().all(|ch| ch.is_ascii_uppercase()) {
        return None;
    }
    let n = match token {
        "I" => 1,
        "II" => 2,
        "III" => 3,
        "IV" => 4,
        "V" => 5,
        "VI" => 6,
        "VII" => 7,
        "VIII" => 8,
        "IX" => 9,
        "X" => 10,
        "XI" => 11,
        "XII" => 12,
        "XIII" => 13,
        "XIV" => 14,
        "XV" => 15,
        "XVI" => 16,
        "XVII" => 17,
        "XVIII" => 18,
        "XIX" => 19,
        "XX" => 20,
        _ => return None,
    };
    Some(n)
}

fn previous_word(tokens: &[Token]) -> Option<&str> {
    tokens.iter().rev().find_map(|token| match token {
        Token::Word(word) => Some(word.as_str()),
        _ => None,
    })
}

fn is_chapter_word(word: &str) -> bool {
    matches!(
        word.to_ascii_lowercase().as_str(),
        "chapter" | "chapters" | "lesson" | "part"
    ) || matches!(word, "පාඩම" | "පාඩම්" | "පරිච්ඡේදය" | "පරිච්ඡේද")
}

fn take_phone(c: &[char], start: usize) -> Option<(String, usize)> {
    if c.get(start) != Some(&'0') {
        return None;
    }
    let mut i = start;
    let mut digits_only = String::new();
    let mut saw_sep = false;
    while i < c.len() {
        if is_digit(c[i]) {
            digits_only.push(sinhala_digit(c[i]).unwrap_or(c[i]));
            i += 1;
            continue;
        }
        if matches!(c[i], '-' | ' ')
            && c.get(i + 1).is_some_and(|ch| is_digit(*ch))
            && !digits_only.is_empty()
        {
            saw_sep = true;
            i += 1;
            continue;
        }
        break;
    }
    if !saw_sep || !(9..=11).contains(&digits_only.len()) {
        return None;
    }
    Some((digits(&digits_only), i))
}

fn take_email(normalizer: &Normalizer, c: &[char], start: usize) -> Option<(String, usize)> {
    if !(c[start].is_ascii_alphanumeric()) {
        return None;
    }
    let mut i = start;
    while c
        .get(i)
        .is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '+' | '-'))
    {
        i += 1;
    }
    if c.get(i) != Some(&'@') || i == start {
        return None;
    }
    let local: String = c[start..i].iter().collect();
    i += 1;
    let domain_start = i;
    while c
        .get(i)
        .is_some_and(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-'))
    {
        i += 1;
    }
    if i == domain_start || !c[domain_start..i].contains(&'.') {
        return None;
    }
    let domain: String = c[domain_start..i].iter().collect();
    Some((
        format!(
            "{} ඇට් {}",
            speak_address_part(normalizer, &local),
            speak_address_part(normalizer, &domain)
        ),
        i,
    ))
}

fn take_url(c: &[char], start: usize) -> Option<(String, usize)> {
    if start > 0 && (c[start - 1].is_ascii_alphanumeric() || c[start - 1] == '.') {
        return None;
    }
    let rest: String = c[start..].iter().collect::<String>().to_ascii_lowercase();
    let scheme = if rest.starts_with("https://") {
        Some("https")
    } else if rest.starts_with("http://") {
        Some("http")
    } else if rest.starts_with("www.") {
        None
    } else {
        return None;
    };
    let mut i = match scheme {
        Some(name) => start + name.len() + 3,
        None => start,
    };
    let host_start = i;
    while c.get(i).is_some_and(|ch| {
        ch.is_ascii_alphanumeric()
            || matches!(ch, '.' | '/' | '-' | '_' | '?' | '=' | '&' | '%' | '#')
    }) {
        i += 1;
    }
    if scheme.is_none() {
        let host: String = c[host_start..i]
            .iter()
            .collect::<String>()
            .to_ascii_lowercase();
        if !host.starts_with("www.") || !host[4..].contains('.') {
            return None;
        }
    }
    let url: String = c[start..i].iter().collect();
    let spoken = url
        .replace("://", " ")
        .replace(['/', '.', '-', '_', '?', '=', '&', '%', '#'], " ");
    let mut parts = Vec::new();
    for word in spoken.split_whitespace() {
        if word.eq_ignore_ascii_case("https") {
            parts.push("එච් ටී ටී පී එස්".into());
        } else if word.eq_ignore_ascii_case("http") {
            parts.push("එච් ටී ටී පී".into());
        } else if word.chars().all(|ch| ch.is_ascii_digit()) {
            parts.push(digits(word));
        } else {
            parts.push(spell_latin(word));
        }
    }
    Some((parts.join(" "), i))
}

fn speak_address_part(normalizer: &Normalizer, part: &str) -> String {
    part.split(['.', '_', '+', '-'])
        .filter(|s| !s.is_empty())
        .map(|chunk| {
            if let Some(spoken) = normalizer
                .lexicon
                .get(chunk)
                .or_else(|| normalizer.lexicon.get(&chunk.to_lowercase()))
            {
                spoken.clone()
            } else if chunk.chars().all(|ch| ch.is_ascii_digit()) {
                digits(chunk)
            } else {
                spell_latin(chunk)
            }
        })
        .collect::<Vec<_>>()
        .join(" ඩොට් ")
}

fn spell_latin(word: &str) -> String {
    word.chars()
        .map(|ch| {
            if ch.is_ascii_alphabetic() {
                letter_name(ch).to_string()
            } else if let Some(d) = ascii_digit(ch) {
                UNITS[d as usize].to_string()
            } else {
                String::new()
            }
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn singlish_word(word: &str) -> Option<&'static str> {
    Some(match word.to_ascii_lowercase().as_str() {
        "ayubowan" | "ayubovan" => "ආයුබෝවන්",
        "kohomada" => "කොහොමද",
        "bohoma" => "බොහොම",
        "sthuthi" | "stuti" | "istuti" => "ස්තූතියි",
        "mama" => "මම",
        "oya" | "oyaa" => "ඔයා",
        "api" => "අපි",
        "hari" => "හරි",
        "naha" | "nae" => "නැහැ",
        "ow" | "owu" => "ඔව්",
        "mokada" => "මොකද",
        "koheda" => "කොහෙද",
        "gedara" => "ගෙදර",
        "lassanai" | "lassanayi" => "ලස්සනයි",
        "suba" => "සුබ",
        "udasanak" | "udesanak" => "උදෑසනක්",
        "rata" => "රට",
        "sinhala" => "සිංහල",
        "katha" | "kata" => "කතා",
        "karanna" => "කරන්න",
        "enawa" => "එනවා",
        "yanawa" => "යනවා",
        _ => return None,
    })
}
