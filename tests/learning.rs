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
