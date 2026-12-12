use super::*;

#[derive(Properties, PartialEq)]
pub struct LibraryProps {
    pub tab: AttrValue,
}

#[component]
pub fn Library(props: &LibraryProps) -> Html {
    let state = use_store();
    let user = &state.user;
    let tab = props.tab.as_str();
    let mut paths: Vec<_> = user
        .recent
        .iter()
        .filter_map(|id| find(id))
        .filter(|p| match tab {
            "active" => user.count(p) < STEPS,
            "mastered" => user.count(p) == STEPS,
            "saved" => user.saved.contains(p.slug),
            _ => true,
        })
        .collect();
    if matches!(tab, "saved" | "all") {
        paths.extend(
            PATHS
                .iter()
                .filter(|p| user.saved.contains(p.slug) && !user.courses.contains_key(p.slug)),
        );
    }
    let empty = match tab {
        "saved" => (
            "bookmark",
            "Save something for later",
            "Use the bookmark on a lesson to keep its path here.",
        ),
        "mastered" => (
            "trophy",
            "Your first path awaits",
            "Pass the practice check in each of the three lessons to master a path.",
        ),
        "active" => (
            "book-open",
            "No paths in progress",
            "Start a lesson and you’ll be able to pick it up here.",
        ),
        _ => (
            "sprout",
            "What are you curious about?",
            "Start a lesson or save one to build your personal library.",
        ),
    };
    html! {
        <div class="wrap space">
            <div class="row page-head"><h1>{t("My learning")}</h1>
                if !user.review().is_empty(){ <a class="secondary" href="#/review">{icon("rotate-ccw")}{t("Quick review")}</a> }
            </div>
            if tab=="all" {<Continue/>}
            <nav class="tabs" aria-label={t("Learning paths")}>
                {for [("all","All paths","#/learning"),("active","In progress","#/learning/active"),("saved","Saved","#/learning/saved"),("mastered","Mastered","#/learning/mastered")].into_iter().map(|(key,label,href)|html!{
                    <a {href} aria-current={(key==tab).then_some("page")}>{t(label)}</a>
                })}
            </nav>
            if paths.is_empty() {
              <div class="empty panel">
                {icon(empty.0)}<h2>{t(empty.1)}</h2><p>{t(empty.2)}</p>
                <a href="#/" class="primary">{t("Explore lessons")}{icon("arrow-right")}</a>
              </div>
            } else {
              <div class="cards">{for paths.into_iter().map(|path|html!{<Card key={path.slug} {path}/>})}</div>
            }
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct ProgressProps {
    pub edit: Callback<MouseEvent>,
}

#[component]
pub fn Progress(props: &ProgressProps) -> Html {
    let state = use_store();
    let user = &state.user;
    let day = state.day;
    let active = user.activity(day);
    let count = user.courses.values().map(|c| c.mastered).sum::<usize>();
    let complete = user
        .courses
        .values()
        .filter(|c| c.mastered == STEPS)
        .count();
    let n = user.review().len();
    let title = if user.name.is_empty() {
        t("Your progress")
    } else {
        if locale() == "en" {
            format!("{}’s progress", user.name)
        } else {
            format!("{} · {}", user.name, t("Progress"))
        }
    };
    html! {
        <div class="wrap space track">
            <div class="page-head row"><h1>{title}</h1><button onclick={props.edit.clone()} class="secondary">{icon("pencil")}{t("Edit goal")}</button></div>
            <div class="stats">
                <section class="panel goal">
                    <h2>{icon("target")}{t("Daily goal")}</h2>
                    <strong>{format!("{active} / {}",user.goal)}<small>{" "}{t(if user.goal==1{"skill"}else{"skills"})}</small></strong>
                    <progress value={active.min(user.goal).to_string()} max={user.goal.to_string()} aria-label={t("Daily goal")}/>
                    <p>{if active>=user.goal {t("Goal reached. Nicely done!")} else {t("Practice a new skill or review one.")}}</p>
                </section>
                <section class="panel">
                    <h2>{icon("flame")}{t("Learning streak")}</h2>
                    <strong>{plural(user.streak(day),"day")}</strong>
                    <div class="week" aria-label={t("Last seven days")}>
                      {for (0..7).rev().map(|i| {
                        let date=day-i;
                        let label=["Thu","Fri","Sat","Sun","Mon","Tue","Wed"][date.rem_euclid(7) as usize];
                        let activity=user.activity(date);
                        let title=format!("{} · {}", if i==0{t("Today")} else {t(label)},plural(activity,"skill"));
                        html!{<span title={title.clone()} class={classes!((i==0).then_some("today"))}>
                            <span class={classes!("day",(activity>0).then_some("done"))}>{if activity>0{icon("check")}else{Html::default()}}</span>
                            <span aria-hidden="true">{t(label)}</span><span class="sr">{title}</span>
                        </span>}
                      })}
                    </div>
                </section>
                <section class="panel total">
                    <h2>{icon("trophy")}{t("Mastery")}</h2>
                    <strong>{plural(count,"lesson")}</strong>
                    <p>{format!("{} {}",plural(complete,"path"),t("mastered"))}</p>
                </section>
            </div>
            <Continue/>
            if n>0 {
              <section class="panel recall">
                <div><h2>{t("Quick review")}</h2><p>{format!("{} · {}",t("Practice"),plural(n,"question"))}</p></div>
                <a class="primary" href="#/review">{t("Start review")}{icon("arrow-right")}</a>
              </section>
            }
            <h2 class="section-title">{t("Learning paths")}</h2>
            if user.recent.is_empty(){
                <div class="panel empty">{icon("sprout")}<h3>{t("Start with one small skill")}</h3><p>{t("Every correct practice answer brings you one lesson closer to mastery.")}</p>
                  <a class="primary" href="#/">{t("Find a lesson")}{icon("arrow-right")}</a>
                </div>
            } else {
                <div class="panel path-list">
                {for user.recent.iter().filter_map(|slug|find(slug)).map(|p|{
                    let done=user.count(p);
                    html!{<a href={user.resume(p)} class="path-line">
                      <img alt="" src={p.image()}/>
                      <div><h3>{t(p.name)}</h3><span>{mastered(done)}</span></div>
                      <progress value={done.to_string()} max={STEPS.to_string()} aria-label={t(p.name)}/>
                      {icon(if done==STEPS{"circle-check"}else{"chevron-right"})}
                    </a>}
                })}
                </div>
            }
        </div>
    }
}
