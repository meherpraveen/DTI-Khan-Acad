use super::*;

#[derive(Clone, PartialEq, Default)]
pub struct Filters {
    query: String,
    topic: usize,
    asked: bool,
    minutes: u8,
}

#[derive(Properties, PartialEq)]
pub struct ExploreProps {
    pub filters: UseStateHandle<Filters>,
}

fn focus_results() {
    if let Some(results) = document().get_element_by_id("results")
        && let Ok(el) = wasm_bindgen::JsCast::dyn_into::<HtmlElement>(results)
    {
        let _ = el.focus();
        el.scroll_into_view();
    }
}

#[component]
pub fn Explore(props: &ExploreProps) -> Html {
    let state = use_store();
    let f = &props.filters;
    let input = use_node_ref();
    let change = {
        let f = f.clone();
        Callback::from(move |e: InputEvent| {
            let query = e.target_unchecked_into::<HtmlInputElement>().value();
            f.set(Filters {
                query,
                ..Default::default()
            })
        })
    };
    let clear = {
        let f = f.clone();
        let input = input.clone();
        Callback::from(move |_| {
            f.set(Filters::default());
            if let Some(el) = input.cast::<HtmlInputElement>() {
                let _ = el.focus();
            }
        })
    };
    let onsubmit = {
        let f = f.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            f.set(Filters {
                asked: true,
                query: f.query.clone(),
                ..Default::default()
            });
            focus_results();
        })
    };
    let duration = {
        let f = f.clone();
        Callback::from(move |e: Event| {
            let minutes = e
                .target_unchecked_into::<HtmlSelectElement>()
                .value()
                .parse()
                .unwrap_or_default();
            f.set(Filters {
                minutes,
                ..(*f).clone()
            });
        })
    };
    let query = f.query.trim();
    let exploring = query.is_empty();
    let paths = if exploring && state.user.prefs.configured {
        state.user.ranked(PATHS.iter().collect())
    } else {
        assistant::matches(query)
    };
    let results: Vec<_> = paths
        .into_iter()
        .filter(|p| {
            let time = p.lessons[state.user.count(p) % STEPS].minutes;
            (f.topic == 0 || f.topic == p.topic)
                && match f.minutes {
                    2 => time <= 2,
                    3 => time == 3,
                    5 => time >= 4,
                    _ => true,
                }
        })
        .collect();
    let total = results.len();
    let unfiltered = exploring && f.topic == 0 && f.minutes == 0;
    html! {
        <>
          <section class="hero" aria-label={t("Find a lesson")}>
            <div class="hero-body">
              <h1>if locale()=="en" {{"What do you want to "}<span>{"learn?"}
                <svg viewBox="0 0 164 14" preserveAspectRatio="none" aria-hidden="true"><path d="M3 10 Q66 -3 157 6 Q165 8 157 9 Q79 5 6 14 Q-1 14 3 10" fill="currentColor"/></svg>
              </span>}else{{t("What do you want to learn?")}}</h1>
              <p>{t("Free, bite-sized lessons for everyday life.")}</p>
              <form role="search" class="searchbox" {onsubmit}>
                {icon("search")}
                <input aria-label={t("Search lessons")} ref={input} type="search" maxlength="140" placeholder={t("Ask a question or find a lesson…")} autocomplete="off" value={f.query.clone()} oninput={change}/>
                if !f.query.is_empty() {
                  <button type="button" class="circle" aria-label={t("Clear search")} onclick={clear.clone()}>{icon("x")}</button>
                }
                <button type="submit" class="submit" aria-label={t("Search")}>{icon("arrow-right")}</button>
              </form>
              if !exploring {
                <small class="search-privacy">{t(if connected(){"Questions go to the AI service. Check important facts and leave out personal details."}else{"Uses lessons and Wikipedia. Keep personal details out of web searches."})}</small>
              }else{
              <div class="popular"><span>{t("Popular")}</span>
                {for ["Journaling","Excel","Sewing","Stock market"].into_iter().map(|tag|{
                    let f=f.clone();
                    let click=Callback::from(move |_|{
                        f.set(Filters{query:t(tag),asked:true,..Default::default()});
                        focus_results();
                    });
                    html!{<button onclick={click}>{t(tag)}</button>}
                })}
              </div>}
            </div>
          </section>
          <section class="wrap browse" aria-labelledby="results">
            if unfiltered { <experience::Today/> }
            <div class={classes!("row","results-head",(f.asked && !exploring).then_some("answer-head"))}>
              <h2 id="results" tabindex="-1">{if exploring {t("Explore lessons")} else {t("Search results")}}</h2>
              if f.asked && !exploring {
                  <button class="text-link" onclick={clear.clone()}>{t("Clear search")}</button>
              }else{
              <label class="duration">
                {icon("clock")}
                <span>{t(match f.minutes {2=>"2 min",3=>"3 min",5=>"4–5 min",_=>"Any duration"})}</span>
                {icon("chevron-down")}
                <select aria-label={t("Lesson duration")} onchange={duration} value={f.minutes.to_string()}>
                    <option value="0">{t("Any duration")}</option>
                    <option value="2">{t("2 min")}</option>
                    <option value="3">{t("3 min")}</option>
                    <option value="5">{t("4–5 min")}</option>
                </select>
              </label>}
            </div>
            if f.asked && !exploring {
                <p class="submitted">{format!("“{query}”")}</p>
                <assistant::Answer key={query.to_string()} query={query.to_string()}/>
                if total>0 {<h2 class="related">{t("Related lessons")}</h2>}
            }else{
            <div class="topics" role="group" aria-label={t("Topics")}>
            {for TOPICS.into_iter().enumerate().map(|(i,(name,symbol))|{
                let f=f.clone();
                html!{<button aria-pressed={(i==f.topic).to_string()} onclick={Callback::from(move |_|f.set(Filters{topic:i,..(*f).clone()}))}>{icon(symbol)}{t(name)}</button>}
            })}
            </div>
            <div role="status" class={if exploring {"sr"}else{"query-row"}}>
                if !exploring {<span>{format!("{} · “{query}”",plural(total,"path"))}</span>}
                else {{plural(total,"lesson")}}
                if !exploring {<button class="text-link" onclick={clear.clone()}>{t("Clear search")}</button>}
            </div>
            }
            if total==0 && (!f.asked || exploring) {
                <div class="empty panel">{icon("search")}
                 <h3>{t("No lessons found")}</h3><p>{t("Try a shorter phrase like “money” or clear your filters.")}</p>
                 if !exploring {<button class="primary" onclick={let f=f.clone();Callback::from(move |_|{f.set(Filters{query:f.query.clone(),asked:true,..Default::default()});focus_results()})}>{icon("sparkles")}{t("Ask the assistant")}</button>}
                 <button class={if exploring{"primary"}else{"text-link wide"}} onclick={clear}>{t("Show all lessons")}</button>
                </div>
            } else {
              <div class="cards">
                {for results.into_iter().enumerate().map(|(i,path)|html!{
                    <Card key={path.slug} {path} detailed={!exploring} eager={i<4} best={!exploring && i==0 && total>1}/>
                })}
              </div>
            }
          </section>
        </>
    }
}

#[derive(Properties, PartialEq)]
pub struct BookmarkProps {
    pub path: &'static Path,
}

#[component]
pub fn Bookmark(props: &BookmarkProps) -> Html {
    let state = use_store();
    let path = props.path;
    let saved = state.user.saved.contains(path.slug);
    let title = if saved {
        "Remove from saved"
    } else {
        "Save to My learning"
    };
    let onclick = Callback::from(move |e: MouseEvent| {
        e.stop_propagation();
        state.dispatch(Action::Save(path.slug));
    });
    html! {<button class={classes!("save",saved.then_some("selected"))} title={t(title)} aria-label={format!("{} {}",t("Save"),t(path.lessons[0].title))} aria-pressed={saved.to_string()} {onclick}>
    {icon("bookmark")}</button>}
}

#[derive(Properties, PartialEq)]
pub struct CardProps {
    pub path: &'static Path,
    #[prop_or_default]
    pub detailed: bool,
    #[prop_or_default]
    pub best: bool,
    #[prop_or_default]
    pub eager: bool,
}

#[component]
pub fn Card(props: &CardProps) -> Html {
    let state = use_store();
    let p = props.path;
    let count = state.user.count(p);
    let lesson = &p.lessons[count % STEPS];
    let started = state.user.courses.contains_key(p.slug);
    html! {
        <article class="card panel">
            <a class="card-link" href={state.user.resume(p)}>
              <div class="art">
                <img alt="" loading={if props.eager {"eager"} else {"lazy"}} src={p.image()} width="664" height="413"/>
                if props.best {<span class="flag">{t("Best match")}</span>}
                else if count==STEPS {<span class="flag">{icon("check")}{t("Mastered")}</span>}
              </div>
              <div class="card-body">
                <span class={classes!("topic-label",format!("tone-{}",p.topic))}>{t(TOPICS[p.topic].0)}</span>
                <h3>{t(lesson.title)}</h3>
                if props.detailed {<p>{t(lesson.outcome)}</p>}
                <div class="meta">
                  <span>{icon("clock")}{minutes(lesson.minutes)}</span><i/>
                  <span>{icon("book-open")}{t("Lesson")}</span><i/><span>{t("Free")}</span>
                </div>
                if started {
                  <div class="course-caption">{format!("{} · {count}/{STEPS}",t(p.name))}</div>
                  <progress max={STEPS.to_string()} value={count.to_string()} aria-label={t("Lessons mastered")}/>
                }
              </div>
            </a>
            <Bookmark path={p}/>
            if props.detailed {<a class="text-link details-link" href={format!("#/path/{}",p.slug)}>{t("Learning path")}{icon("arrow-right")}</a>}
        </article>
    }
}

#[component]
pub fn Continue() -> Html {
    let state = use_store();
    let Some(path) = state.user.next() else {
        return Html::default();
    };
    let index = state.user.count(path);
    let lesson = &path.lessons[index];
    html! {
        <a class="resume" href={state.user.resume(path)}>
            <img src={path.image()} alt=""/>
            <div><span class="eyebrow">{t("Continue learning")}</span><h3>{t(lesson.title)}</h3>
            <span class="muted">{format!("{} {} / {STEPS} · {}",t("Lesson"),index+1,minutes(lesson.minutes))}</span></div>
            <span class="primary"><span>{t("Continue")}</span>{icon("arrow-right")}</span>
        </a>
    }
}
