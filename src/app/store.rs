use super::*;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct State {
    pub user: Learner,
    pub warning: Option<Text>,
    pub day: i32,
}

pub type Store = UseReducerHandle<State>;

pub enum Action {
    Save(Text),
    Profile(String, usize),
    Open(&'static Path, usize, bool),
    Write(Text, usize, String),
    Log(usize, String),
    ReviewAt(Vec<(&'static Path, usize)>, usize),
    Flashcard(Text, usize, usize),
    Check(&'static Path, usize, usize),
    SetPreferences(Preferences),
    Locale(String),
    Allocate(Option<[String; 6]>),
    Position(String, u8),
    Failed,
    Account,
    Sync,
    Tick,
}

fn db() -> Option<(web_sys::Storage, String)> {
    let w = window();
    // Multiple GitHub Pages projects may share an origin.
    let path = w.location().pathname().ok()?;
    let directory = path.trim_end_matches("index.html").trim_end_matches('/');
    Some((
        w.local_storage().ok()??,
        format!("adult-learning:{directory}:v1"),
    ))
}

pub fn related(event: &web_sys::StorageEvent) -> bool {
    !signed() && db().is_some_and(|(_, key)| event.key().is_none_or(|changed| changed == key))
}

pub fn today() -> i32 {
    let now = js_sys::Date::new_0();
    ((now.get_time() - now.get_timezone_offset() * 60_000.) / 86_400_000.).floor() as i32
}

pub const TEMPORARY: &str =
    "This browser couldn’t save changes. Changes will be lost when you reload or close this tab.";
const RECOVERED: &str = "We couldn’t read your previous progress. A backup was kept on this device and you can start fresh.";

impl State {
    pub fn load() -> Self {
        let mut state = Self {
            user: Learner::default(),
            warning: None,
            day: today(),
        };
        if signed() {
            match read().and_then(|raw| Learner::parse(&raw).ok()) {
                Some(user) => state.user = user,
                None => state.warning = Some(TEMPORARY),
            }
            return state;
        }
        if let Some((storage, key)) = db() {
            match storage.get_item(&key) {
                Ok(Some(raw)) => match Learner::parse(&raw) {
                    Ok(user) => state.user = user,
                    Err(_) => {
                        let backup = format!("{key}:backup:{}", js_sys::Date::now());
                        state.warning = Some(
                            if storage.set_item(&backup, &raw).is_ok() && state.persist().is_some()
                            {
                                RECOVERED
                            } else {
                                TEMPORARY
                            },
                        );
                    }
                },
                Ok(None) => (),
                Err(_) => state.warning = Some(TEMPORARY),
            }
        } else {
            state.warning = Some(TEMPORARY);
        }
        state
    }
    fn persist(&self) -> Option<()> {
        if signed() {
            return save(&serde_json::to_string(&self.user).ok()?).then_some(());
        }
        let (storage, key) = db()?;
        storage
            .set_item(&key, &serde_json::to_string(&self.user).ok()?)
            .ok()
    }
}

impl Reducible for State {
    type Action = Action;
    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let day = today();
        if matches!(action, Action::Account) {
            return Rc::new(Self::load());
        }
        if matches!(action, Action::Sync) {
            if self.warning == Some(TEMPORARY) {
                return self;
            }
            return Rc::new(Self::load());
        }
        if matches!(action, Action::Tick) && self.day == day {
            return self;
        }
        let mut next = Self {
            user: self.user.clone(),
            day,
            warning: self.warning,
        };
        let user = &mut next.user;
        match action {
            Action::Save(id) => user.toggle(id),
            Action::Profile(name, goal) => {
                user.name = name.trim().chars().take(32).collect();
                user.goal = goal.clamp(1, 3);
            }
            Action::Open(path, step, quiz) => user.visit(path, step, quiz),
            Action::Write(id, step, text) => {
                user.courses.entry(id.into()).or_default().notes[step] = text
            }
            Action::Log(i, text) => {
                user.courses.entry("budget".into()).or_default().expenses[i] = text
            }
            Action::ReviewAt(cards, index) => user.save_review(day, &cards, index),
            Action::Flashcard(slug, step, index) => {
                user.flashcard = Some((slug.into(), step, index))
            }
            Action::Check(path, step, index) => {
                user.answer(path, step, index, day);
            }
            Action::SetPreferences(p) => user.prefs = p,
            Action::Locale(lang) => user.language = lang,
            Action::Allocate(data) => user.allocations = data,
            Action::Position(key, time) => {
                user.positions.insert(key, time);
            }
            Action::Failed => next.warning = Some(TEMPORARY),
            Action::Account | Action::Sync | Action::Tick => (),
        }
        if next.user != self.user && next.warning != Some(TEMPORARY) && next.persist().is_none() {
            next.warning = Some(TEMPORARY);
        }
        Rc::new(next)
    }
}

#[hook]
pub fn use_store() -> Store {
    use_context::<Store>().expect("State is provided by App")
}
