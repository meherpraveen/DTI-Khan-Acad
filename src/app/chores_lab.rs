use super::*;

const PEOPLE: [Text; 2] = ["Dev", "Noor"];
const CHORES: [(Text, u8); 3] = [
    ("Wash the dishes", 15),
    ("Fold the laundry", 10),
    ("Sweep the floor", 5),
];

#[component]
pub fn ChoresLab() -> Html {
    // Re-render on language changes without resetting the local plan.
    let state = use_store();
    let owners = use_state(|| [None::<usize>; CHORES.len()]);
    let changed = use_state(|| false);
    let limits = if *changed { [10, 20] } else { [15, 15] };
    let mut used = [0u8; PEOPLE.len()];
    for ((_, duration), owner) in CHORES.into_iter().zip(*owners) {
        if let Some(i) = owner {
            used[i] += duration;
        }
    }
    let over = used.iter().zip(limits).any(|(&time, limit)| time > limit);
    let (symbol, message) = if over {
        let hint = if *changed && owners[0] == Some(0) {
            "Who has time for the 15-minute job?"
        } else {
            "One person needs more time. Try moving a chore."
        };
        ("circle-alert", hint)
    } else if owners.iter().all(Option::is_some) {
        (
            "circle-check",
            "All three chores fit. Both can leave on time.",
        )
    } else if owners.iter().all(Option::is_none) {
        ("lightbulb", "Start with the longest chore.")
    } else {
        ("lightbulb", "Use the time left for the remaining chores.")
    };
    let reset = {
        let (owners, changed) = (owners.clone(), changed.clone());
        Callback::from(move |_| {
            owners.set([None; CHORES.len()]);
            changed.set(false);
        })
    };
    let toggle = {
        let changed = changed.clone();
        Callback::from(move |_| changed.set(!*changed))
    };
    // These are exact limits. The general minutes helper displays 20 as “20+”.
    let totals = |i: usize| format!("{} / {} {}", used[i], limits[i], t("min"));
    html! {
        <div class="wrap space chores-lab" lang={locale()}>
            <div class="chores-top">
                <a class="back" href="#/path/chores">{icon("arrow-left")}{t("Everyday household chores")}</a>
                <span class="eyebrow">{icon("clock")}{minutes(2)}</span>
            </div>
            <h1>{t("Split the chores")}</h1>
            <p class="chores-intro">{t("Choose who does each job so both can leave for work on time.")}</p>
            <div class="panel chores-board">
                <section class="chores-time" aria-labelledby="chores-time-heading">
                    <div class="chores-top">
                        <h2 id="chores-time-heading">{t("Time available")}</h2>
                        <button type="button" class="secondary chores-switch" aria-pressed={changed.to_string()} onclick={toggle}>
                            {icon(if *changed {"check"} else {"calendar-days"})}{t("Try a shift change")}
                        </button>
                    </div>
                    if *changed {<p>{t("Dev starts earlier and Noor starts later.")}</p>}
                    <div class="chores-meters">
                        {for PEOPLE.into_iter().enumerate().map(|(i, name)| {
                            let exceeded = used[i] > limits[i];
                            html! {
                                <div class={classes!(exceeded.then_some("chores-over"))}>
                                    <div class="chores-top">
                                        <b>{t(name)}</b>
                                        <span>{if exceeded {icon("circle-alert")} else {Html::default()}}{totals(i)}</span>
                                    </div>
                                    <progress aria-hidden="true" max={limits[i].to_string()} value={used[i].min(limits[i]).to_string()}/>
                                </div>
                            }
                        })}
                    </div>
                </section>
                {for CHORES.into_iter().enumerate().map(|(index, (task, duration))| {
                    let label = format!("chores-job-{index}");
                    html! {
                        <div class="chores-job" role="group" aria-labelledby={label.clone()}>
                            <div id={label}>
                                <b>{t(task)}</b>
                                <small>{icon("clock")}{minutes(duration)}</small>
                            </div>
                            <div class="chores-choices">
                                {for PEOPLE.into_iter().enumerate().map(|(i, name)| {
                                    let selected = owners[index] == Some(i);
                                    let owners = owners.clone();
                                    let onclick = Callback::from(move |_| {
                                        let mut next = *owners;
                                        next[index] = (!selected).then_some(i);
                                        owners.set(next);
                                    });
                                    html! {
                                        <button type="button" class="chores-choice" aria-pressed={selected.to_string()}
                                            aria-label={format!("{} · {}", t(name), t(task))} {onclick}>
                                            if selected {{icon("check")}}
                                            {t(name)}
                                        </button>
                                    }
                                })}
                            </div>
                        </div>
                    }
                })}
                <div class={classes!("chores-feedback",over.then_some("chores-over"))} role="status" aria-atomic="true">
                    <span class="sr">{for PEOPLE.into_iter().enumerate().map(|(i,name)| format!("{} {}. ", t(name), totals(i)))}</span>
                    {icon(symbol)}{t(message)}
                </div>
            </div>
            <div class="chores-top chores-actions">
                <button class="text-link" type="button" onclick={reset}>{icon("rotate-ccw")}{t("Reset example")}</button>
                <a class="primary" href={state.user.resume(find("chores").unwrap())}>{t(if state.user.courses.contains_key("chores"){"Continue learning"}else{"Start with a short lesson"})}{icon("arrow-right")}</a>
            </div>
        </div>
    }
}
