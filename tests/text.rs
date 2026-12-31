use kdspeak::{
    engine::{apply_volume, ipa},
    g2p::Style,
    normalize::*,
};

fn said(t: &str) -> String {
    Normalizer::default()
        .tokens(t)
        .0
        .iter()
        .map(|t| match t {
            Token::Word(w) => w.clone(),
            Token::Mark(c) => c.to_string(),
            Token::Break(ms) => format!("[{ms}ms]"),
            Token::Rate(rate) => format!("[rate {rate}]"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn numbers() {
    for (n, w) in [
        (0, "බින්දුව"),
        (7, "හත"),
        (20, "විස්ස"),
        (26, "විසිහය"),
        (75, "හැත්තෑපහ"),
        (100, "සියය"),
        (300, "තුන්සියය"),
        (138, "එකසිය තිස්අට"),
        (1000, "එක්දහස"),
        (2026, "දෙදහස් විසිහය"),
        (1948, "එක්දහස් නවසිය හතළිස්අට"),
        (250_000, "දෙලක්ෂ පනස්දහස"),
        (100_000, "එක්ලක්ෂය"),
        (3_000_000, "මිලියන තුන"),
    ] {
        assert_eq!(number(n), w);
    }
}

#[test]
fn written_forms() {
    assert_eq!(said("රු. 1,250.50 ක්"), "රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්");
    assert_eq!(said("Rs 500"), "රුපියල් පන්සියය");
    assert_eq!(said("LKR 500"), "රුපියල් පන්සියය");
    assert_eq!(said("රුපියල් 250"), "රුපියල් දෙසිය පනහ");
    assert_eq!(said("25%"), "සියයට විසිපහ");
    assert_eq!(said("3.14"), "තුන දශම එක හතර");
    assert_eq!(said("7.30 ට එන්න"), "හතයි තිහට එන්න");
    assert_eq!(said("10:05"), "දහයයි පහ");
    assert_eq!(said("8.00ට"), "අටට");
    assert_eq!(said("7.30 ටිකක්"), "හත දශම තුන බින්දුව ටිකක්");
    assert_eq!(said("0712"), "බින්දුව හත එක දෙක");
    assert_eq!(said("DNA බස්"), "ඩී එන් ඒ බස්");
    assert_eq!(Normalizer::default().tokens("hello මම").1, ["hello"]);
}

#[test]
fn dates_and_ordinals() {
    assert_eq!(said("2026-12-26"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26/12/2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26.12.2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("2026/01/01"), "දෙදහස් විසිහය ජනවාරි පළවෙනිදා");
    assert_eq!(said("1-2-2024"), "දෙදහස් විසිහතර පෙබරවාරි පළවෙනිදා");
    assert_eq!(said("29.02.2024"), "දෙදහස් විසිහතර පෙබරවාරි විසිනවවෙනිදා");
    assert_eq!(said("26/12/2026 ට"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදාට");
    assert_eq!(said("26.12.2026 දා"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26 December 2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("26 දෙසැම්බර් 2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("December 26, 2026"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("ක්‍රි.ව. 2026"), "ක්‍රිස්තු වර්ෂ දෙදහස් විසිහය");
    // Invalid calendar dates stay as separate numbers.
    assert_eq!(said("32/13/2026"), "තිස්දෙක දහතුන දෙදහස් විසිහය");
    assert_eq!(said("1st"), "පළවෙනි");
    assert_eq!(said("2nd"), "දෙවෙනි");
    assert_eq!(said("3rd"), "තුන්වෙනි");
    assert_eq!(said("4th"), "හතරවෙනි");
    assert_eq!(said("11th"), "එකොළොස්වෙනි");
    assert_eq!(said("21st"), "විසිඑක්වෙනි");
    assert_eq!(said("22nd"), "විසිදෙවෙනි");
    assert_eq!(said("23rd"), "විසිතුන්වෙනි");
    assert_eq!(ordinal(1), "පළවෙනි");
    assert_eq!(ordinal(26), "විසිහයවෙනි");
    // Times and decimals stay as they were.
    assert_eq!(said("7.30 ට එන්න"), "හතයි තිහට එන්න");
    assert_eq!(said("3.14"), "තුන දශම එක හතර");
}

#[test]
fn english_words() {
    assert_eq!(said("December Monday"), "දෙසැම්බර් සඳුදා");
    assert_eq!(said("laptop wifi password"), "ලැප්ටොප් වයිෆයි පාස්වර්ඩ්");
    assert_eq!(said("YouTube Facebook"), "යූටියුබ් ෆේස්බුක්");
    assert_eq!(Normalizer::default().tokens("hello මම").1, ["hello"]);
    assert!(Normalizer::default().lexicon.len() > 23);
    for (word, spoken) in [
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
        ("bus", "බස්"),
        ("ticket", "ටිකට්"),
    ] {
        assert_eq!(said(word), spoken, "{word}");
        assert!(Normalizer::default().tokens(word).1.is_empty(), "{word}");
    }
}

#[test]
fn roman_numerals_and_list_markers() {
    assert_eq!(said("Chapter IV"), "පරිච්ඡේදය හතරවෙනි");
    assert_eq!(said("පාඩම III"), "පාඩම තුන්වෙනි");
    assert_eq!(said("IV"), "හතර");
    assert_eq!(said("3.14"), "තුන දශම එක හතර");
    assert_eq!(said("MINI"), "එම් අයි එන් අයි");
    assert_eq!(said("1. ආයුබෝවන්\n2. ස්තූතියි"), "පළවෙනි ආයුබෝවන් \n දෙවෙනි ස්තූතියි");
}

#[test]
fn tamil_mixed_into_sinhala() {
    let spoken = said("මගේ යාළුවා முருகன் එනවා.");
    assert!(spoken.contains("මුරුකන්"), "{spoken}");
    assert!(spoken.contains("මගේ"), "{spoken}");
    assert_eq!(
        ipa(&Normalizer::default().tokens("ආයුබෝවන්").0, Style::Espeak),
        "ˈaːjubˌoːwən"
    );
    assert!(!said("முருகன்").is_empty());
}

#[test]
fn phonemes() {
    let e = |t: &str, s| ipa(&Normalizer::default().tokens(t).0, s);
    assert_eq!(e("ආයුබෝවන්, මම.", Style::Espeak), "ˈaːjubˌoːwən, mˈɐmə.");
    assert_eq!(e("ශ්‍රී ලංකාව", Style::Espeak), "s ɹˈiː lˈɐŋkaːw");
    assert_eq!(e("ශ්‍රී ලංකාව", Style::Natural), "sɹˈiː lˈɐŋkaːwə");
    // Same letter typed as one sign or as two.
    assert_eq!(e("දේවල්", Style::Espeak), e("දේවල්", Style::Espeak));
}

#[test]
fn never_panics_on_odd_input() {
    for t in [
        "",
        "   ",
        "්",
        "ේ්",
        "\u{200d}",
        "...",
        "රු.",
        "99999999999999999999999",
        "1.2.3",
        "😀 a",
        "ං",
        "123456789012",
        "7:",
        "7:3",
        "7.30",
        "7.",
        "Rs",
        "5km",
        "30°C",
        "පෙ.ව.",
        "7.30 පෙ.ව.",
    ] {
        for s in sentences(Normalizer::default().tokens(t).0) {
            let _ = ipa(&s, Style::Espeak);
        }
    }
    for t in [
        "2026-12-26",
        "26/12/2026",
        "26.12.2026",
        "32/13/2026",
        "1st",
        "11th",
        "2026-",
        "26/",
        "/12/2026",
    ] {
        for s in sentences(Normalizer::default().tokens(t).0) {
            let _ = ipa(&s, Style::Espeak);
        }
    }
}

#[test]
fn units_and_abbreviations() {
    assert_eq!(said("5km"), "පහ කිලෝමීටර්");
    assert_eq!(said("5 km"), "පහ කිලෝමීටර්");
    assert_eq!(said("10 kg"), "දහය කිලෝග්‍රෑම්");
    assert_eq!(said("2.5 m"), "දෙක දශම පහ මීටර්");
    assert_eq!(said("30°C"), "තිහ සෙල්සියස්");
    assert_eq!(said("7.30 පෙ.ව."), "හතයි තිහ පෙරවරු");
    assert_eq!(said("7:30 AM"), "හතයි තිහ පෙරවරු");
    assert_eq!(said("6:15 pm"), "හයයි පහළොව පස්වරු");
    assert_eq!(said("ප.ව. එන්න"), "පස්වරු එන්න");
    // Existing readings stay the same.
    assert_eq!(said("25%"), "සියයට විසිපහ");
    assert_eq!(said("රු. 1,250.50 ක්"), "රුපියල් එක්දහස් දෙසිය පනහයි සත පනහක්");
}

#[test]
fn pauses_follow_punctuation() {
    assert_eq!(
        pause_ms(&[Token::Word("ආයුබෝවන්".into()), Token::Mark(',')]),
        120
    );
    let plan = |t: &str| sentences(Normalizer::default().tokens(t).0);
    let stop = plan("ආයුබෝවන්.");
    assert_eq!(pause_ms(&stop[0]), 220);
    let question = plan("කොහොමද?");
    assert_eq!(pause_ms(&question[0]), 320);
    let bare = plan("ඔයාට කොහොමද");
    assert_eq!(pause_ms(&bare[0]), 320);
    assert!(kdspeak::normalize::is_question(&bare[0]));
    let shout = plan("නවත්තන්න!");
    assert_eq!(pause_ms(&shout[0]), 320);
    let para = plan("පළමු ඡේදය.\n\nදෙවන ඡේදය.");
    assert_eq!(pause_ms(&para[0]), 450);
}

#[test]
fn lexicon_json_round_trip() {
    let mut n = Normalizer::default();
    n.add_word("Colombo", "කොළඹ");
    assert_eq!(said_with(&n, "Colombo"), "කොළඹ");
    n.remove_word("Colombo");
    assert_eq!(n.tokens("Colombo").1, ["Colombo"]);
    n.remove_word("youtube");
    assert_eq!(said_with(&n, "YouTube"), "යූටියුබ්");
    let added = n
        .load_lexicon_json(r#"{ "Colombo": "කොළඹ", "Galle": "ගාල්ල" }"#)
        .unwrap();
    assert_eq!(added, 2);
    assert_eq!(said_with(&n, "Galle Colombo"), "ගාල්ල කොළඹ");
    assert!(n.load_lexicon_json("[]").is_err());
    assert!(n.load_lexicon_json(r#"{ "x": 1 }"#).is_err());
}

fn said_with(n: &Normalizer, t: &str) -> String {
    n.tokens(t)
        .0
        .iter()
        .map(|t| match t {
            Token::Word(w) => w.clone(),
            Token::Mark(c) => c.to_string(),
            Token::Break(ms) => format!("[{ms}ms]"),
            Token::Rate(rate) => format!("[rate {rate}]"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn sinhala_digits() {
    assert_eq!(said("෮"), "අට");
    assert_eq!(said("෨"), "දෙක");
    assert_eq!(said("රු. ෧,෨෫෦"), said("රු. 1,250"));
    assert_eq!(said("෭.෩෦ ට එන්න"), "හතයි තිහට එන්න");
    assert_eq!(said("෨.෩෦ ට"), "දෙකයි තිහට");
    assert_eq!(said("෨/෧/෨෦෨෦"), said("2/1/2020"));
    assert_eq!(said("25%"), "සියයට විසිපහ");
}

#[test]
fn emails_urls_and_phones() {
    let email = said("hello@kdspeak.lk");
    assert!(email.contains("ඇට්"), "{email}");
    assert!(email.contains("ඩොට්"), "{email}");
    assert!(!email.contains("hello"), "{email}");
    let url = said("https://example.com/si");
    assert!(url.contains("එච් ටී ටී පී එස්"), "{url}");
    assert_eq!(said("077-123-4567"), "බින්දුව හත හත එක දෙක තුන හතර පහ හය හත");
    assert_eq!(said("අම්මා-තාත්තා"), "අම්මා තාත්තා");
    let bare = said("www.example.lk");
    assert!(bare.contains("ඩබ්ලිව්"), "{bare}");
    assert!(bare.contains("ඊ"), "{bare}");
    assert!(!bare.contains("www"), "{bare}");
    assert_eq!(
        Normalizer::default().tokens("www.example.lk").1,
        Vec::<String>::new()
    );
    assert_eq!(
        said("+94 77 123 4567"),
        "ප්ලස් නවය හතර හත හත එක දෙක තුන හතර පහ හය හත"
    );
    assert_eq!(said("3 + 4"), "තුන එකතු කිරීම හතර");
}

#[test]
fn fractions_ranges_and_math() {
    assert_eq!(said("1/2"), "අඩ");
    assert_eq!(said("3/4"), "තුන්කාල්");
    assert_eq!(said("2/5"), "දෙක බෙදීම පහ");
    assert_eq!(said("10-20"), "දහයේ සිට විස්ස දක්වා");
    assert_eq!(said("10-20-30"), "දහය විස්ස තිහ");
    assert_eq!(
        said("1234 5678 9012"),
        "එක දෙක තුන හතර පහ හය හත අට නවය බින්දුව එක දෙක"
    );
    assert_eq!(
        said("199012345678"),
        "එක නවය නවය බින්දුව එක දෙක තුන හතර පහ හය හත අට"
    );
    assert_eq!(said("45 ක්"), "හතළිස්පහක්");
    assert_eq!(said("2026-12-26"), "දෙදහස් විසිහය දෙසැම්බර් විසිහයවෙනිදා");
    assert_eq!(said("3 × 4"), "තුන ගුණ කිරීම හතර");
    assert_eq!(said("-5"), "ඍණ පහ");
}

#[test]
fn ssml_subset() {
    let tokens = Normalizer::default()
        .tokens(r#"<speak>ආයුබෝවන්<break time="400ms"/>මම</speak>"#)
        .0;
    assert!(tokens.iter().any(|t| matches!(t, Token::Break(400))));
    let plan = sentences(tokens);
    assert_eq!(pause_ms(&plan[0]), 400);
    assert_eq!(
        said(r#"<speak><say-as interpret-as="characters">ab</say-as></speak>"#),
        "ඒ බී"
    );
    assert_eq!(
        said(r#"<speak><say-as interpret-as="cardinal">12</say-as></speak>"#),
        "දොළහ"
    );
    assert_eq!(
        said(r#"<speak><say-as interpret-as="ordinal">2</say-as></speak>"#),
        "දෙවෙනි"
    );
    assert_eq!(
        said(r#"<speak><say-as interpret-as="telephone">077</say-as></speak>"#),
        "බින්දුව හත හත"
    );
    let slow = said(r#"<speak><prosody rate="slow">හෙමින්</prosody></speak>"#);
    assert!(slow.contains("[rate 0.8]"), "{slow}");
    assert!(slow.contains("හෙමින්"), "{slow}");
    assert_eq!(
        said(r#"<speak><sub alias="කොළඹ">Colombo</sub></speak>"#),
        "කොළඹ"
    );
    assert_eq!(said("ආයුබෝවන්"), "ආයුබෝවන්");
    let emphasised = said("*නවත්තන්න*");
    assert!(emphasised.contains("නවත්තන්න"), "{emphasised}");
    assert!(!emphasised.contains('*'), "{emphasised}");
    let ssml_emphasis = said("<speak>මෙය <emphasis>වැදගත්</emphasis> ය.</speak>");
    assert!(ssml_emphasis.contains("වැදගත්"), "{ssml_emphasis}");
    assert!(!ssml_emphasis.contains('*'), "{ssml_emphasis}");
    let _ = Normalizer::default().tokens("<speak><break");
}

#[test]
fn singlish_is_optional() {
    let mut n = Normalizer::default();
    assert_eq!(n.tokens("ayubowan").1, ["ayubowan"]);
    n.singlish = true;
    assert_eq!(said_with(&n, "ayubowan"), "ආයුබෝවන්");
    for (latin, sinhala) in [
        ("kohomada", "කොහොමද"),
        ("mama", "මම"),
        ("oya", "ඔයා"),
        ("api", "අපි"),
        ("hari", "හරි"),
        ("naha", "නැහැ"),
        ("ow", "ඔව්"),
        ("mokada", "මොකද"),
        ("koheda", "කොහෙද"),
        ("gedara", "ගෙදර"),
        ("sthuthi", "ස්තූතියි"),
        ("bohoma", "බොහොම"),
    ] {
        assert_eq!(said_with(&n, latin), sinhala);
    }
    assert_eq!(said_with(&n, "YouTube"), "යූටියුබ්");
}

#[test]
fn spell_unknown_is_optional() {
    let mut n = Normalizer::default();
    assert_eq!(n.tokens("hello මම").1, ["hello"]);
    n.spell_unknown = true;
    assert_eq!(said_with(&n, "hello මම"), "එච් ඊ එල් එල් ඕ මම");
    assert!(n.tokens("hello මම").1.is_empty());
    n.singlish = true;
    assert_eq!(said_with(&n, "ayubowan"), "ආයුබෝවන්");
    assert_eq!(said_with(&n, "hello"), "එච් ඊ එල් එල් ඕ");
}

#[test]
fn phoneme_overrides_round_trip() {
    let mut n = Normalizer::default();
    n.add_phonemes("Colombo", "kˈoɭəmboː");
    assert_eq!(n.phonemes_for("Colombo"), Some("kˈoɭəmboː"));
    n.remove_phonemes("Colombo");
    assert_eq!(n.phonemes_for("Colombo"), None);
    let added = n
        .load_phonemes_json(r#"{ "KDSpeak": "keː dˈiː spiːk" }"#)
        .unwrap();
    assert_eq!(added, 1);
    let tokens = n.tokens("KDSpeak").0;
    let ipa = kdspeak::engine::ipa_with(&tokens, Style::Espeak, Some(&n));
    assert!(ipa.contains("spiːk"), "{ipa}");
    assert!(n.load_phonemes_json("[]").is_err());
}

#[test]
fn short_comma_stays_in_sentence() {
    let plan = sentences(Normalizer::default().tokens("ආයුබෝවන්, මම.").0);
    assert_eq!(plan.len(), 1);
    assert!(plan[0].iter().any(|t| matches!(t, Token::Mark(','))));
    assert_eq!(COMMA_PAUSE_MS, 120);
}

#[test]
fn pitch_defaults_leave_audio_unchanged() {
    use kdspeak::engine::{pitch_shift, shift_pitch};
    assert_eq!(pitch_shift(1.0), 0.0);
    assert!((pitch_shift(2.0) - 2.0f32.ln()).abs() < 1e-6);
    let audio = [0.0, 0.5, 0.0, -0.5, 0.0];
    assert_eq!(shift_pitch(&audio, 1.0), audio);
    let raised = shift_pitch(&audio, 1.5);
    assert_eq!(raised.len(), audio.len());

    let sample_rate = 22050.0f32;
    let freq = 180.0f32;
    let sine: Vec<f32> = (0..sample_rate as usize)
        .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / sample_rate).sin())
        .collect();
    let crossings = |samples: &[f32]| {
        samples
            .windows(2)
            .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
            .count()
    };
    let base = crossings(&sine[2000..sine.len() - 2000]) as f32;
    for pitch in [0.7f32, 1.4] {
        let shifted = shift_pitch(&sine, pitch);
        assert_eq!(shifted.len(), sine.len());
        let got = crossings(&shifted[2000..shifted.len() - 2000]) as f32;
        let ratio = got / base;
        assert!(
            (ratio - pitch).abs() < 0.08,
            "pitch {pitch} changed frequency by {ratio}"
        );
    }
}

#[test]
fn volume_scales_and_clamps() {
    let mut audio = [0.5, -0.5];
    apply_volume(&mut audio, 1.0);
    assert_eq!(audio, [0.5, -0.5]);
    apply_volume(&mut audio, 0.0);
    assert_eq!(audio, [0.0, 0.0]);
    let mut loud = [0.8];
    apply_volume(&mut loud, 2.0);
    assert_eq!(loud, [1.0]);
}
