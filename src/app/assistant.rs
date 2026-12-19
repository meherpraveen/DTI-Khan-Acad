use super::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlVideoElement;
mod challenge;
use challenge::{Challenge, MultipleChoice};

fn keyword(path: &Path) -> Text {
    match path.slug {
        "budget" => "Budget",
        "journal" => "Journaling",
        "sewing" => "Sewing",
        "poster" => "Poster",
        "speaking" => "Speaking",
        "cooking" => "Cooking",
        "shop" => "Business",
        "mindfulness" => "Mindfulness",
        "web" => "Programming",
        "discount" => "Discount",
        "plants" => "Plants",
        "sheets" => "Excel",
        "investing" => "Stock market",
        "payments" => "Payments",
        "earth" => "Science",
        "phone" => "Smartphone basics",
        "vehicle" => "Vehicles",
        "chores" => "Household chores",
        "commute" => "The cost of your commute",
        _ => "Interview",
    }
}

// Keep English terms searchable even when the UI has changed. Split on
// whitespace rather than scalar values so Indic vowel marks stay attached.
pub fn matches(query: &str) -> Vec<&'static Path> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return PATHS.iter().collect();
    }
    if [
        "python",
        "javascript",
        "artificial intelligence",
        "machine learning",
        "neural network",
        "photosynthesis",
        "data science",
        "computer science",
        "computer basics",
        "calculus",
        "economics",
        "chatgpt",
        "github",
        "cryptocurrency",
        "blockchain",
        "spoken english",
        "english speaking",
        "compound interest",
        "compounding",
        "mutual fund",
        "inflation",
    ]
    .iter()
    .any(|term| q.contains(term))
        || (q.split_whitespace().any(|s| s.trim_matches('?') == "ai")
            && !q.contains("poster")
            && !q.contains("design"))
    {
        return vec![];
    }
    if let Some((slug, _)) = task_intent(&q) {
        return find(slug).into_iter().collect();
    }
    if locale() == "en" || q.is_ascii() {
        if !q.chars().any(|c| c.is_ascii_alphabetic()) {
            return vec![];
        }
        let mut found = search(&q);
        if found.len() == PATHS.len() {
            found.clear()
        }
        return found;
    }
    let normalized = q.replace(['?', '।', ',', '.', '!'], " ");
    let mut results = vec![];
    for p in PATHS {
        let mut phrases = vec![t(keyword(p)), t(p.name), t(TOPICS[p.topic].0)];
        phrases.extend(p.lessons.iter().map(|l| t(l.title)));
        if p.slug == "budget" {
            phrases.extend(["First salary", "Payday planner"].map(t));
        }
        let mut score = 0;
        for (i, s) in phrases.iter().enumerate() {
            if normalized.contains(s.trim()) {
                score += if i == 2 { 4 } else { 14 };
            }
            for word in normalized
                .split_whitespace()
                .filter(|s| s.chars().count() >= 3)
            {
                // Ignore words common to unrelated titles in this language.
                if s.split_whitespace()
                    .any(|x| x == word || (word.chars().count() >= 4 && x.starts_with(word)))
                {
                    score += if i == 0 { 9 } else { 1 };
                }
            }
        }
        if score > 0 {
            results.push((score, p))
        }
    }
    results.sort_by_key(|(n, _)| std::cmp::Reverse(*n));
    let best = results.first().map_or(0, |r| r.0);
    results
        .into_iter()
        .filter(|r| r.0 * 2 >= best)
        .map(|(_, p)| p)
        .collect()
}

fn focus_step(path: &Path, query: &str, default: usize) -> usize {
    let q = query.to_lowercase();
    if let Some((slug, step)) = task_intent(&q)
        && slug == path.slug
    {
        return step;
    }
    let groups = match path.slug {
        "investing" => [
            "emergency",
            "interest|debt|loan|emi",
            "stock|market|investment|investing|shares|funds|sip|nifty|sensex",
        ],
        "budget" => [
            "budget|expense|spending",
            "bill|irregular",
            "adjust|buffer|unexpected",
        ],
        "web" => ["html|website", "link|anchor", "css|style"],
        "sheets" => ["sum|excel", "multiply|row", "copy|fixed"],
        "earth" => ["season|tilt", "water|rain|cloud", "climate|weather"],
        "payments" => ["scam|fraud|refund", "recipient", "pending|delayed"],
        _ => ["", "", ""],
    };
    for i in (0..3).rev() {
        if q.contains(&t(path.lessons[i].title).to_lowercase())
            || groups[i].split('|').any(|k| !k.is_empty() && q.contains(k))
        {
            return i;
        }
    }
    if path.slug == "investing" && q.contains(&t("Stock market")) {
        return 2;
    }
    default
}

#[derive(Properties, PartialEq)]
pub struct VideosProps {
    pub path: &'static Path,
    #[prop_or_default]
    pub first: usize,
}
#[derive(Properties, PartialEq)]
pub struct PlayerProps {
    pub path: &'static Path,
    pub step: usize,
}
#[component]
pub fn Player(props: &PlayerProps) -> Html {
    let state = use_store();
    let (path, step) = (props.path, props.step);
    let l = &path.lessons[step];
    let key = format!("{}-{}", path.slug, step + 1);
    let elapsed = state.user.positions.get(&key).copied().unwrap_or(0);
    let initial = use_state(|| elapsed);
    let loaded = Callback::from(move |e: Event| {
        let video = e.target_unchecked_into::<HtmlVideoElement>();
        if *initial > 0 {
            video.set_current_time(*initial as f64);
        }
    });
    let time = {
        let key = key.clone();
        Callback::from(move |e: Event| {
            let node = e.target_unchecked_into::<HtmlVideoElement>();
            let pos = if node.ended() {
                0
            } else {
                node.current_time() as u8
            };
            if pos != elapsed && pos < 40 {
                state.dispatch(Action::Position(key.clone(), pos));
            }
        })
    };
    let error = use_state(|| false);
    let onerror = {
        let error = error.clone();
        Callback::from(move |_| error.set(true))
    };
    html! {<div class="player">
        if !*error{
            <video controls=true playsinline=true preload="metadata" src={format!("watch/{key}.mp4")}
                aria-label={t(l.title)} onloadedmetadata={loaded} ontimeupdate={time.clone()} onended={time} {onerror}/>
            <div class="video-caption"><b>{t(l.title)}</b><p>{t([l.outcome,l.explanation,l.example,l.task,l.question][(elapsed/8).min(4) as usize])}</p></div>
        }else{<p role="status">{t("This device cannot play the clip. Read the transcript below.")}</p>}
        <details><summary>{t("Video transcript")}</summary>
            {for [l.outcome,l.explanation,l.example,l.task,l.question].into_iter().map(|line|html!{<p>{t(line)}</p>})}
        </details>
    </div>}
}

#[component]
pub fn Videos(props: &VideosProps) -> Html {
    let selected = use_state(|| None::<usize>);
    let path = props.path;
    use_effect_with(*selected, move |choice| {
        if choice.is_some()
            && let Some(playing) = document().query_selector(".playing").ok().flatten()
        {
            playing.scroll_into_view();
        }
    });
    let open = |i| {
        let selected = selected.clone();
        Callback::from(move |_| selected.set(i))
    };
    html! {<section class="watch">
        <h2>{t("Videos to watch")}</h2>
        if let Some(i)=*selected {
            <div class="row playing"><b>{t(path.lessons[i].title)}</b>
                <button class="circle" aria-label={t("Close video")} onclick={open(None)}>{icon("x")}</button>
            </div>
            <Player key={format!("{}-{i}",path.slug)} {path} step={i}/>
        }
        <div class="clips">
            {for (0..STEPS).map(|n|{
                let i=(props.first+n)%STEPS;
                let l=&path.lessons[i];
                html!{<button aria-pressed={(*selected==Some(i)).to_string()} onclick={open(Some(i))}>
                    <span class={classes!("thumb",format!("scene-{i}"))}>
                        if i==0 { <img src={path.image()} alt="" loading="lazy"/> }
                        else { <span class="film-art">{icon(if i==1{"lightbulb"}else{"list-checks"})}</span> }
                        <span class="film-play">{icon("play")}</span><b>{"0:40"}</b>
                    </span>
                    <span><strong>{t(l.title)}</strong><small>{t(["Key idea","Worked example","Quick recall"][i])}</small></span>
                </button>}
            })}
        </div>
    </section>}
}

#[derive(Clone, PartialEq, Default, Deserialize)]
#[serde(default)]
struct Response {
    title: String,
    answer: String,
    // Parse separately so a bad question cannot take down the whole overview.
    challenge: Option<serde_json::Value>,
    code: String,
    next: String,
    video_query: String,
    course_query: String,
    link: String,
    source: String,
    unavailable: bool,
}
#[derive(Clone, PartialEq, Deserialize)]
struct External {
    name: String,
    source: String,
    url: String,
}

// Only carry context for standalone follow-ups. A question that names
// another topic (for example, “Tell me more about Python”) starts fresh.
pub fn is_followup(q: &str) -> bool {
    let phrase = q.trim_end_matches(['?', '!', '.', '।']).trim_end();
    ["Give me a task", "Show an example", "Explain it simply"]
        .iter()
        .any(|label| phrase.eq_ignore_ascii_case(&t(label)))
        || matches!(
            phrase.to_ascii_lowercase().as_str(),
            "explain it" | "an example" | "what next" | "tell me more" | "how do i practice"
        )
}

#[derive(Properties, PartialEq)]
pub struct AnswerProps {
    pub subject: String,
    pub follow_up: String,
    pub onask: Callback<String>,
    pub turn: u32,
}

#[derive(Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
struct Recommendations {
    term: String,
    videos: Vec<External>,
    courses: Vec<External>,
    intro: Response,
}

#[derive(Properties, PartialEq)]
struct MediaProps {
    subject: String,
    path: Option<&'static Path>,
    step: usize,
    picks: std::rc::Rc<Recommendations>,
    video: String,
    course: String,
}

fn encoded(terms: &str) -> String {
    js_sys::encode_uri_component(terms)
        .as_string()
        .unwrap_or_default()
}

#[component]
fn Media(props: &MediaProps) -> Html {
    let picks = &props.picks;
    let extra = use_state(|| None::<Vec<External>>);
    let needs_lookup = props.path.is_none() && picks.videos.is_empty();
    {
        let extra = extra.clone();
        let subject = props.subject.clone();
        use_effect_with(needs_lookup, move |needed| {
            if *needed {
                spawn_local(async move {
                    let videos = find_videos(&serde_json::json!({"subject":subject}).to_string())
                        .await
                        .ok()
                        .and_then(|s| s.as_string())
                        .and_then(|raw| serde_json::from_str(&raw).ok())
                        .unwrap_or_default();
                    extra.set(Some(videos));
                });
            }
        });
    }
    let videos = if needs_lookup {
        extra.as_deref().unwrap_or_default()
    } else {
        &picks.videos
    };
    let video = encoded(&props.video);
    let course = encoded(&props.course);
    html! {
      <>
        if let Some(path)=props.path {<Videos {path} first={props.step}/>}
        else {<h2>{t("Videos to watch")}</h2>}
        if !videos.is_empty() {
            <div class="external-list">
                {for videos.iter().map(|r|{
                    let youtube=r.url.starts_with("https://www.youtube.com/");
                    html!{
                    <a href={r.url.clone()} target="_blank" rel="noopener noreferrer">
                    if youtube {<span class="youtube-mark">{icon("play")}</span>}else{{icon("circle-play")}}
                    <span><b>{&r.name}</b><small>if youtube {{"YouTube · "}}{&r.source}</small></span>{icon("arrow-up-right")}
                    </a>}
                })}
            </div>
        }else if needs_lookup && extra.is_none() {
            <p role="status" class="muted">{t("Loading…")}</p>
        }
        <a class="text-link more-videos" href={format!("https://www.youtube.com/results?search_query={video}")} target="_blank" rel="noopener noreferrer">
            {t(if picks.videos.is_empty(){"Search YouTube"}else{"More videos on YouTube"})}
            if picks.videos.is_empty(){ {" · "}{&props.video} }
            {icon("external-link")}
        </a>
        <section id="course-results" aria-labelledby="courses-heading">
            <h2 id="courses-heading">{t(if picks.courses.is_empty(){"Find courses"}else{"Recommended courses"})}</h2>
            if !picks.courses.is_empty(){
              <div class="course-grid">
                {for picks.courses.iter().map(|r|html!{
                  <a class="course-result" href={r.url.clone()} target="_blank" rel="noopener noreferrer">
                     <span class="course-mark">{icon("book-open")}</span>
                     <span><b>{&r.name}</b><small>{&r.source}</small></span>{icon("arrow-up-right")}
                  </a>
                })}
              </div>
            }
            <div class="course-finders">
              <span>{t("Search courses")}{" · "}{&props.course}</span>
              <a class="text-link" target="_blank" href={format!("https://www.coursera.org/search?query={course}")} rel="noopener noreferrer">{"Coursera"}{icon("external-link")}</a>
              <a class="text-link" target="_blank" href={format!("https://www.edx.org/search?q={course}")} rel="noopener noreferrer">{"edX"}{icon("external-link")}</a>
            </div>
            <small class="muted">{t("Course fees and languages vary by provider.")}</small>
        </section>
      </>
    }
}

#[derive(Clone)]
struct Turn {
    question: String,
    answer: String,
    code: String,
    next: String,
}

#[derive(Properties, PartialEq)]
struct ReplyProps {
    onask: Callback<String>,
    pending: bool,
}

#[component]
fn Reply(props: &ReplyProps) -> Html {
    let field = use_node_ref();
    let onsubmit = {
        let field = field.clone();
        let ask = props.onask.clone();
        let pending = props.pending;
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if !pending && let Some(el) = field.cast::<HtmlInputElement>() {
                let value = el.value();
                if !value.trim().is_empty() {
                    ask.emit(value.trim().to_string());
                    el.set_value("");
                }
            }
        })
    };
    html! {
        <form class="reply-box" {onsubmit}>
          <input type="text" ref={field} maxlength="180" autocomplete="off" aria-label={t("Ask another question")} placeholder={t("Ask or reply…")} enterkeyhint="send" required=true />
          <button type="submit" class="primary" aria-label={t("Ask a question")} disabled={props.pending}>{icon("arrow-right")}</button>
        </form>
    }
}

#[component]
pub fn Answer(props: &AnswerProps) -> Html {
    let state = use_store();
    let subject = props.subject.as_str();
    let follow_up = !props.follow_up.is_empty();
    let query = if follow_up {
        props.follow_up.as_str()
    } else {
        subject
    };
    let path = matches(subject).first().copied();
    let step = path.map_or(0, |p| focus_step(p, subject, state.user.count(p) % STEPS));
    let expanded = use_state(|| follow_up);
    let toggle = {
        let expanded = expanded.clone();
        Callback::from(move |_| expanded.set(!*expanded))
    };
    let video_section = use_node_ref();
    let watch_now = {
        let video_section = video_section.clone();
        Callback::from(move |_| {
            if let Some(el) = video_section.cast::<HtmlElement>() {
                let _ = el.focus();
                el.scroll_into_view();
            }
        })
    };
    let remote = use_state(|| None::<Response>);
    // Memory belongs to this result only. It never enters saved learner data.
    let history = use_state(Vec::<Turn>::new);
    let request = serde_json::json!({
        "question":query,"previous":if follow_up{subject}else{""},"subject":subject,"language":locale(),
        "level":LEVELS[state.user.prefs.level],"minutes":state.user.prefs.minutes,
        "path":path.map_or("",|p|p.slug),"lesson":path.map_or("",|p|p.lessons[step].title)
    });
    {
        let remote = remote.clone();
        let expanded = expanded.clone();
        let history = history.clone();
        use_effect_with((request, props.turn), move |(request, _)| {
            let mut request = request.clone();
            remote.set(None);
            if follow_up {
                expanded.set(true);
                let context:Vec<_>=history.iter().skip(history.len().saturating_sub(2)).map(|turn| {
                    // Include the exercise so answers such as "₹350" make sense.
                    let answer:String=if turn.code.is_empty(){turn.answer.chars().take(135).collect()}
                        else { turn.code.chars().take(135).collect() };
                    let next:String=turn.next.chars().take(135).collect();
                    serde_json::json!({"question":turn.question,"answer":format!("{answer} {next}")})
                }).collect();
                request["context"] = serde_json::json!(context);
            }
            let alive = std::rc::Rc::new(std::cell::Cell::new(true));
            let ok = alive.clone();
            spawn_local(async move {
                let reply = consult(&request.to_string())
                    .await
                    .ok()
                    .and_then(|s| s.as_string())
                    .and_then(|s| serde_json::from_str::<Response>(&s).ok())
                    .unwrap_or_default();
                if ok.get() {
                    if reply.source == "Gemini 3.5 Flash Lite" {
                        let mut transcript = if follow_up {
                            (*history).clone()
                        } else {
                            vec![]
                        };
                        if transcript.len() >= 6 {
                            transcript.remove(0);
                        }
                        transcript.push(Turn {
                            question: request["question"].as_str().unwrap_or_default().to_owned(),
                            answer: reply.answer.clone(),
                            code: reply.code.clone(),
                            next: reply.next.clone(),
                        });
                        history.set(transcript);
                    }
                    remote.set(Some(reply));
                }
            });
            move || alive.set(false)
        });
    }
    let pending = remote.is_none();
    let mut response = remote.as_ref().cloned().unwrap_or_default();
    let resource_query = serde_json::json!({
        "subject":subject, "path":path.map_or("",|p|p.slug),"course":response.course_query,
        "minutes":state.user.prefs.minutes,"level":state.user.prefs.level,"language":locale()
    })
    .to_string();
    let picks = use_memo(resource_query, |raw| {
        serde_json::from_str::<Recommendations>(&recommendations(raw)).unwrap_or_default()
    });
    if pending && !follow_up && !picks.intro.answer.is_empty() {
        response = picks.intro.clone();
    }
    let source = if response.source.is_empty() {
        t("Lesson library")
    } else {
        response.source.clone()
    };
    let answered = source == "Gemini 3.5 Flash Lite";
    let previous = &history[..history.len().saturating_sub(usize::from(answered))];
    let video = if response.video_query.is_empty() {
        format!("{} {} tutorial", picks.term, lang_name())
    } else {
        response.video_query
    };
    let course = if response.course_query.is_empty() {
        picks.term.clone()
    } else {
        response.course_query
    };
    let lesson = path.map(|p| &p.lessons[step]);
    let challenge = if pending || follow_up {
        None
    } else if answered {
        response.challenge.and_then(Challenge::parse)
    } else {
        lesson.map(Challenge::from_lesson)
    };
    let loading_challenge = pending && !follow_up && connected();
    let has_challenge = challenge.is_some() || loading_challenge;
    let lower = query.to_ascii_lowercase();
    let simple = query == t("Explain it simply") || lower.contains("simply");
    let example = query == t("Show an example") || lower.contains("example");
    let task = query == t("Give me a task")
        || lower.contains("practice")
        || lower.starts_with("give me a task");
    let title = if follow_up && connected() {
        query.to_owned()
    } else if !response.title.is_empty() {
        response.title
    } else {
        lesson.map_or_else(|| picks.intro.title.clone(), |l| t(l.title))
    };
    let text = if pending && follow_up && connected() {
        String::new()
    } else if !response.answer.is_empty() {
        response.answer
    } else if let Some(l) = lesson {
        if simple {
            overview(&t(l.explanation))
        } else {
            t(if task {
                l.task
            } else if example {
                l.example
            } else {
                l.explanation
            })
        }
    } else {
        String::new()
    };
    let preview = overview(&text);
    let can_expand = lesson.is_some()
        || !response.next.is_empty()
        || !response.link.is_empty()
        || preview != text
        || connected();
    html! {<div class="answer">
        <section class="summary panel" aria-label={t("Quick overview")}>
            <div class="source">{icon("sparkles")}<b>{t(if has_challenge {"Quick challenge"} else {"Quick overview"})}</b>
                if !response.link.is_empty(){
                    <a href={response.link.clone()} target="_blank" rel="noopener noreferrer">{&source}{icon("arrow-up-right")}</a>
                }else if pending && connected() {
                    <small class="thinking" role="status">{"Gemini 3.5 Flash Lite…"}</small>
                }else if !text.is_empty(){<small>{&source}</small>}
            </div>
            if let Some(question) = challenge {
                <MultipleChoice {question}/>
            } else if loading_challenge {
                <div class="quiz-placeholder" aria-hidden="true">
                    <div class="quiz-choices"><span/><span/><span/></div>
                </div>
            }
            <div aria-live="polite" class={has_challenge.then_some("after-challenge")}>
                if response.unavailable {<small class="muted">{t("AI is unavailable. Showing other learning resources.")}</small>}
                if has_challenge {<h2 class="overview-label">{t("Quick overview")}</h2>}
                else if !title.is_empty() {<h2>{title}</h2>}
                if !text.is_empty() {
                    <p class="answer-text">{if *expanded{text}else{preview}}</p>
                    if *expanded && !response.code.is_empty() {
                        <pre class="sample"><code>{&response.code}</code></pre>
                    }
                }else if pending {
                    <p class="muted">{t("Looking for a helpful explanation…")}</p>
                }else{
                    <p>{t("I couldn’t find a reliable overview. Try a shorter topic or use the links below.")}</p>
                }
            </div>
            if let Some(p)=path {
                <a class="start-result text-link" href={if step>state.user.count(p){format!("#/quick/{}/{}",p.slug,step+1)}else{p.link(step,false)}}>
                    {icon("book-open")}
                    {format!("{} · {}",t(if step>state.user.count(p){"Preview"}else{"Start lesson"}), t(p.lessons[step].title))}
                    {icon("arrow-right")}
                </a>
            }
            <div class="actions overview-actions">
                if can_expand && (!response.source.is_empty() || path.is_some() || follow_up){
                    <button type="button" class="primary" aria-expanded={expanded.to_string()} aria-controls="more-learning" onclick={toggle}>
                        {t(if *expanded{"Show less"}else{"Read more"})}{icon("chevron-down")}
                    </button>
                }else if !pending{
                    <a class="secondary" target="_blank" href={if response.link.is_empty(){format!("https://{}.wikipedia.org/wiki/Special:Search?search={}",locale(),js_sys::encode_uri_component(subject))}else{response.link.clone()}} rel="noopener noreferrer">{t("Search Wikipedia")}{icon("external-link")}</a>
                }
                <button type="button" class="secondary" onclick={watch_now} aria-controls="video-results">{icon("circle-play")}{t("Watch videos")}</button>
                if path.is_some_and(|p|p.slug=="budget") {
                    <a class="text-link" href="#/payday">{icon("wallet")}{t("Payday planner")}</a>
                }
            </div>
            <div id="more-learning" hidden={!*expanded}>
                if *expanded {
                    if !has_challenge && !response.next.is_empty(){<p class="tip">{response.next}</p>}
                    else if let Some(l)=lesson {
                        if !example && !task {<p class="tip"><b>{t("For example")}</b>{" · "}{t(l.example)}</p>}
                    }
                    if let Some(p)=path{
                        <div class="learning-links">
                            <a class="text-link" href={format!("#/quick/{}/{}",p.slug,step+1)}>{icon("layers")}{t("Quick Learn")}</a>
                            <a class="text-link" href={format!("#/path/{}",p.slug)}>{icon("route")}{t("Deep Dive")}</a>
                            if p.slug=="budget"{<a class="text-link" href="#/lab">{icon("calculator")}{t("Practice Lab")}</a>}
                        </div>
                    }
                    if !response.link.is_empty(){
                        <a class="text-link" href={response.link} target="_blank" rel="noopener noreferrer">{t("Continue learning")}{" · Wikipedia"}{icon("external-link")}</a>
                    }
                    if !previous.is_empty(){
                        <details class="history">
                            <summary>{t("Earlier answers")}{" ("}{previous.len()}{")"}</summary>
                            {for previous.iter().map(|msg|html!{
                                <div><b>{&msg.question}</b><p>{&msg.answer}</p>
                                    if !msg.code.is_empty(){<pre class="sample"><code>{&msg.code}</code></pre>}
                                    <p class="muted">{&msg.next}</p></div>
                            })}
                        </details>
                    }
                    if connected() && has_challenge {
                        <details class="optional-followup">
                            <summary>{t("Ask another question")}</summary>
                            <Reply onask={props.onask.clone()} {pending}/>
                        </details>
                    } else if connected() { <Reply onask={props.onask.clone()} {pending}/> }
                    if path.is_some() || connected(){
                        <div class="choices follow-ups" role="group" aria-label={t("Ask another question")}>
                        {for ["Show an example","Give me a task","Explain it simply"].into_iter().map(|label|{
                            let onclick=props.onask.reform(move |_|t(label));
                            html!{<button {onclick} disabled={pending && connected()} aria-pressed={(props.follow_up==t(label)).to_string()}>{t(label)}</button>}
                        })}
                        </div>
                    }
                    if connected() {<small class="reply-note muted">{t("OpenRouter and Google receive your questions. Leave out personal details.")}</small>}
                }
            </div>
        </section>
        <section id="video-results" tabindex="-1" ref={video_section} aria-label={t("Videos to watch")}>
            <Media subject={props.subject.clone()} {path} {step} {picks} {video} {course}/>
        </section>
    </div>}
}
