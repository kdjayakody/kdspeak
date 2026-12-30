//! Split long text into audiobook chapters.

/// One chapter: a title and the text to speak.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chapter {
    pub title: String,
    pub text: String,
}

/// Split `text` at Markdown headings or a line that is only `---`.
/// Text with no such marker becomes a single chapter.
pub fn split(text: &str) -> Vec<Chapter> {
    let mut chapters = Vec::new();
    let mut title = String::from("Chapter 1");
    let mut body = String::new();
    let mut numbered = 1usize;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            push_chapter(&mut chapters, &title, &body);
            numbered += 1;
            title = format!("Chapter {numbered}");
            body.clear();
            continue;
        }
        if let Some(heading) = heading_title(trimmed) {
            if !body.trim().is_empty() || !chapters.is_empty() {
                push_chapter(&mut chapters, &title, &body);
                body.clear();
            }
            title = heading;
            numbered = chapters.len() + 1;
            continue;
        }
        if !body.is_empty() {
            body.push('\n');
        }
        body.push_str(line);
    }
    push_chapter(&mut chapters, &title, &body);
    if chapters.is_empty() {
        chapters.push(Chapter {
            title: "Chapter 1".into(),
            text: text.trim().to_string(),
        });
    }
    chapters
}

fn heading_title(line: &str) -> Option<String> {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let title = line[hashes..].trim();
    if title.is_empty() {
        None
    } else {
        Some(title.to_string())
    }
}

fn push_chapter(chapters: &mut Vec<Chapter>, title: &str, body: &str) {
    let text = body.trim();
    if text.is_empty() && chapters.is_empty() && title == "Chapter 1" {
        return;
    }
    if text.is_empty() {
        return;
    }
    chapters.push(Chapter {
        title: title.to_string(),
        text: text.to_string(),
    });
}

/// JSON index of chapter titles and file names.
pub fn index_json(chapters: &[Chapter]) -> String {
    let rows: Vec<serde_json::Value> = chapters
        .iter()
        .enumerate()
        .map(|(i, chapter)| {
            serde_json::json!({
                "title": chapter.title,
                "file": format!("chapter-{:02}.wav", i + 1),
            })
        })
        .collect();
    serde_json::to_string_pretty(&rows).unwrap_or_else(|_| "[]".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings_make_chapters() {
        let chapters = split("## පළමුව\nආයුබෝවන්.\n## දෙවනුව\nමම කියවමි.");
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "පළමුව");
        assert!(chapters[1].text.contains("කියවමි"));
    }

    #[test]
    fn plain_text_is_one_chapter() {
        let chapters = split("ආයුබෝවන්. මම කියවමි.");
        assert_eq!(chapters.len(), 1);
        assert_eq!(chapters[0].title, "Chapter 1");
    }
}
