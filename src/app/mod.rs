use crate::{catalog::*, learner::Learner};
use gloo_events::EventListener;
use gloo_timers::callback::Interval;
use web_sys::{
    HtmlDialogElement, HtmlElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement,
};
use yew::prelude::*;

mod store;
use store::*;
mod browse;
mod library;
mod study;
use browse::{Bookmark, Card, Continue, Explore, Filters};
use library::{Library, Progress};
use study::{LessonPage, Review};

fn window() -> web_sys::Window {
    web_sys::window().expect("Browser window")
}
fn document() -> web_sys::Document {
    window().document().expect("Browser document")
}
fn icon(id: Text) -> Html {
    html! {<svg class={classes!("icon", id)} width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><use href={format!("images/ui.svg#{id}")}/></svg>}
}
fn plural(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}
fn page() -> String {
    window().location().hash().unwrap_or_default()
}
fn route(raw: &str) -> Vec<&str> {
    raw.trim_start_matches('#')
        .trim_start_matches('/')
        .trim_end_matches('/')
        .split('/')
        .collect()
}
fn heading(raw: &str) -> Text {
    match route(raw).as_slice() {
        ["learning", ..] => "My learning",
        ["progress"] => "Progress",
        ["review"] => "Quick review",
        ["lesson", id, step, ..] => find(id)
            .and_then(|p| p.lessons.get(step.parse::<usize>().ok()?.checked_sub(1)?))
            .map_or("Lesson", |l| l.title),
        _ => "Explore",
    }
}

#[component]
pub fn App() -> Html {
    let state = use_reducer_eq(State::load);
    let current = use_state(page);
    let filters = use_state(Filters::default);
    let profile = use_state(|| false);
    let main = use_node_ref();
    {
        let current = current.clone();
        let store = state.clone();
        let clock = state.clone();
        let profile = profile.clone();
        use_effect_with((), move |_| {
            let hash = EventListener::new(&window(), "hashchange", move |_| {
                profile.set(false);
                current.set(page());
            });
            let sync = EventListener::new(&window(), "storage", move |e| {
                use wasm_bindgen::JsCast;
                if let Some(event) = e.dyn_ref::<web_sys::StorageEvent>()
                    && store::related(event)
                {
                    store.dispatch(Action::Sync);
                }
            });
            let tick = Interval::new(60_000, move || clock.dispatch(Action::Tick));
            move || drop((hash, sync, tick))
        });
    }
    {
        let main = main.clone();
        let loaded = use_mut_ref(|| false);
        use_effect_with((*current).clone(), move |raw| {
            document().set_title(&format!("{} · Khan Academy for Adults", heading(raw)));
            if *loaded.borrow() {
                if let Some(node) = main.cast::<HtmlElement>() {
                    let _ = node.focus();
                }
                window().scroll_to_with_x_and_y(0., 0.);
            }
            *loaded.borrow_mut() = true;
        });
    }
    let show_profile = {
        let profile = profile.clone();
        Callback::from(move |_| profile.set(true))
    };
    let r = route(&current);
    let content = match r.as_slice() {
        [""] | ["explore"] => html! {<Explore filters={filters.clone()}/>},
        ["learning"] => html! {<Library tab="all"/>},
        ["learning", tab @ ("saved" | "active" | "mastered")] => {
            html! {<Library tab={tab.to_string()}/>}
        }
        ["progress"] => html! {<Progress edit={show_profile.clone()}/>},
        ["review"] => html! {<Review/>},
        ["lesson", slug, number, ..] if r.len() == 3 || (r.len() == 4 && r[3] == "practice") => {
            match (find(slug), number.parse::<usize>()) {
                (Some(path), Ok(n @ 1..=STEPS)) if n <= state.user.count(path) + 1 => html! {
                    <LessonPage key={(*current).clone()} {path} step={n-1} practice={r.len()==4}/>
                },
                (Some(path), Ok(1..=STEPS)) => html! {
                    <div class="empty wrap">{icon("lock")}<h1>{"One step at a time"}</h1>
                    <p>{"Master the previous lesson to unlock this one."}</p>
                    <a class="primary" href={state.user.resume(path)}>{"Go to next lesson"}{icon("arrow-right")}</a></div>
                },
                _ => missing(),
            }
        }
        _ => missing(),
    };
    let home = matches!(r[0], "" | "explore");
    let active = if home {
        0
    } else if r[0] == "progress" {
        2
    } else {
        1
    };
    let name = &state.user.name;
    let skip = {
        let main = main.clone();
        Callback::from(move |e: MouseEvent| {
            e.prevent_default();
            if let Some(node) = main.cast::<HtmlElement>() {
                let _ = node.focus();
                node.scroll_into_view();
            }
        })
    };
    let reset = Callback::from(move |_| {
        filters.set(Filters::default());
        window().scroll_to_with_x_and_y(0., 0.);
    });
    html! {
        <ContextProvider<Store> context={state.clone()}>
          <a class="skip" href="#content" onclick={skip}>{"Skip to content"}</a>
          <header class="top">
            <div class="wrap bar">
              <a href="#/" class="brand" aria-label="Khan Academy for Adults home" onclick={reset.clone()}>
                <img src="images/mark.svg" width="38" height="40" alt=""/>
                <span>{"Khan Academy "}<span class="adult">{"for Adults"}</span></span>
              </a>
              <nav aria-label="Main">
                {for [("Explore","#/","compass"),("My learning","#/learning","book-open"),("Progress","#/progress","chart-no-axes-column-increasing")].into_iter().enumerate().map(|(i,(label,href,symbol))|html!{
                    <a {href} onclick={(i==0).then(||reset.clone())} aria-current={(i==active).then_some("page")}>{icon(symbol)}{label}</a>
                })}
              </nav>
              <div class="account">
                <a class="streak" href="#/progress" aria-label={format!("{}-day streak, view progress",state.user.streak(state.day))} title="View streak and daily goal">
                  <svg viewBox="0 0 24 26" width="23" height="25" aria-hidden="true"><path fill="#fa742b" d="M12 1C14 7 7 9 7 14C5 13 4 11 4 9C-3 19 5 25 12 25C23 25 26 10 12 1Z"/><path fill="#ffcd58" d="M14 12C15 17 8 17 8 21C8 26 17 26 17 20Q18 16 14 12"/></svg>
                  <span>{state.user.streak(state.day)}<span class="streak-label">{"-day streak"}</span></span>
                </a>
                <button class="profile" aria-label="Profile and daily goal" aria-haspopup="dialog" onclick={show_profile}>
                  if name.is_empty() {<img width="40" height="40" src="images/learner.svg" alt=""/>}
                  else {<span class="initial">{name.chars().next().unwrap_or('L').to_uppercase().to_string()}</span>}
                  {icon("chevron-down")}
                </button>
              </div>
            </div>
          </header>
          <main id="content" tabindex="-1" ref={main}>
            if let Some(msg)=state.warning {<div role="status" class="warning">{icon("circle-alert")}{msg}</div>}
            {content}
          </main>
          <footer class="wrap"><span>{"Khan Academy for Adults"}</span><span>{"Independent learning project · Free to use"}</span></footer>
          if *profile {
            <Profile close={Callback::from(move |_|profile.set(false))}/>
          }
        </ContextProvider<Store>>
    }
}

fn missing() -> Html {
    html! {<div class="empty wrap">{icon("compass")}<h1>{"Page not found"}</h1><a class="primary" href="#/">{"Explore lessons"}{icon("arrow-right")}</a></div>}
}

#[derive(PartialEq, Properties)]
struct ProfileProps {
    close: Callback<()>,
}

#[component]
fn Profile(props: &ProfileProps) -> Html {
    let state = use_store();
    let goal = use_state(|| state.user.goal);
    let name = use_state(|| state.user.name.clone());
    let change = {
        let name = name.clone();
        Callback::from(move |e: InputEvent| {
            name.set(e.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let dialog = use_node_ref();
    // Keep the element mounted until the browser has closed the modal and
    // returned focus, including when Escape is handled by the browser.
    {
        let dialog = dialog.clone();
        let dismiss = props.close.clone();
        use_effect_with((), move |_| {
            let modal = dialog
                .cast::<HtmlDialogElement>()
                .expect("Mounted profile dialog");
            let closed = EventListener::new(&modal, "close", move |_| dismiss.emit(()));
            let _ = modal.show_modal();
            move || drop(closed)
        });
    }
    let close = {
        let dialog = dialog.clone();
        Callback::from(move |()| {
            if let Some(el) = dialog.cast::<HtmlDialogElement>() {
                el.close();
            }
        })
    };
    let cancel = close.reform(|_: MouseEvent| ());
    let onsubmit = {
        let name = name.clone();
        let state = state.clone();
        let goal = goal.clone();
        let close = close.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            state.dispatch(Action::Profile((*name).clone(), *goal));
            close.emit(());
        })
    };
    html! {<dialog ref={dialog} aria-labelledby="profile-heading"
        onclick={Callback::from(move |e:MouseEvent|if e.target_dyn_into::<HtmlDialogElement>().is_some(){close.emit(())})}>
        <form {onsubmit}>
            <div class="row"><h2 id="profile-heading">{"Your profile"}</h2><button type="button" class="circle" onclick={cancel} aria-label="Close">{icon("x")}</button></div>
            <label for="learner">{"First name "} <span class="muted">{"(optional)"}</span></label>
            <input id="learner" type="text" maxlength="32" placeholder="Your name" oninput={change} value={(*name).clone()}/>
            <fieldset><legend>{"Daily goal"}</legend>
                <p class="muted">{"Count each lesson or review once a day."}</p>
                <div class="goals">
                {for (1..=3).map(|n|{
                    let goal=goal.clone();
                    html!{<button type="button" aria-pressed={(*goal==n).to_string()} onclick={Callback::from(move |_|goal.set(n))}>{plural(n,"skill")}</button>}
                })}
                </div>
            </fieldset>
            <p class="privacy">{icon("lock")}{"This browser stores your profile, notes and progress on this device."}</p>
            <button class="primary wide" type="submit">{"Save changes"}</button>
        </form>
    </dialog>}
}
