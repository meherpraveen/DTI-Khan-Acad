use super::*;

#[derive(Clone, PartialEq, Default)]
pub struct Filters {
    query: String,
    topic: usize,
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
    let onsubmit = Callback::from(move |e: SubmitEvent| {
        e.prevent_default();
        focus_results();
    });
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
    let results: Vec<_> = search(query)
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
          <section class="hero" aria-label="Find a lesson">
            <div class="hero-body">
              <h1>{"What do you want to "}<span>{"learn?"}
                <svg viewBox="0 0 164 14" preserveAspectRatio="none" aria-hidden="true"><path d="M3 10 Q66 -3 157 6 Q165 8 157 9 Q79 5 6 14 Q-1 14 3 10" fill="currentColor"/></svg>
              </span></h1>
              <p>{"Free, bite-sized lessons for everyday life."}</p>
              <form role="search" class="searchbox" {onsubmit}>
                {icon("search")}
                <input aria-label="Search lessons" ref={input} type="search" maxlength="140" placeholder="Try “How do I start budgeting?”" autocomplete="off" value={f.query.clone()} oninput={change}/>
                if !f.query.is_empty() {
                  <button type="button" class="circle" aria-label="Clear search" onclick={clear.clone()}>{icon("x")}</button>
                }
                <button type="submit" class="submit" aria-label="Search">{icon("arrow-right")}</button>
              </form>
              <div class="popular"><span>{"Popular"}</span>
                {for ["Journaling","Excel","Sewing","Mindfulness"].into_iter().map(|tag|{
                    let f=f.clone();
                    let click=Callback::from(move |_|{
                        f.set(Filters{query:tag.into(),..Default::default()});
                        focus_results();
                    });
                    html!{<button onclick={click}>{tag}</button>}
                })}
              </div>
            </div>
          </section>
          <section class="wrap browse" aria-labelledby="results">
            if unfiltered { <Continue/> }
            <div class="row results-head">
              <h2 id="results" tabindex="-1">{if exploring {"Explore lessons"} else {"Search results"}}</h2>
              <label class="duration">
                {icon("clock")}
                <span>{match f.minutes {2=>"2 min",3=>"3 min",5=>"4–5 min",_=>"Any duration"}}</span>
                {icon("chevron-down")}
                <select aria-label="Lesson duration" onchange={duration} value={f.minutes.to_string()}>
                    <option value="0">{"Any duration"}</option>
                    <option value="2">{"2 min"}</option>
                    <option value="3">{"3 min"}</option>
                    <option value="5">{"4–5 min"}</option>
                </select>
              </label>
            </div>
            <div class="topics" role="group" aria-label="Topics">
            {for TOPICS.into_iter().enumerate().map(|(i,(name,symbol))|{
                let f=f.clone();
                html!{<button aria-pressed={(i==f.topic).to_string()} onclick={Callback::from(move |_|f.set(Filters{topic:i,..(*f).clone()}))}>{icon(symbol)}{name}</button>}
            })}
            </div>
            <div role="status" class={if exploring {"sr"}else{"query-row"}}>
                if !exploring {<span>{format!("{} for “{query}”",plural(total,"result"))}</span>}
                else {{plural(total,"lesson")}}
                if !exploring {<button class="text-link" onclick={clear.clone()}>{"Clear search"}</button>}
            </div>
            if total==0 {
                <div class="empty panel">{icon("search")}
                 <h3>{"No lessons found"}</h3><p>{"Try a shorter phrase like “money” or clear your filters."}</p>
                 <button class="primary" onclick={clear}>{"Show all lessons"}</button>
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
    html! {<button class={classes!("save",saved.then_some("selected"))} {title} aria-label={format!("Save {}",path.lessons[0].title)} aria-pressed={saved.to_string()} {onclick}>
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
                if props.best {<span class="flag">{"Best match"}</span>}
                else if count==STEPS {<span class="flag">{icon("check")}{"Mastered"}</span>}
              </div>
              <div class="card-body">
                <span class={classes!("topic-label",format!("tone-{}",p.topic))}>{TOPICS[p.topic].0}</span>
                <h3>{lesson.title}</h3>
                if props.detailed {<p>{lesson.outcome}</p>}
                <div class="meta">
                  <span>{icon("clock")}{format!("{} min",lesson.minutes)}</span><i/>
                  <span>{icon("book-open")}{"Lesson"}</span><i/><span>{"Free"}</span>
                </div>
                if started {
                  <div class="course-caption">{format!("{} · {count}/{STEPS}",p.name)}</div>
                  <progress max={STEPS.to_string()} value={count.to_string()} aria-label="Lessons mastered"/>
                }
              </div>
            </a>
            <Bookmark path={p}/>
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
            <div><span class="eyebrow">{"Continue learning"}</span><h3>{lesson.title}</h3>
            <span class="muted">{format!("Lesson {} of {STEPS} · {} min",index+1,lesson.minutes)}</span></div>
            <span class="primary"><span>{"Continue"}</span>{icon("arrow-right")}</span>
        </a>
    }
}
