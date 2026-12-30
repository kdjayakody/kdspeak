//! Tamil script -> Sinhala letters.
//!
//! Sri Lankan text sometimes includes a Tamil name or a short Tamil phrase.
//! KDSpeak maps those letters onto the nearest Sinhala letters so the Sinhala
//! voice can speak the word instead of dropping it. The mapping is a
//! transliteration, not a Tamil pronunciation model.
//!
//! Independent vowels, consonants, vowel signs, the pulli, and Tamil digits
//! are listed in [`TABLE`]. Unmapped Tamil marks are skipped.

/// Tamil character to Sinhala spelling. Longer keys are not used; each Tamil
/// scalar maps on its own.
pub const TABLE: &[(char, &str)] = &[
    ('ஃ', "ඃ"),
    ('அ', "අ"),
    ('ஆ', "ආ"),
    ('இ', "ඉ"),
    ('ஈ', "ඊ"),
    ('உ', "උ"),
    ('ஊ', "ඌ"),
    ('எ', "එ"),
    ('ஏ', "ඒ"),
    ('ஐ', "ඓ"),
    ('ஒ', "ඔ"),
    ('ஓ', "ඕ"),
    ('ஔ', "ඖ"),
    ('க', "ක"),
    ('ங', "ඞ"),
    ('ச', "ච"),
    ('ஜ', "ජ"),
    ('ஞ', "ඤ"),
    ('ட', "ට"),
    ('ண', "ණ"),
    ('த', "ත"),
    ('ந', "න"),
    ('ன', "න"),
    ('ப', "ප"),
    ('ம', "ම"),
    ('ய', "ය"),
    ('ர', "ර"),
    ('ற', "ර"),
    ('ல', "ල"),
    ('ள', "ළ"),
    ('ழ', "ළ"),
    ('வ', "ව"),
    ('ஶ', "ශ"),
    ('ஷ', "ෂ"),
    ('ஸ', "ස"),
    ('ஹ', "හ"),
    ('ா', "ා"),
    ('ி', "ි"),
    ('ீ', "ී"),
    ('ு', "ු"),
    ('ூ', "ූ"),
    ('ெ', "ෙ"),
    ('ே', "ේ"),
    ('ை', "ෛ"),
    ('ொ', "ො"),
    ('ோ', "ෝ"),
    ('ௌ', "ෞ"),
    ('்', "්"),
    ('௦', "0"),
    ('௧', "1"),
    ('௨', "2"),
    ('௩', "3"),
    ('௪', "4"),
    ('௫', "5"),
    ('௬', "6"),
    ('௭', "7"),
    ('௮', "8"),
    ('௯', "9"),
];

/// True for a Tamil-block scalar, including digits and the pulli.
pub fn is_tamil(c: char) -> bool {
    ('\u{0b80}'..='\u{0bff}').contains(&c)
}

/// Transliterate one Tamil run into Sinhala letters. Unknown marks are dropped.
pub fn to_sinhala(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        if let Some((_, sinhala)) = TABLE.iter().find(|(tamil, _)| *tamil == ch) {
            out.push_str(sinhala);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_a_tamil_name() {
        assert_eq!(to_sinhala("முருகன்"), "මුරුකන්");
        assert_eq!(to_sinhala("வணக்கம்"), "වණක්කම්");
    }
}
