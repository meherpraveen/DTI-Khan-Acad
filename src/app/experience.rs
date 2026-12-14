use super::*;

#[derive(PartialEq, Properties)]
pub struct TodayProps {
    #[prop_or_default]
    pub compact: bool,
}
#[component]
pub fn Today(props: &TodayProps) -> Html {
    let state = use_store();
    let panels = use_panels();
    let user = &state.user;
    let minutes_now = user.prefs.minutes;
    let pending = user.next().is_some() || user.flashcard.is_some();
    let pick = user.pick();
    let lesson = &pick.lessons[user.count(pick) % STEPS];
    let update = {
        let state = state.clone();
        Callback::from(move |minutes| {
            state.dispatch(Action::SetPreferences(Preferences {
                minutes,
                configured: true,
                ..state.user.prefs.clone()
            }))
        })
    };
    let due = minutes_now == 2 && user.revision_due(state.day);
    let name = &user.name;
    let label = match minutes_now {
        _ if due => "Quick review",
        2 => "Flashcards",
        10 => "Lesson and practice",
        20 => "Deep Dive",
        _ if user.prefs.level == 2 => "Quick Learn",
        _ => MODES[user.prefs.mode],
    };
    html! {<>
        if !props.compact {<div class="time-picker">
            <div><b>{icon("clock")}{t("I have")}</b>{account::time_choices(minutes_now,update)}</div>
            <button class="text-link" onclick={Callback::from(move |_|panels.set(Panel::Preferences))}>{icon("sliders-horizontal")}{t(if user.prefs.configured{"Learning preferences"}else{"Personalise"})}</button>
        </div>}
        if user.prefs.configured && !pending {
            <section class="recommend panel">
                <img src={pick.image()} alt=""/>
                <div><span class="eyebrow">{icon("sparkles")}if !name.is_empty() {{format!("{name} · ")}}{t(if due{"Ready for recall"}else{reason(user,pick)})}</span>
                    <h3>{t(if due{"Revisit your mastered skills"}else{lesson.title})}</h3>
                    if !due {<p>{t(lesson.outcome)}</p>}
                </div>
                <a class="primary" href={user.suggested_link(pick,state.day)}>{t(label)}{icon("arrow-right")}</a>
            </section>
        }
        if !props.compact {<Continue/>}
    </>}
}

#[derive(Properties, PartialEq)]
pub struct OverviewProps {
    pub path: &'static Path,
}

#[component]
pub fn Overview(props: &OverviewProps) -> Html {
    let state = use_store();
    let path = props.path;
    let done = state.user.count(path);
    let step = done % STEPS;
    let complete = done == STEPS;
    let started = state.user.courses.contains_key(path.slug);
    let primary = if complete {
        "View learning record"
    } else if state.user.practicing(path) {
        "Resume practice"
    } else if started {
        "Continue"
    } else {
        "Start course"
    };
    let finance = path.slug == "budget";
    html! {<div class="wrap space path-overview">
        <div class="row"><a class="back" href="#/">{icon("arrow-left")}{t("Explore courses")}</a><Bookmark {path}/></div>
        <div class="overview-head panel">
            <div>
                <span class="eyebrow">{icon(TOPICS[path.topic].1)}{t(TOPICS[path.topic].0)}{" · "}{t("Free course")}</span>
                <h1>{t(path.name)}</h1>
                <p>{courses::summary(path)}</p>
                <div class="meta"><span>{icon("book-open")}{plural(STEPS,"lesson")}</span><i/><span>{icon("clock")}{courses::duration(path)}</span></div>
                <div class="actions">
                    <a class="primary" href={state.user.resume(path)}>{t(primary)}{icon(if complete{"award"}else{"arrow-right"})}</a>
                    <a class="text-link" href={format!("#/quick/{}/{}",path.slug,step+1)}>{icon("layers")}{t("Quick Learn")}</a>
                </div>
            </div>
            <img src={path.image()} alt=""/>
        </div>
        <div class="row syllabus"><h2>{t("Course content")}</h2><span>{mastered(done)}</span></div>
        <progress max={STEPS.to_string()} value={done.to_string()} aria-label={t("Course progress")}/>
        <div class="panel path-list">
        {for path.lessons.iter().enumerate().map(|(i,lesson)|{
            let inner=html!{<>
                <span class={classes!("number",(i<done).then_some("passed"))}>{if i<done{icon("check")}else if i>done{icon("lock")}else{html!{i+1}}}</span>
                <div><h3>{t(lesson.title)}</h3><span>{t(lesson.outcome)}</span>if i>done {<small>{icon("lock")}{t("Locked")}</small>}else if i<done {<small>{t("Mastered")}</small>}</div>
                <b>{minutes(lesson.minutes)}</b>
            </>};
            if i<=done{html!{<a class="path-line" href={if i==done{state.user.resume(path)}else{path.link(i,false)}}>{inner}{icon("chevron-right")}</a>}}
            else{html!{<div class="path-line disabled">{inner}</div>}}
        })}
        </div>
        {courses::exercise(path)}
        if finance {<LabLink/><a class="text-link" href="#/path/investing">{t("Saving, debt and investing")}{icon("arrow-right")}</a>}
        <assistant::Videos {path} first={step}/>
    </div>}
}

#[derive(Properties, PartialEq)]
pub struct QuickProps {
    pub path: &'static Path,
    pub step: usize,
}

#[component]
pub fn Quick(props: &QuickProps) -> Html {
    let state = use_store();
    let (path, step) = (props.path, props.step);
    let l = &path.lessons[step];
    let stage = use_state(|| {
        state
            .user
            .flashcard
            .as_ref()
            .filter(|(slug, n, _)| slug == path.slug && *n == step)
            .map_or(0, |(_, _, stage)| *stage)
    });
    let locked = step > state.user.count(path);
    let card = use_node_ref();
    let change = |n: usize| {
        let stage = stage.clone();
        let state = state.clone();
        Callback::from(move |_| {
            state.dispatch(Action::Flashcard(path.slug, step, n));
            stage.set(n);
        })
    };
    let back = change(stage.saturating_sub(1));
    let next = change((*stage + 1) % 3);
    {
        let card = card.clone();
        let ready = use_mut_ref(|| false);
        use_effect_with(*stage, move |_| {
            if *ready.borrow()
                && let Some(el) = card.cast::<HtmlElement>()
            {
                let _ = el.focus();
                el.scroll_into_view_with_bool(true);
            }
            *ready.borrow_mut() = true;
        });
    }
    html! {<div class="review space quick">
        <a class="back" href={format!("#/path/{}",path.slug)}>{icon("arrow-left")}{t(path.name)}</a>
        <div class="panel reader">
            <div class="kicker"><span class="eyebrow">{icon("layers")}{t("Quick Learn")}</span><i/>{minutes(2)}</div>
            <h1>{t(l.title)}</h1>
            <div class="quick-card" aria-live="polite" ref={card} tabindex="-1">
                <span class="eyebrow">{format!("{} / 3",*stage+1)}{" · "}{t(["Key idea","Worked example",if locked{"Try it yourself"}else{"Quick recall"}][*stage])}</span>
                <p>{t([l.explanation,l.example,if locked{l.task}else{l.question}][*stage])}</p>
            </div>
            <div class="reader-end">
                if *stage>0 {<button class="back" onclick={back}>{icon("arrow-left")}{t("Back")}</button>}
                if *stage<2 {<button class="primary" onclick={next}>{t("Next card")}{icon("arrow-right")}</button>}
                else if locked {<a class="primary" href={state.user.resume(path)}>{t(if state.user.count(path)==0{"Start course"}else{"Go to next lesson"})}{icon("arrow-right")}</a>}
                else {<a class="primary" href={path.link(step,true)}>{t("Check your answer")}{icon("arrow-right")}</a>}
            </div>
            <a class="text-link" href={if locked{format!("#/path/{}",path.slug)}else{path.link(step,false)}}>{icon("book-open")}{t("Deep Dive")}</a>
            if path.slug=="budget" {<LabLink/>}
        </div>
    </div>}
}

#[component]
pub fn LabLink() -> Html {
    html! {<a class="lab-link" href="#/lab">
        <span class="number">{icon("calculator")}</span>
        <div><b>{t("Practice Lab")}</b><p>{t("Plan a month on ₹50,000")}</p></div>
        {icon("arrow-right")}
    </a>}
}

use crate::payday::rupees;

#[component]
pub fn Lab() -> Html {
    let state = use_store();
    let categories = [
        "Housing and utilities",
        "Food and groceries",
        "Transport",
        "Personal expenses",
        "Savings",
        "Emergency fund",
    ];
    let values = state
        .user
        .allocations
        .clone()
        .unwrap_or_else(|| [15000, 8000, 4000, 6000, 10000, 3000].map(|n| n.to_string()));
    let amounts = values.each_ref().map(|s| {
        if s.trim().is_empty() {
            Some(0)
        } else {
            crate::payday::amount(s).filter(|&n| n <= 9_999_999)
        }
    });
    let total: Option<i64> = amounts.into_iter().sum();
    let reset = {
        let state = state.clone();
        Callback::from(move |_| state.dispatch(Action::Allocate(None)))
    };
    let budget = find("budget").unwrap();
    let saved = state.user.resume(budget);
    let revealed = use_state(|| None::<usize>);
    html! {<div class="wrap space lab">
        <a class="back" href="#/path/budget">{icon("arrow-left")}{t(budget.name)}</a>
        <div class="lesson-layout">
            <article class="panel reader">
                <span class="eyebrow">{icon("calculator")}{t("Practice Lab")}</span>
                <h1>{t("Plan a month on ₹50,000")}</h1>
                <p class="lead">{t("Change the amounts for this fictional household. See how much is left for other priorities.")}</p>
                <div class="allocations">{for categories.into_iter().enumerate().map(|(i,c)|{
                    let state=state.clone();
                    let values=values.clone();
                    let change=values.clone();
                    let oninput=Callback::from(move |e:InputEvent|{
                        let mut next=change.clone();
                        next[i]=e.target_unchecked_into::<HtmlInputElement>().value();
                        state.dispatch(Action::Allocate(Some(next)))
                    });
                    html!{<label><span>{t(c)}</span><span class="amount">{"₹"}<input type="text" aria-label={t(c)} inputmode="numeric" maxlength="24" aria-invalid={amounts[i].is_none().to_string()} {oninput} value={values[i].clone()}/></span></label>}
                })}</div>
                <div class="balance" aria-live="polite" aria-atomic="true">
                if let Some(total)=total {
                    <div class="row"><span>{t("Allocated")}{" · "}{rupees(total)}</span>
                        <b class={classes!((total>50000).then_some("error"))}>{t(if total>50000{"Shortfall"}else{"Remaining"})}{" "}{rupees(50000-total)}</b>
                    </div>
                    <progress aria-label={t("Allocated")} value={total.min(50000).to_string()} max="50000"/>
                    <p>{t(if total>50000{"Spending exceeds income. Which flexible expense could wait? Protect essential costs first."}
                    else if total==50000{"Every rupee has a purpose. Which category could cover a surprise bill?"}
                    else if amounts[5]==Some(0){"Think about how an unexpected repair would affect this plan."}
                    else{"You have room for other priorities. Try increasing savings or keeping a buffer for a surprise."})}</p>
                }else{<span class="error">{t("Enter whole rupees, zero or more.")}</span>}
                </div>
                <div class="reader-end">
                    <button class="text-link" onclick={reset}>{icon("rotate-ccw")}{t("Reset example")}</button>
                    <a class="primary" href={saved}>{t("Continue learning")}{icon("arrow-right")}</a>
                </div>
            </article>
            <aside class="panel lab-recall">
                <img src="images/budget.webp" alt=""/>
                <div><h2>{t("Quick recall")}</h2>
                <p class="muted">{t("Think of an answer, then tap to check.")}</p>
                {for [
                    ("What makes an expense essential?","It covers a need like housing. A discretionary purchase can usually wait."),
                    ("Why keep an emergency fund?","Accessible savings can cover a surprise without borrowing."),
                    ("What if expenses exceed income?","There is a shortfall. Reduce or delay flexible costs, or find another source of money.")
                ].into_iter().enumerate().map(|(i,(q,a))|{
                    let open=*revealed==Some(i);
                    let revealed=revealed.clone();
                    html!{<div class="flip"><button aria-expanded={open.to_string()} onclick={Callback::from(move |_|revealed.set(if open{None}else{Some(i)}))}>{t(q)}{icon("chevron-down")}</button>
                        if open {<p>{t(a)}</p>}
                    </div>}
                })}
                <a class="text-link" href="#/path/investing">{t("Saving, debt and investing")}{icon("arrow-right")}</a>
                <small>{t("Educational example only. This is not personal financial advice.")}</small></div>
            </aside>
        </div>
    </div>}
}
