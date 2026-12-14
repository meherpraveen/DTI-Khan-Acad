use adult_learning::{
    catalog::{PATHS, STEPS, TOPICS, find, search},
    learner::Learner,
};
use std::collections::BTreeSet;

#[test]
fn every_path_has_media_and_a_completable_sequence() {
    let mut slugs = BTreeSet::new();
    let mut user = Learner::default();
    for path in PATHS {
        assert!(slugs.insert(path.slug));
        assert!((1..TOPICS.len()).contains(&path.topic));
        assert!(std::path::Path::new("static").join(path.image()).is_file());
        for (index, lesson) in path.lessons.iter().enumerate() {
            assert!((2..=5).contains(&lesson.minutes));
            assert!(lesson.answer < lesson.options.len());
            assert_eq!(lesson.options.iter().collect::<BTreeSet<_>>().len(), 3);
            assert_eq!(user.resume(path), path.link(index, false));
            assert!(user.answer(path, index, lesson.answer, 100));
            assert_eq!(user.count(path), index + 1);
        }
        assert_eq!(user.count(path), STEPS);
    }
    assert!(user.next().is_none());
    assert_eq!(user.activity(100), STEPS * PATHS.len());
    assert_eq!(user.review().len(), 5);
}

#[test]
fn questions_from_the_workshop_reach_the_right_skill() {
    for (query, best) in [
        ("How do I write down what I spend?", "budget"),
        ("How do I track my spending?", "budget"),
        ("How do I start budgeting?", "budget"),
        ("How do I keep track of money for my shop?", "shop"),
        ("HOW DO I START JOURNALING?", "journal"),
        ("How do I sew a button back on?", "sewing"),
        ("How do I make a festival poster?", "poster"),
        ("Mindfulness", "mindfulness"),
        ("Excel", "sheets"),
    ] {
        assert_eq!(search(query).first().map(|p| p.slug), Some(best), "{query}");
    }
    for ambiguous in ["money", "budget"] {
        let results = search(ambiguous);
        assert!(
            results.contains(&find("budget").unwrap()) && results.contains(&find("shop").unwrap())
        );
    }
    assert!(search("zoology").is_empty());
    assert!(search("").into_iter().eq(PATHS.iter()));
}

#[test]
fn skips_and_wrong_answers_cannot_award_progress() {
    let p = &PATHS[0];
    let mut user = Learner::default();
    assert!(!user.answer(p, 1, p.lessons[1].answer, 12));
    assert!(!user.answer(p, 0, (p.lessons[0].answer + 1) % 3, 12));
    assert!(!user.answer(p, usize::MAX, 0, 12));
    assert_eq!(user.count(p), 0);
    assert_eq!(user.streak(12), 0);
    assert!(user.review().is_empty());
}

#[test]
fn resume_draft_and_bookmark_survive_storage_round_trip() {
    let p = &PATHS[1];
    let mut user = Learner::default();
    user.toggle(p.slug);
    user.visit(p, 0, false);
    user.courses.get_mut(p.slug).unwrap().notes[0] = "A quiet morning ☕".into();
    user.visit(p, 0, true);
    let mut loaded = Learner::parse(&serde_json::to_string(&user).unwrap()).unwrap();
    assert_eq!(loaded, user);
    assert!(loaded.saved.contains(p.slug));
    loaded.toggle(p.slug);
    assert!(!loaded.saved.contains(p.slug));
    assert_eq!(loaded.resume(p), p.link(0, true));
    assert!(loaded.answer(p, 0, p.lessons[0].answer, 30));
    assert_eq!(loaded.resume(p), p.link(1, false));
    loaded.visit(&PATHS[0], 0, false);
    assert_eq!(loaded.next(), Some(&PATHS[0]));
    loaded.visit(p, 1, true);
    loaded.visit(p, 0, false);
    assert_eq!(loaded.next(), Some(p));
    assert_eq!(loaded.resume(p), p.link(1, true));
}

#[test]
fn review_counts_once_per_day_and_streak_has_until_midnight() {
    let p = &PATHS[0];
    let mut user = Learner::default();
    for day in [300, 300, 301, 302] {
        assert!(user.answer(p, 0, p.lessons[0].answer, day));
        assert_eq!(user.activity(day), 1);
        assert_eq!(user.count(p), 1);
    }
    assert_eq!(user.streak(302), 3);
    assert_eq!(user.streak(303), 3);
    assert_eq!(user.streak(304), 0);
    user.answer(p, 1, p.lessons[1].answer, 304);
    assert_eq!(user.streak(304), 1);
    assert_eq!(user.review()[0], (p, 0));
    user.answer(p, 0, p.lessons[0].answer, 305);
    assert_eq!(user.review()[0], (p, 1));
}

#[test]
fn stale_or_damaged_storage_cannot_expose_out_of_range_lessons() {
    assert!(Learner::parse("oops").is_err());
    let data=Learner::parse(r#"{"saved":["gone","budget"],"goal":77,"courses":{"budget":{"mastered":500},"missing":{}},"recent":["budget","budget","missing"]}"#).unwrap();
    assert_eq!(data.goal, 3);
    assert_eq!(data.count(&PATHS[0]), STEPS);
    assert_eq!(data.courses.len(), 1);
    assert_eq!(data.recent, vec!["budget"]);
    assert_eq!(data.saved.len(), 1);
    assert_eq!(data.review().len(), STEPS);
}

#[test]
fn plan_uses_preferences_bookmarks_and_prior_practice_without_unlocking_steps() {
    let mut user = Learner::default();
    user.prefs.configured = true;
    user.prefs.topics.insert(1);
    assert_eq!(user.pick().slug, "budget");
    user.prefs.level = 1;
    let investing = find("investing").unwrap();
    assert_eq!(user.pick().slug, "shop");
    user.toggle("investing");
    assert_eq!(user.pick().slug, "investing");
    user.visit(investing, 0, false);
    assert_eq!(user.pick().slug, "shop");
    user.prefs.minutes = 2;
    assert_eq!(user.suggested_link(investing, 10), "#/quick/investing/1");
    assert_eq!(user.count(investing), 0);
    assert!(user.answer(investing, 0, investing.lessons[0].answer, 10));
    assert!(!user.revision_due(10));
    assert!(user.revision_due(11));
    assert_eq!(user.suggested_link(user.pick(), 11), "#/review");
    user.answer(investing, 0, investing.lessons[0].answer, 11);
    assert!(!user.revision_due(13));
    assert!(user.revision_due(14));
    user.prefs.minutes = 20;
    assert_eq!(user.suggested_link(investing, 14), "#/path/investing");
}

#[test]
fn old_and_invalid_preferences_get_safe_defaults() {
    let user = Learner::parse(r#"{"prefs":{"minutes":99,"aim":99,"mode":999,"topics":[0,1,22],"level":42},"positions":{"bad":55}}"#).unwrap();
    assert_eq!(user.prefs.minutes, 5);
    assert_eq!(user.prefs.topics, BTreeSet::from([1]));
    assert!(user.prefs.mode < adult_learning::plan::MODES.len());
    assert!(user.prefs.level < adult_learning::plan::LEVELS.len());
    assert!(user.positions.is_empty());
}

#[test]
fn translations_cover_all_lessons_and_keep_answers_distinct() {
    for language in [
        "hi", "te", "ta", "bn", "mr", "kn", "gu", "ml", "pa", "or", "as",
    ] {
        let data = std::fs::read_to_string(format!("static/i18n/{language}.json")).unwrap();
        let words: std::collections::BTreeMap<String, String> =
            serde_json::from_str(&data).unwrap();
        for key in [
            "What do you want to learn?",
            "Ask a question or find a lesson…",
            "Free, bite-sized lessons for everyday life.",
            "Popular",
            "First salary",
            "Make your salary last.",
            "Find your daily spending limit and see how a surprise bill changes it.",
            "Plan my month",
            "No bank details needed",
            "Explore courses",
            "Start course",
            "Course content",
            "Learn by doing",
            "Resume practice",
            "View learning record",
            "Compare weekly travel costs",
            "Split the chores",
            "Attach file",
            "All lessons",
            "Payday planner",
            "Money available now",
            "Bills and essentials still due",
            "Savings to set aside",
            "Days until payday",
            "Phone repair",
            "Daily spending limit",
            "Edit the example. Your numbers are cleared when you leave this page.",
            "Until payday",
            "Enter 1 to 31 days.",
            "Enter up to 8 digits in whole rupees.",
            "Try a surprise bill",
            "Essentials",
            "There’s a gap. Check bills and due dates before spending more.",
            "per day, rounded down",
            "Download plan",
            "Check the highlighted fields.",
            "Can you spend ₹150 every day without touching bills or savings?",
            "Yes",
            "No",
            "Sign in",
            "Quick Learn",
            "Deep Dive",
            "Learning language",
            "Explore",
            "Quick overview",
            "Earlier answers",
            "Recommended courses",
            "Search YouTube",
            "Ask or reply…",
            "Course fees and languages vary by provider.",
            "Watch videos",
            "Show less",
            "Learning preferences",
        ] {
            assert_ne!(words[key], key, "{language} {key}");
        }
        for p in PATHS {
            assert!(!words[p.name].is_empty());
            for (i, l) in p.lessons.iter().enumerate() {
                assert!(
                    std::path::Path::new(&format!("static/watch/{}-{}.mp4", p.slug, i + 1))
                        .is_file()
                );
                for key in [
                    l.title,
                    l.outcome,
                    l.explanation,
                    l.example,
                    l.task,
                    l.question,
                    l.why,
                    l.hint,
                ] {
                    assert!(
                        words.get(key).is_some_and(|v| !v.trim().is_empty()),
                        "{language} {key}"
                    );
                }
                assert_eq!(
                    l.options
                        .map(|s| &words[s])
                        .into_iter()
                        .collect::<BTreeSet<_>>()
                        .len(),
                    3,
                    "{language} {}",
                    l.title
                );
            }
        }
    }
}

#[test]
fn previews_preserve_numbers_and_stop_at_a_sentence_or_word_boundary() {
    use adult_learning::catalog::overview;
    assert_eq!(
        overview("Pay ₹5.50 now. Save ₹2.50. Another step."),
        "Pay ₹5.50 now. Save ₹2.50."
    );
    assert_eq!(
        overview("पहले बजट बनाएँ। फिर खर्च जोड़ें। अपने लक्ष्य लिखें।"),
        "पहले बजट बनाएँ। फिर खर्च जोड़ें।"
    );
    assert_eq!(
        overview(&format!("एक उदाहरण। {}", "a longer sentence ".repeat(20))),
        "एक उदाहरण।"
    );
    assert_eq!(overview(&"अ".repeat(200)).chars().count(), 181);
    let long = overview(&"long example ".repeat(60));
    assert!(long.chars().count() <= 181);
    assert!(long.ends_with("example…") || long.ends_with("long…"));
}

#[test]
fn task_queries_cover_all_four_areas_without_accidental_prefix_matches() {
    use adult_learning::catalog::task_intent;
    for (query, slug, step) in [
        ("How do I use my phone?", "phone", 0),
        ("Where did I download my bus ticket?", "phone", 1),
        ("Where is my PDF?", "phone", 1),
        ("How do I email my CV to a shop?", "phone", 2),
        ("मोबाइल में फ़ाइल कहाँ है?", "phone", 1),
        (
            "How do I check my pending UPI payment on my phone?",
            "payments",
            2,
        ),
        ("My household budget with roommates", "budget", 0),
        ("I get paid weekly", "budget", 0),
        ("पहली तनख्वाह", "budget", 0),
        ("Budget for school fees", "budget", 1),
        ("Can I afford a surprise phone repair?", "budget", 2),
        ("Track a shop's cash", "shop", 0),
        ("Shop profit", "shop", 1),
        ("Cash drawer mismatch", "shop", 2),
        ("Household chores", "chores", 0),
        ("How can I clean my kitchen?", "chores", 0),
        ("घर की सफाई कैसे करें?", "chores", 0),
        ("बर्तन कैसे धोएँ?", "chores", 0),
        ("Wash the dishes", "chores", 0),
        ("How should I wash my clothes?", "chores", 1),
        ("कपड़े कैसे धोएं?", "chores", 1),
        ("Can I share chores with my roommate?", "chores", 2),
        ("What should I check before a road trip?", "vehicle", 0),
        ("Car service", "vehicle", 1),
        ("सर्विस स्कूटर", "vehicle", 1),
        ("Flat tyre on a two-wheeler", "vehicle", 2),
        ("Scooter petrol cost", "commute", 0),
        ("Compare the bus vs a scooter", "commute", 1),
        ("How much is my monthly car payment?", "commute", 2),
    ] {
        assert_eq!(task_intent(query), Some((slug, step)), "{query}");
        assert_eq!(search(query), [find(slug).unwrap()], "{query}");
    }
    assert_eq!(search("care for indoor plants")[0].slug, "plants");
    assert_eq!(search("sew a button on my clothes")[0].slug, "sewing");
}

#[test]
fn a_saved_retry_and_review_resume_without_awarding_unearned_credit() {
    let mut user = Learner::default();
    let phone = find("phone").unwrap();
    let first = phone.lessons[0].answer;
    let miss = (first + 1) % 3;
    assert!(!user.answer(phone, 0, miss, 10));
    user = Learner::parse(&serde_json::to_string(&user).unwrap()).unwrap();
    assert_eq!(user.courses["phone"].retry, Some(miss));
    assert_eq!(user.resume(phone), "#/lesson/phone/1/practice");
    assert_eq!(user.activity(10), 0);
    for (index, l) in phone.lessons.iter().enumerate() {
        assert!(user.answer(phone, index, l.answer, 10));
        assert_eq!(user.courses["phone"].retry, None);
    }
    assert_eq!(user.resume(phone), "#/record/phone");
    let deck = user.review();
    user.save_review(11, &deck, 1);
    user = Learner::parse(&serde_json::to_string(&user).unwrap()).unwrap();
    assert_eq!(user.resume_review(11), (deck.clone(), 1));
    assert_eq!(user.resume_review(12).1, 0);
    user.save_review(11, &deck, deck.len());
    assert_eq!(user.resume_review(11).1, 0);
    let stale=Learner::parse(r#"{"flashcard":["phone",99,1],"courses":{"phone":{"retry":80}},"review_session":{"day":11,"items":[["phone",99]],"index":0}}"#).unwrap();
    assert!(stale.flashcard.is_none());
    assert_eq!(stale.courses["phone"].retry, None);
    assert!(stale.resume_review(11).0.is_empty());
}
