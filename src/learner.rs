use crate::catalog::{Path, STEPS, find};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Course {
    pub mastered: usize,
    pub practicing: bool,
    pub notes: [String; STEPS],
    pub expenses: [String; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Learner {
    pub name: String,
    pub goal: usize,
    pub saved: BTreeSet<String>,
    pub recent: Vec<String>,
    pub courses: BTreeMap<String, Course>,
    // A local calendar day maps to unique skills demonstrated that day.
    days: BTreeMap<i32, BTreeSet<String>>,
}

impl Default for Learner {
    fn default() -> Self {
        Self {
            name: String::new(),
            goal: 1,
            saved: Default::default(),
            recent: vec![],
            courses: Default::default(),
            days: Default::default(),
        }
    }
}

impl Learner {
    pub fn parse(raw: &str) -> Result<Self, serde_json::Error> {
        let mut data = serde_json::from_str::<Self>(raw)?;
        data.goal = data.goal.clamp(1, 3);
        data.name = data.name.trim().chars().take(32).collect();
        data.saved.retain(|id| find(id).is_some());
        data.courses.retain(|id, course| {
            course.mastered = course.mastered.min(STEPS);
            for note in &mut course.notes {
                *note = note.chars().take(2000).collect();
            }
            find(id).is_some()
        });
        let mut seen = BTreeSet::new();
        data.recent
            .retain(|id| data.courses.contains_key(id) && seen.insert(id.clone()));
        Ok(data)
    }

    pub fn toggle(&mut self, id: &str) {
        if !self.saved.remove(id) {
            self.saved.insert(id.to_owned());
        }
    }
    pub fn count(&self, path: &Path) -> usize {
        self.courses.get(path.slug).map_or(0, |c| c.mastered)
    }
    pub fn resume(&self, path: &Path) -> String {
        let done = self.count(path);
        if done == STEPS {
            return path.link(0, false);
        }
        let quiz = self.courses.get(path.slug).is_some_and(|c| c.practicing);
        path.link(done, quiz)
    }
    pub fn next(&self) -> Option<&'static Path> {
        self.recent
            .iter()
            .filter_map(|s| find(s))
            .find(|p| self.count(p) < STEPS)
    }
    pub fn visit(&mut self, path: &Path, step: usize, practice: bool) {
        let c = self.courses.entry(path.slug.into()).or_default();
        if step == c.mastered {
            c.practicing = practice;
            self.recent.retain(|s| s != path.slug);
            self.recent.insert(0, path.slug.to_owned());
        }
    }
    pub fn answer(&mut self, path: &Path, step: usize, answer: usize, day: i32) -> bool {
        if step >= STEPS || step > self.count(path) || answer != path.lessons[step].answer {
            return false;
        }
        if step == self.count(path) {
            self.visit(path, step, false);
            self.courses.get_mut(path.slug).unwrap().mastered += 1;
        }
        self.days
            .entry(day)
            .or_default()
            .insert(Self::skill(path, step));
        true
    }
    fn skill(path: &Path, step: usize) -> String {
        format!("{}/{}", path.slug, step)
    }
    pub fn activity(&self, day: i32) -> usize {
        self.days.get(&day).map_or(0, BTreeSet::len)
    }
    pub fn streak(&self, day: i32) -> usize {
        let start = if self.activity(day) > 0 { day } else { day - 1 };
        (0..).take_while(|n| self.activity(start - n) > 0).count()
    }

    /// Bring back the least recently practiced skills first.
    pub fn review(&self) -> Vec<(&'static Path, usize)> {
        let mut deck: Vec<_> = self
            .courses
            .keys()
            .filter_map(|id| find(id))
            .flat_map(|path| (0..self.count(path)).map(move |step| (path, step)))
            .collect();
        deck.sort_by_key(|(p, step)| {
            let key = Self::skill(p, *step);
            self.days
                .iter()
                .rev()
                .find(|(_, items)| items.contains(&key))
                .map(|(day, _)| *day)
        });
        deck.truncate(5);
        deck
    }
}
