//! A small, deterministic recommender. No learner history leaves this browser.
use crate::catalog::{PATHS, Path, STEPS, TOPICS, Text, find};
use crate::learner::Learner;
use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::BTreeSet};

pub const TIMES: [u8; 4] = [2, 5, 10, 20];
pub const MODES: [Text; 4] = ["Read", "Listen", "Watch", "Flashcards"];
pub const LEVELS: [Text; 3] = ["New to this", "Some experience", "Refreshing skills"];
pub const AIMS: [Text; 4] = [
    "Everyday confidence",
    "Grow at work",
    "Manage money",
    "Try a hobby",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub topics: BTreeSet<usize>,
    pub aim: usize,
    pub level: usize,
    pub minutes: u8,
    pub mode: usize,
    pub configured: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            topics: BTreeSet::new(),
            aim: 0,
            level: 0,
            minutes: 5,
            mode: 0,
            configured: false,
        }
    }
}
impl Preferences {
    pub fn validate(&mut self) {
        self.topics.retain(|i| (1..TOPICS.len()).contains(i));
        if !TIMES.contains(&self.minutes) {
            self.minutes = 5;
        }
        self.mode = self.mode.min(MODES.len() - 1);
        self.aim = self.aim.min(AIMS.len() - 1);
        self.level = self.level.min(LEVELS.len() - 1);
    }
}
pub fn reason(user: &Learner, path: &Path) -> Text {
    if user.count(path) == STEPS {
        "Refresh a skill"
    } else if user.courses.contains_key(path.slug) {
        "Pick up where you left off"
    } else if user.saved.contains(path.slug) {
        "From your saved lessons"
    } else if user.prefs.topics.contains(&path.topic) {
        "Based on your interests"
    } else if user.prefs.configured {
        "For your goal"
    } else {
        "A good place to start"
    }
}

impl Learner {
    pub fn ranked(&self, paths: Vec<&'static Path>) -> Vec<&'static Path> {
        let mut paths = paths;
        let p = &self.prefs;
        let prior = self
            .recent
            .iter()
            .take(4)
            .filter_map(|id| find(id))
            .collect::<Vec<_>>();
        paths.sort_by_key(|path| {
            let done = self.count(path);
            let l = &path.lessons[done % STEPS];
            let mut score = 0i32;
            if p.topics.contains(&path.topic) {
                score += 60
            }
            let fit = match p.aim {
                1 => path.topic == 5 || path.slug == "shop",
                2 => path.topic == 1 || path.slug == "discount",
                3 => matches!(path.topic, 3 | 4) || path.slug == "journal",
                _ => false,
            };
            if fit {
                score += 29
            }
            if self.saved.contains(path.slug) {
                score += 38
            }
            for (i, other) in prior.iter().enumerate() {
                if other.topic == path.topic {
                    score += 8 - 2 * i as i32
                }
                if path.slug == other.slug && done < STEPS {
                    score += 48 - 8 * i as i32
                }
            }
            if p.minutes <= 5 && l.minutes <= p.minutes {
                score += 8
            }
            if p.level == 1 && matches!(path.slug, "shop" | "investing" | "sheets" | "web") {
                score += 10
            }
            if done == STEPS {
                score -= 160
            }
            Reverse(score)
        });
        paths
    }

    pub fn pick(&self) -> &'static Path {
        let choices = self.ranked(PATHS.iter().collect());
        choices
            .iter()
            .copied()
            .find(|p| Some(*p) != self.next() && self.count(p) < STEPS)
            .unwrap_or(choices[0])
    }

    pub fn suggested_link(&self, path: &Path, day: i32) -> String {
        let p = &self.prefs;
        let step = self.count(path) % STEPS;
        if p.minutes == 2 && self.revision_due(day) {
            return "#/review".into();
        }
        if p.minutes == 10 {
            return self.resume(path);
        }
        if p.minutes >= 20 {
            return format!("#/path/{}", path.slug);
        }
        if p.minutes == 2 || p.mode == 3 || p.level == 2 {
            return format!("#/quick/{}/{}", path.slug, step + 1);
        }
        self.resume(path)
    }
}
