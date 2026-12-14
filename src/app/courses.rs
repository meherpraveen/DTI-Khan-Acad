//! The same four subjects drive discovery, practice and the next course.
use super::*;

struct Area {
    name: Text,
    icon: Text,
    courses: &'static [&'static str],
    outcome: Text,
    activity: Text,
    task: Text,
    href: Text,
}

const AREAS: [Area; 4] = [
    Area {
        name: "Tech awareness",
        icon: "laptop",
        courses: &["phone", "payments", "sheets", "poster", "web"],
        outcome: "Use apps, find a download and email your CV.",
        activity: "Attach a PDF to an email",
        task: "Find and check the right attachment.",
        href: "#/lab/phone",
    },
    Area {
        name: "Finance & budgeting",
        icon: "wallet",
        courses: &["budget", "investing", "shop", "discount"],
        outcome: "Plan your spending, prepare for a surprise and build savings.",
        activity: "Plan my month",
        task: "Set a daily limit and try a surprise bill.",
        href: "#/payday",
    },
    Area {
        name: "Household chores",
        icon: "house",
        courses: &["chores", "sewing", "cooking", "plants"],
        outcome: "Tidy up, sort laundry and share the work around your shifts.",
        activity: "Split the chores",
        task: "Fit three jobs around two work shifts.",
        href: "#/lab/chores",
    },
    Area {
        name: "Vehicles",
        icon: "car",
        courses: &["vehicle", "commute"],
        outcome: "Check a parked vehicle, plan service and call for help.",
        activity: "Compare weekly travel costs",
        task: "Compare a bus fare with petrol and parking.",
        href: "#/lab/commute",
    },
];

fn subject(path: &Path) -> Option<&'static Area> {
    AREAS.iter().find(|a| a.courses.contains(&path.slug))
}

pub fn summary(path: &Path) -> String {
    let description = subject(path)
        .filter(|a| a.courses[0] == path.slug)
        .map_or(path.lessons[0].outcome, |a| a.outcome);
    t(description)
}

pub fn duration(path: &Path) -> String {
    minutes(path.lessons.iter().map(|l| l.minutes).sum())
}

pub fn featured(area: Option<usize>) -> Vec<&'static Path> {
    match area {
        None => AREAS.iter().filter_map(|a| find(a.courses[0])).collect(),
        Some(i) => AREAS[i].courses.iter().filter_map(|s| find(s)).collect(),
    }
}

pub fn tabs(area: Option<usize>, select: Callback<Option<usize>>) -> Html {
    let button = |idx, symbol, name| {
        let onclick = select.reform(move |_| if area == idx { None } else { idx });
        html! {<button {onclick} aria-pressed={(idx==area).to_string()}>{icon(if idx.is_some() && area==idx{"x"}else{symbol})}{t(name)}</button>}
    };
    html! {<div class="course-filters" role="group" aria-label={t("Topics")}>
        {button(None,"sparkles","Featured")}
        {for AREAS.iter().enumerate().map(|(i,a)|button(Some(i),a.icon,a.name))}
    </div>}
}

fn activity(a: &Area) -> Html {
    html! {<a class="workshop" href={a.href}>
        <span class="workshop-icon">{icon(a.icon)}</span>
        <div><b>{t(a.activity)}</b><p>{t(a.task)}</p></div>
        {icon("arrow-right")}
    </a>}
}

pub fn workshops(area: Option<usize>, panels: Panels) -> Html {
    html! {<section class="workshops" aria-labelledby="workshops-title">
        <div class="row"><h2 id="workshops-title">{t("Learn by doing")}</h2>
            <button class="text-link" onclick={Callback::from(move |_|panels.set(Panel::Preferences))}>{icon("sliders-horizontal")}{t("Learning preferences")}</button>
        </div>
        <div class="workshop-grid">{for AREAS.iter().enumerate().filter(|(i,_)|area.is_none_or(|n|n==*i)).map(|(_,a)|activity(a))}</div>
    </section>}
}

pub fn exercise(path: &Path) -> Html {
    if let Some(a) = subject(path).filter(|a| a.courses[0] == path.slug || path.slug == "commute") {
        activity(a)
    } else {
        Html::default()
    }
}

#[derive(Properties, PartialEq)]
pub struct TileProps {
    pub path: &'static Path,
}
#[component]
pub fn Tile(props: &TileProps) -> Html {
    let state = use_store();
    let p = props.path;
    let area = subject(p).expect("Every featured course belongs to an area");
    let done = state.user.count(p);
    let started = state.user.courses.contains_key(p.slug);
    html! {<article class="card panel course-tile">
        <a class="card-link" href={format!("#/path/{}",p.slug)}>
            <div class="art"><img src={p.image()} width="664" height="440" alt=""/>
            if done==STEPS {<span class="flag">{icon("check")}{t("Mastered")}</span>}</div>
            <div class="card-body">
                <span class={classes!("course-area",format!("tone-{}",p.topic))}>{icon(area.icon)}{t(area.name)}</span>
                <h3>{t(p.name)}</h3>
                <p>{summary(p)}</p>
                <div class="meta"><span>{icon("book-open")}{plural(STEPS,"lesson")}</span><i/><span>{icon("clock")}{duration(p)}</span>{icon("arrow-right")}</div>
                if started {
                    <progress max={STEPS.to_string()} value={done.to_string()} aria-label={t("Course progress")}/>
                }
            </div>
        </a>
        <Bookmark path={p}/>
    </article>}
}

// A completed course can be revisited without restarting its first lesson.
#[component]
pub fn Record(props: &TileProps) -> Html {
    let state = use_store();
    let p = props.path;
    if state.user.count(p) != STEPS {
        return html! {<experience::Overview path={p}/>};
    }
    let related = subject(p)
        .into_iter()
        .flat_map(|a| a.courses)
        .filter_map(|s| find(s))
        .filter(|x| state.user.count(x) < STEPS)
        .collect();
    let next = state.user.ranked(related).first().copied().or_else(|| {
        let pick = state.user.pick();
        (state.user.count(pick) < STEPS).then_some(pick)
    });
    let print = Callback::from(|_| {
        let _ = window().print();
    });
    html! {<div class="wrap space learning-record">
        <a class="back" href="#/progress">{icon("arrow-left")}{t("Progress")}</a>
        <section class="panel record-paper">
            <span class="record-seal">{icon("award")}</span>
            <div class="eyebrow">{t("Personal learning record")}</div>
            <h1>{t(p.name)}</h1>
            if !state.user.name.is_empty(){<strong>{&state.user.name}</strong>}
            <p>{t("You passed all three checks.")}</p>
            <ul>{for p.lessons.iter().map(|l|html!{<li>{icon("circle-check")}{t(l.title)}</li>})}</ul>
            <small>{"Khan Academy for Adults · "}{t("Independent study record. No formal credit.")}</small>
        </section>
        <div class="actions">
          <button class="secondary" onclick={print}>{icon("printer")}{t("Print or save PDF")}</button>
          <a class="text-link" href={format!("#/path/{}",p.slug)}>{t("Course overview")}{icon("arrow-right")}</a>
        </div>
        {exercise(p)}
        if let Some(course)=next {
            <a class="resume" href={format!("#/path/{}",course.slug)}>
                <img src={course.image()} alt=""/><div><span class="eyebrow">{t("Next course")}</span>
                <h2>{t(course.name)}</h2></div><span class="primary">{icon("arrow-right")}</span>
            </a>
        } else {<a class="primary" href="#/review">{t("Quick review")}{icon("arrow-right")}</a>}
    </div>}
}
