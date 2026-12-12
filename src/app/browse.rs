use super::*;

#[derive(Clone, PartialEq, Default)]
pub struct Filters {
    query: String,
    topic: usize,
    // While the learner edits the input, keep the last submitted results in place.
    submitted: String,
    follow_up: String,
    turn: u32,
    minutes: u8,
}

#[derive(Properties, PartialEq)]
pub struct ExploreProps {
    pub filters: UseStateHandle<Filters>,
    pub library: bool,
}

impl Filters {
    pub fn back_label(&self) -> String {
        t(if self.query.trim().is_empty() {
            "Money essentials"
        } else {
            "Search results"
        })
    }

    fn submit(&self, text: &str) -> Self {
        let question = text.trim();
        if !self.submitted.is_empty() && assistant::is_followup(question) {
            return Self {
                query: self.submitted.clone(),
                submitted: self.submitted.clone(),
                follow_up: question.into(),
                turn: self.turn.wrapping_add(1),
                ..Self::default()
            };
        }
        Self {
            query: question.into(),
            submitted: question.into(),
            ..Self::default()
        }
    }
}

#[component]
pub fn Explore(props: &ExploreProps) -> Html {
    let state = use_store();
    let f = &props.filters;
    let input = use_node_ref();
    let submitted = !f.submitted.is_empty();
    let heading = use_node_ref();
    {
        let heading = heading.clone();
        use_effect_with((f.submitted.clone(), f.turn), move |(subject, _)| {
            if !subject.is_empty() {
                if let Some(node) = heading.cast::<HtmlElement>() {
                    let _ = node.focus();
                }
                window().scroll_to_with_x_and_y(0., 0.);
            }
        });
    }
    let change = {
        let f = f.clone();
        Callback::from(move |e: InputEvent| {
            let query = e.target_unchecked_into::<HtmlInputElement>().value();
            if !submitted || query.is_empty() {
                f.set(Filters {
                    query,
                    ..Default::default()
                })
            } else {
                f.set(Filters {
                    query,
                    ..(*f).clone()
                })
            }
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
            window().scroll_to_with_x_and_y(0., 0.);
        })
    };
    let ask = {
        let f = f.clone();
        Callback::from(move |question: String| f.set(f.submit(&question)))
    };
    let reply = {
        let f = f.clone();
        Callback::from(move |question: String| {
            f.set(Filters {
                query: f.submitted.clone(),
                follow_up: question,
                turn: f.turn.wrapping_add(1),
                ..(*f).clone()
            });
        })
    };
    let onsubmit = {
        let ask = ask.clone();
        let input = input.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if let Some(el) = input.cast::<HtmlInputElement>() {
                ask.emit(el.value());
            }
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
    let query = if submitted {
        f.submitted.as_str()
    } else {
        f.query.trim()
    };
    let exploring = query.is_empty();
    // Keep the search box still while typing, even when there are no matches.
    let landing = !submitted && !props.library;
    let home = exploring && landing;
    let prompt = t("What do you want to learn today?");
    let paths = if home {
        ["budget", "payments", "investing", "discount"]
            .into_iter()
            .filter_map(find)
            .collect()
    } else if exploring && state.user.prefs.configured {
        state.user.ranked(PATHS.iter().collect())
    } else {
        assistant::matches(query)
    };
    let results: Vec<_> = paths
        .into_iter()
        .filter(|p| {
            if home {
                return true;
            }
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
          <section class={classes!("hero",if landing {"learn-today"} else {"search-strip"})} aria-label={t("Find a lesson")}>
            <div class="hero-body">
              if submitted { <h1 class="sr" tabindex="-1" ref={heading}>{t("Search results")}{" · "}{query}</h1> }
              else if props.library {<h1 class="sr">{t("Explore lessons")}</h1>}
              <form role="search" class="searchbox" {onsubmit}>
                {icon("search")}
                <div class="search-entry">
                  <input id="lesson-search" aria-label={(!landing).then(||t("Search lessons"))} ref={input} type="search" maxlength="180" enterkeyhint="search" placeholder={prompt.clone()} autocomplete="off" value={f.query.clone()} oninput={change}/>
                  if landing {
                    <h1 class="search-prompt">
                      <label for="lesson-search">
                        if locale()=="en" {{"What do you want to "}<span>{"learn today?"}
                          <svg viewBox="0 0 164 14" preserveAspectRatio="none" aria-hidden="true"><path d="M3 10 Q66 -3 157 6 Q165 8 157 9 Q79 5 6 14 Q-1 14 3 10" fill="currentColor"/></svg>
                        </span>} else {{&prompt}}
                      </label>
                    </h1>
                  }
                </div>
                if !f.query.is_empty() {
                  <button type="button" class="circle" aria-label={t("Clear search")} onclick={clear.clone()}>{icon("x")}</button>
                }
                <button type="submit" class="submit" aria-label={t("Search")}>{icon("arrow-right")}</button>
              </form>
              if (!submitted && !exploring) || (submitted && f.query != f.submitted) {
                <small class="search-privacy">{t(if connected(){"OpenRouter and Meta receive your questions. Leave out personal details."}else{"Uses lessons and Wikipedia. Keep personal details out of web searches."})}</small>
              } else if landing {
                <p>{t("Free, bite-sized lessons for everyday life.")}</p>
              }
            </div>
          </section>
          if home {
            <section class="wrap payday-hero" aria-labelledby="payday-title">
              <img class="wallet-art" src="images/payday.webp" width="864" height="576" alt=""/>
              <div class="payday-copy">
                <div class="payday-kicker">{t("First salary")}<i/>{minutes(2)}</div>
                <h2 id="payday-title">{t("Make your salary last.")}</h2>
                <p>{t("Find your daily spending limit and see how a surprise bill changes it.")}</p>
              </div>
              <div class="payday-start">
                <a class="primary" href="#/payday">{t("Plan my month")}{icon("arrow-right")}</a>
                <small>{icon("lock")}{t("No bank details needed")}</small>
              </div>
            </section>
          }
          if landing {
            <div class="home-tools wrap">
              <h2>{t(if home{"Money essentials"}else{"Search results"})}</h2>
              <a class="text-link all-lessons" href="#/explore" onclick={let f=f.clone();Callback::from(move |_|f.set(Filters::default()))}>{t("All lessons")}{icon("arrow-right")}</a>
            </div>
          }
          <section class={classes!("wrap","browse",landing.then_some("essentials"),submitted.then_some("search-results"))} aria-label={t(if submitted{"Search results"}else{"Explore lessons"})}>
            if submitted {
                <assistant::Answer key={format!("{}:{}",locale(),f.submitted)} subject={f.submitted.clone()} follow_up={f.follow_up.clone()} turn={f.turn} onask={reply}/>
                if total>0 {<h2 class="related">{t("Related lessons")}</h2>}
            }else if home {
                if state.user.next().is_some() {<Continue/>}
                else if state.user.prefs.configured {<experience::Today compact={true}/>}
            }else if landing {
                <div role="status" class="sr">{plural(total,"path")}</div>
            }else{
            if unfiltered {
              <a class="back" href="#/">{icon("arrow-left")}{t("Money essentials")}</a>
              <experience::Today/>
            }
            <div class="row results-head">
              <h2 id="results">{if exploring {t("Explore lessons")} else {t("Search results")}}</h2>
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
              </label>
            </div>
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
            if total==0 && !submitted {
                <div class="empty panel">{icon("search")}
                 if exploring {
                    <h3>{t("No lessons found")}</h3><p>{t("Try a shorter phrase like “money” or clear your filters.")}</p>
                 }else{
                    <button class="primary" onclick={let query=f.query.clone();ask.reform(move |_|query.clone())}>{icon("search")}{t("Search")}{" “"}{query}{"”"}</button>
                 }
                 <button class={if exploring{"primary"}else{"text-link wide"}} onclick={Callback::from(move |event|{clear.emit(event);link_to("#/explore")})}>{t("Show all lessons")}</button>
                </div>
            } else if total>0 {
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
