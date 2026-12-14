//! Stable slugs form both bookmarks and storage keys. Append steps to a path in order.
pub type Text = &'static str;
pub const STEPS: usize = 3;
pub const TOPICS: [(&str, &str); 9] = [
    ("All topics", "grid-2x2"),
    ("Money", "wallet"),
    ("Wellbeing", "heart"),
    ("Home & DIY", "house"),
    ("Creativity", "palette"),
    ("Work & Tech", "laptop"),
    ("Math", "calculator"),
    ("Our world", "globe"),
    ("Vehicles", "car"),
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

// Some requests identify one precise task. Resolve these before partial word
// scoring ("car" should never send a driver to plant "care"). Preserve Indic
// combining marks, which a split on is_alphanumeric() would detach.
pub fn task_intent(query: &str) -> Option<(Text, usize)> {
    let q = query
        .to_lowercase()
        .replace(|c: char| c.is_ascii_punctuation() || c == '।', " ");
    let q = format!(" {} ", q.split_whitespace().collect::<Vec<_>>().join(" "));
    let has = |terms: &str| {
        terms
            .split('|')
            .any(|term| q.contains(&format!(" {term} ")))
    };
    if has("phone repair|repair bill") && has("budget|salary|surprise|unexpected|afford|pay") {
        return Some(("budget", 2));
    }
    let payment_step = if has("pending|delayed|stuck|लंबित") {
        2
    } else if has("recipient|payee|प्राप्तकर्ता") {
        1
    } else {
        0
    };
    if has("upi|phonepe|phone pe|scam|fraud|यूपीआई|भुगतान|धोखाधड़ी")
    {
        return Some(("payments", payment_step));
    }
    if has(
        "attach|attachment|attachments|attaching|email|e mail|gmail|mail|अटैच|ईमेल|भेजें|ईमेल में|மின்னஞ்சல்|ইমেল|ఇమెయిల్",
    ) {
        return Some(("phone", 2));
    }
    if has(
        "pdf|download|downloads|downloaded|downloaded files|files|फाइल|फ़ाइल|डाउनलोड|पीडीएफ|ফাইল|ஃபைல்|డౌన్లోడ్",
    ) {
        return Some(("phone", 1));
    }
    if has("cash drawer|cash mismatch|गल्ला") || (has("till") && has("count|cash|shop")) {
        return Some(("shop", 2));
    }
    if has("profit|profits|profitability|मुनाफा|मुनाफ़ा|लाभ") {
        return Some(("shop", 1));
    }
    if has("shop|cashbook|cash book|दुकान|दुकानदार") {
        return Some(("shop", 0));
    }
    let vehicle = has(
        "car|cars|scooter|scooty|bike|bikes|motorbike|motorcycle|vehicle|vehicles|two wheeler|tyre|tyres|tire|tires|road trip|pre trip|puncture|roadside|odometer|breakdown|कार|वाहन|गाड़ी|स्कूटर|बाइक|टायर|গাড়ি|கார்|కారు|કાર|ಕಾರ್|കാർ|ਗੱਡੀ|ଗାଡ଼ି",
    );
    let commute = has(
        "commute|commuting|fuel|mileage|petrol|diesel|fare|parking|bus|metro|पेट्रोल|डीजल|माइलेज|ईंधन|बस|किराया खर्च",
    );
    if vehicle
        && has(
            "insurance|payment|payments|own|owning|ownership|emi|monthly|budget|loan|buy|buying|बीमा|किस्त",
        )
    {
        return Some(("commute", 2));
    }
    if commute {
        return Some((
            "commute",
            usize::from(has(
                "vs|versus|compare|cheaper|parking|bus|metro|तुलना|बस|सस्ता",
            )),
        ));
    }
    if vehicle || has("service reminder|vehicle maintenance|service schedule") {
        let step = if has("assistance|puncture|flat|roadside|breakdown|stuck|broke down|पंचर|मदद")
        {
            2
        } else if has(
            "service|maintain|maintenance|servicing|odometer|workshop|reminder|सर्विस|रखरखाव",
        ) {
            1
        } else {
            0
        };
        return Some(("vehicle", step));
    }
    if has("payment|payments") {
        return Some(("payments", payment_step));
    }
    if has(
        "household budget|household expenses|paid weekly|weekly pay|irregular income|variable income|daily wage|daily wages|घर का बजट",
    ) {
        return Some(("budget", 0));
    }
    if has("sew|sewing|hem|stitch|सिलाई") || (has("button") && !has("phone|mobile|android|app"))
    {
        return None;
    }
    if has(
        "roommate|roommates|housemate|housemates|share chores|sharing chores|divide chores|split chores|chore chart|chore rota|बाँटें|बांटें|बाँटना|बांटना",
    ) || (has("divide|split|share|shifts|sharing|split up")
        && has("chores|housework|household|tasks|jobs"))
    {
        return Some(("chores", 2));
    }
    if has("dishes|dishwashing|बर्तन|घरेलू काम") {
        return Some(("chores", 0));
    }
    if has(
        "laundry|washing machine|washer|clothes|care label|धुलाई|कपड़े|कपड़े|कपड़े धोना|ధోవడం|துணி|কাপড়|ವಾಷಿಂಗ್",
    ) {
        return Some(("chores", 1));
    }
    if has(
        "chores|chore|housework|housekeeping|cleaning|clean|tidy|dusting|sweep|mop|सफाई|सफ़ाई|झाड़ू|घर का काम|घर के काम|சுத்தம்|পরিষ্কার",
    ) {
        return Some(("chores", 0));
    }
    if has(
        "phone|smartphone|smart phone|mobile|android|iphone|tech awareness|technology|digital literacy|open an app|open apps|open app|open my apps|use apps|app icon|फोन|फ़ोन|स्मार्टफोन|मोबाइल|ऐप|மொபைல்|ফোন|ఫోన్|ફોન|ಫೋನ್|ഫോൺ|ਫੋਨ|ଫୋନ୍",
    ) {
        return Some(("phone", 0));
    }
    if has("school fees|irregular bills|annual bills|yearly expenses|स्कूल फीस") {
        return Some(("budget", 1));
    }
    if has("surprise bill|surprise repair|adjust budget|unexpected bill|shortfall") {
        return Some(("budget", 2));
    }
    if has(
        "payday|rent|salary|salaries|wages|first paycheck|तनख्वाह|तनख़्वाह|वेतन|सैलरी|खर्चा|बजट|बचत योजना",
    ) {
        return Some(("budget", 0));
    }
    None
}

// Keep the search small, deterministic and offline. Weight subject-specific words
// over broad topic terms while allowing partial words as the learner types.
pub fn search(query: &str) -> Vec<&'static Path> {
    if let Some((slug, _)) = task_intent(query) {
        return find(slug).into_iter().collect();
    }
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
                        .any(|term| term == *word || (word.len() >= 4 && term.starts_with(word)))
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
