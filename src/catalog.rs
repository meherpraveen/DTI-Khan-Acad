//! Stable slugs form both bookmarks and storage keys. Append steps to a path in order.
pub type Text = &'static str;
pub const STEPS: usize = 3;
pub const TOPICS: [(&str, &str); 8] = [
    ("All topics", "grid-2x2"),
    ("Money", "wallet"),
    ("Wellbeing", "heart"),
    ("Home & DIY", "house"),
    ("Creativity", "palette"),
    ("Work & Tech", "laptop"),
    ("Math", "calculator"),
    ("Our world", "globe"),
];

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Path {
    pub slug: Text,
    pub name: Text,
    pub topic: usize,
    pub tags: Text,
    pub lessons: [Lesson; STEPS],
}

#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Lesson {
    pub title: Text,
    pub minutes: u8,
    pub outcome: Text,
    pub explanation: Text,
    pub example: Text,
    pub task: Text,
    pub question: Text,
    pub options: [Text; 3],
    pub answer: usize,
    pub hint: Text,
    pub why: Text,
}

impl Path {
    pub fn image(&self) -> String {
        format!("images/{}.webp", self.slug)
    }
    pub fn link(&self, step: usize, practice: bool) -> String {
        format!(
            "#/lesson/{}/{}{}",
            self.slug,
            step + 1,
            if practice { "/practice" } else { "" }
        )
    }
}

pub fn find(slug: &str) -> Option<&'static Path> {
    PATHS.iter().find(|p| p.slug == slug)
}

// Keep the search small, deterministic and offline. Weight subject-specific words
// over broad topic terms while allowing partial words as the learner types.
pub fn search(query: &str) -> Vec<&'static Path> {
    let normalized = query.to_lowercase();
    let ignore = "how do can you what is are in it for my me on an to the and with back get of as start want i need learn about beginner beginners use make write keep down everyday using first from";
    let words: Vec<_> = normalized
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() >= 2 && !ignore.split_whitespace().any(|i| i == *s))
        .take(24)
        .collect();
    let mut matches = Vec::new();
    for path in PATHS {
        let names = format!("{} {}", path.name, path.lessons[0].title).to_lowercase();
        let topic = TOPICS[path.topic].0.to_lowercase();
        let follow_up =
            format!("{} {}", path.lessons[1].title, path.lessons[2].title).to_lowercase();
        let score: u32 = words
            .iter()
            .map(|word| {
                let matches_term = |text: &str| {
                    text.split(|c: char| !c.is_alphanumeric())
                        .any(|term| term == *word || (word.len() >= 3 && term.starts_with(word)))
                };
                if matches_term(&names) {
                    7
                } else if matches_term(path.tags) {
                    5
                } else if matches_term(&topic) || matches_term(&follow_up) {
                    2
                } else {
                    0
                }
            })
            .sum();
        if score > 0 || words.is_empty() {
            matches.push((score, path));
        }
    }
    matches.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    matches.into_iter().map(|(_, path)| path).collect()
}

include!("lessons.rs");

/// Keep the search preview short. Stop at whole words (including Indic vowel
/// marks) and keep numbers with decimal points intact.
pub fn overview(text: &str) -> String {
    let mut preview = String::new();
    let mut first_end = None;
    for word in text.split_whitespace() {
        if preview.chars().count() + word.chars().count() + usize::from(!preview.is_empty()) > 180 {
            if let Some(end) = first_end {
                preview.truncate(end);
            } else {
                if preview.is_empty() {
                    preview.extend(word.chars().take(180));
                }
                preview.push('…');
            }
            break;
        }
        if !preview.is_empty() {
            preview.push(' ');
        }
        preview.push_str(word);
        if word.ends_with(['.', '!', '?', '।', '。']) {
            if first_end.is_some() {
                break;
            }
            first_end = Some(preview.len());
        }
    }
    preview
}
