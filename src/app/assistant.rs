use super::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlVideoElement;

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
    results.into_iter().map(|(_, p)| p).collect()
}

fn focus_step(path: &Path, query: &str, default: usize) -> usize {
    let q = query.to_lowercase();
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
            <div class="video-caption"><b>{t(l.title)}</b><p>{t([l.outcome,l.explanation,l.example,l.question,l.why][(elapsed/8).min(4) as usize])}</p></div>
        }else{<p role="status">{t("This device cannot play the clip. Read the transcript below.")}</p>}
        <details><summary>{t("Video transcript")}</summary>
            {for [l.outcome,l.explanation,l.example,l.question,l.options[l.answer],l.why].into_iter().map(|line|html!{<p>{t(line)}</p>})}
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
    next: String,
    video_query: String,
    link: String,
    source: String,
    videos: Vec<External>,
    unavailable: bool,
}
#[derive(Clone, PartialEq, Deserialize)]
struct External {
    name: String,
    source: String,
    url: String,
}

#[derive(Properties, PartialEq)]
pub struct AnswerProps {
    pub query: String,
    #[prop_or_default]
    pub previous: String,
}

#[component]
pub fn Answer(props: &AnswerProps) -> Html {
    let state = use_store();
    let query = props.query.trim();
    let context = props.previous.as_str();
    let subject = if !context.is_empty() && is_followup(query) {
        context
    } else {
        query
    };
    let path = matches(subject).first().copied();
    let step = path.map_or(0, |p| focus_step(p, subject, state.user.count(p) % STEPS));
    let remote = use_state(|| None::<Response>);
    let request = serde_json::json!({
        "question":query,"previous":context,"subject":subject,"language":locale(),
        "level":LEVELS[state.user.prefs.level],"minutes":state.user.prefs.minutes,
        "path":path.map_or("",|p|p.slug),"lesson":path.map_or("",|p|p.lessons[step].title)
    })
    .to_string();
    {
        let remote = remote.clone();
        use_effect_with(request, move |request| {
            let request = request.clone();
            let alive = std::rc::Rc::new(std::cell::Cell::new(true));
            let ok = alive.clone();
            spawn_local(async move {
                let reply = consult(&request)
                    .await
                    .ok()
                    .and_then(|s| s.as_string())
                    .and_then(|s| serde_json::from_str::<Response>(&s).ok())
                    .unwrap_or_default();
                if ok.get() {
                    remote.set(Some(reply));
                }
            });
            move || alive.set(false)
        });
    }
    let pending = remote.is_none();
    let response = remote.as_ref().cloned().unwrap_or_default();
    let source = if response.source.is_empty() {
        t("Lesson library")
    } else {
        response.source.clone()
    };
    let terms = if response.video_query.is_empty() {
        format!("{} {} tutorial", subject, lang_name())
    } else {
        response.video_query.clone()
    };
    let link = js_sys::encode_uri_component(&terms)
        .as_string()
        .unwrap_or_default();
    let simple = query == t("Explain it simply") || query.to_lowercase().contains("simply");
    let is_example = query.to_lowercase().contains("example") || query == t("Show an example");
    let is_task = query.to_lowercase().contains("practice") || query == t("Give me a task");
    html! {<section class="answer" aria-label={t("Assistant")}>
        <div class="summary panel">
            <div class="source">{icon("sparkles")}<b>{t("Learning assistant")}</b>
                if !response.link.is_empty(){<a href={response.link.clone()} target="_blank" rel="noopener noreferrer">{source}{icon("arrow-up-right")}</a>}
                else if path.is_some()||!response.source.is_empty(){<small>{source}</small>}
            </div>
            <div aria-live="polite">
                if pending && (connected()||path.is_none()) {<p class="muted">{t("Looking for a helpful explanation…")}</p>}
                if response.unavailable {<p class="muted">{t("AI is unavailable. Showing other learning resources.")}</p>}
                if !response.answer.is_empty() {
                    if !response.title.is_empty(){<h2>{response.title}</h2>}
                    <p class="answer-text">{response.answer}</p>
                    if !response.next.is_empty(){<p class="tip">{response.next}</p>}
                }else if let Some(p)=path {
                    <h2>{t(p.lessons[step].title)}</h2>
                    <p class="answer-text">{if simple{t(p.lessons[step].explanation).split_inclusive(['.','!','।']).take(2).collect::<String>()}else{t(if is_task{p.lessons[step].task}else if is_example{p.lessons[step].example}else{p.lessons[step].explanation})}}</p>
                    if !is_example && !is_task && !simple {<p class="tip"><b>{t("For example")}</b>{" · "}{t(p.lessons[step].example)}</p>}
                }else if !pending{
                    <p>{t("I couldn’t find a reliable overview. Try a shorter topic or use the links below.")}</p>
                    <a class="text-link" target="_blank" href={format!("https://{}.wikipedia.org/wiki/Special:Search?search={}",locale(),js_sys::encode_uri_component(query))} rel="noopener noreferrer">{t("Search Wikipedia")}{icon("external-link")}</a>
                }
            </div>
            if let Some(p)=path {
                <p class="watch-first">{icon("circle-play")}{t("Watch first")}{" · "}{t(p.lessons[step].title)}</p>
                <div class="actions">
                    <a class="primary" href={format!("#/quick/{}/{}",p.slug,step+1)}>{icon("layers")}{t("Quick Learn")}</a>
                    <a class="secondary" href={format!("#/path/{}",p.slug)}>{icon("route")}{t("Deep Dive")}</a>
                    if p.slug=="budget"{<a class="text-link" href="#/lab">{icon("calculator")}{t("Practice Lab")}</a>}
                </div>
            }
        </div>
        if let Some(path)=path { <Videos {path} first={step}/> }
        else if !pending {<h2>{t("Videos to watch")}</h2>}
        if !response.videos.is_empty() {
            <div class="external-list">
            {for response.videos.into_iter().map(|r|html!{
                <a href={r.url} target="_blank" rel="noopener noreferrer">
                {icon("circle-play")}<span><b>{r.name}</b><small>{r.source}</small></span>{icon("arrow-up-right")}
                </a>
            })}
            </div>
        }
        <a class="text-link" href={format!("https://www.youtube.com/results?search_query={link}")} target="_blank" rel="noopener noreferrer">
            {t("More videos on YouTube")}{icon("external-link")}
        </a>
    </section>}
}

fn is_followup(q: &str) -> bool {
    [
        t("Give me a task"),
        t("Show an example"),
        t("Explain it simply"),
    ]
    .contains(&q.to_string())
        || [
            "give me",
            "explain it",
            "more about",
            "an example",
            "what next",
            "tell me more",
            "how do i practice",
        ]
        .iter()
        .any(|p| q.to_lowercase().starts_with(p))
}

#[component]
pub fn Assistant() -> Html {
    let state = use_store();
    let input = use_node_ref();
    let query = use_state(|| (String::new(), String::new()));
    let ask = {
        let query = query.clone();
        let input = input.clone();
        Callback::from(move |text: String| {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                return;
            }
            let previous = if is_followup(trimmed) {
                if query.1.is_empty() {
                    query.0.clone()
                } else {
                    query.1.clone()
                }
            } else {
                String::new()
            };
            query.set((trimmed.into(), previous));
            if let Some(el) = input.cast::<HtmlInputElement>() {
                el.set_value("");
            }
        })
    };
    let submit = {
        let ask = ask.clone();
        let input = input.clone();
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if let Some(el) = input.cast::<HtmlInputElement>() {
                ask.emit(el.value())
            }
        })
    };
    let empty = query.0.is_empty();
    let pick = state.user.next().unwrap_or_else(|| state.user.pick());
    let topic = pick.lessons[state.user.count(pick) % STEPS].title;
    let suggests = if empty {
        vec![topic, "Stock market", "Excel", "Mindfulness"]
    } else {
        vec!["Show an example", "Give me a task", "Explain it simply"]
    };
    html! {<div class="assistant wrap space">
        <div class="assistant-intro">
            <span class="eyebrow">{icon("sparkles")}{t("Learning assistant")}</span>
            <h1>{t(if empty{"What are you curious about?"}else{"Ask another question"})}</h1>
            <form class="searchbox" role="search" onsubmit={submit}>
                {icon("search")}
                <input ref={input} type="search" aria-label={t("Ask a question")} placeholder={t("Ask about any topic…")} autocomplete="off" required=true maxlength="180"/>
                <button class="submit" type="submit" aria-label={t("Ask")}>{icon("arrow-right")}</button>
            </form>
            <small>{t(if connected(){"Questions go to the AI service. Check important facts and leave out personal details."}else{"Uses lessons and Wikipedia. Keep personal details out of web searches."})}</small>
            if empty || connected() || !matches(if is_followup(&query.0){&query.1}else{&query.0}).is_empty(){
                <div class="choices">{for suggests.into_iter().map(|s|{
                    let ask=ask.clone();
                    html!{<button onclick={Callback::from(move |_|ask.emit(t(s)))}>{t(s)}</button>}
                })}</div>
            }
        </div>
        if !empty {
            <div class="row asked"><h2>{&query.0}</h2>
                <button class="text-link" onclick={let query=query.clone();Callback::from(move |_|query.set(Default::default()))}>{t("Clear")}</button>
            </div>
            <Answer key={format!("{}-{}",query.0,query.1)} query={query.0.clone()} previous={query.1.clone()}/>
        }else{
            <experience::LabLink/>
            <Videos path={pick} first={state.user.count(pick)%STEPS}/>
        }
    </div>}
}
