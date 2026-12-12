use super::*;

#[derive(PartialEq, Properties)]
pub struct LessonProps {
    pub path: &'static Path,
    pub step: usize,
    pub practice: bool,
}

#[component]
pub fn LessonPage(props: &LessonProps) -> Html {
    let state = use_store();
    let LessonProps {
        path,
        step,
        practice,
    } = *props;
    let lesson = &path.lessons[step];
    let done = state.user.count(path);
    let repeat = use_state(|| done > step);
    let watching = use_state(|| state.user.prefs.mode == 2);
    let change_video = {
        let watching = watching.clone();
        Callback::from(move |_| watching.set(!*watching))
    };
    let has_storage = state.warning != Some(TEMPORARY);
    {
        let state = state.clone();
        use_effect_with((), move |_| {
            state.dispatch(Action::Open(path, step, practice))
        });
    }
    let note = state
        .user
        .courses
        .get(path.slug)
        .map(|c| c.notes[step].clone())
        .unwrap_or_default();
    let write = {
        let state = state.clone();
        Callback::from(move |e: InputEvent| {
            state.dispatch(Action::Write(
                path.slug,
                step,
                e.target_unchecked_into::<HtmlTextAreaElement>().value(),
            ))
        })
    };
    let back = if practice {
        path.link(step, false)
    } else {
        "#/".into()
    };
    html! {
        <div class="reading">
          <div class="lesson-toolbar">
            <a class="back" href={back}>{icon("arrow-left")}{if practice{t("Back to lesson")}else{t("Explore lessons")}}</a>
            <Bookmark {path}/>
          </div>
          <div class="lesson-layout">
            <article class="reader panel">
              <div class="kicker"><span class="eyebrow">{t(if practice{"Practice"}else{TOPICS[path.topic].0})}</span><i/>{format!("{} {} / {STEPS}",t("Lesson"),step+1)}</div>
              <h1>{t(lesson.title)}</h1>
              if practice {
                <Question {path} {step} repeat={*repeat}/>
              } else {
                <p class="lead">{t(lesson.outcome)}</p>
                <div class="read-meta">
                  <div class="meta"><span>{icon("clock")}{minutes(lesson.minutes)}</span><i/>{t("Free")}</div>
                  <Audio {lesson}/>
                </div>
                <div class="lesson-formats">
                    <button class="text-link" aria-expanded={watching.to_string()} onclick={change_video}>{icon("circle-play")}{t(if *watching{"Hide video"}else{"Watch"})}</button>
                    <a class="text-link" href={format!("#/quick/{}/{}",path.slug,step+1)}>{icon("layers")}{t("Quick Learn")}</a>
                    <a class="text-link" href={format!("#/path/{}",path.slug)}>{icon("route")}{t("Deep Dive")}</a>
                </div>
                if *watching {<assistant::Player {path} {step}/>}
                <p class="copy">{t(lesson.explanation)}</p>
                if locale()!="en" {
                    <details class="original">
                        <summary>{t("English original")}</summary>
                        <div lang="en"><p>{lesson.explanation}</p><p>{lesson.example}</p><p>{lesson.task}</p></div>
                    </details>
                }
                <section class="example">
                  <h2>{icon("lightbulb")}{t("Worked example")}</h2>
                  <p>{t(lesson.example)}</p>
                </section>
                if path.slug=="budget"{<experience::LabLink/>}
                <section class="activity">
                  <h2>{icon("notebook-pen")}{t("Try it yourself")}</h2>
                  <p>{t(lesson.task)}</p>
                  if path.slug=="budget" && step==0 {<SpendingLog/>}
                  else {
                    <label for="notes">{t("Your notes")} <span class="muted">{t("(optional)")}</span></label>
                    <textarea id="notes" value={note} oninput={write} maxlength="2000" rows="3" placeholder={t("Try an example here…")}/>
                  }
                  <small>{icon("lock")}{if has_storage{t("Saved automatically in this browser.")}else{t("Keep sensitive details out of your notes.")}}</small>
                </section>
                <div class="reader-end">
                  <a class="primary" href={path.link(step,true)}>{if *repeat {t("Practice again")}else{t("Start practice")}}{icon("arrow-right")}</a>
                  <a class="text-link" href="#/learning">{if has_storage{t("Save & exit")}else{t("Exit lesson")}}</a>
                </div>
              }
            </article>
            <aside class="path panel">
              <img src={path.image()} alt="" width="664" height="413"/>
              <div>
                <span class="eyebrow">{t("Learning path")}</span>
                <h2>{t(path.name)}</h2>
                <progress max={STEPS.to_string()} value={done.to_string()} aria-label={t("Lessons mastered")}/>
                <span class="muted">{mastered(done)}</span>
                <ol>
                {for path.lessons.iter().enumerate().map(|(i,l)|{
                    let title=html!{<>
                        <span class={classes!("number",(i<done).then_some("passed"))}>{if i<done{icon("check")}else if i>done{icon("lock")}else{html!{i+1}}}</span>
                        <span>{t(l.title)}<small>{if i>done{t("Locked")}else if i<done{t("Mastered")}else{minutes(l.minutes)}}</small></span>
                    </>};
                    html!{<li>
                        if i<=done {<a class="path-step" aria-current={(step==i).then_some("step")} href={path.link(i,false)}>{title}</a>}
                        else {<div class="path-step disabled">{title}</div>}
                    </li>}
                })}
                </ol>
                if done<STEPS {<p class="path-hint">{t("Answer the practice question correctly to unlock the next step.")}</p>}
              </div>
            </aside>
          </div>
        </div>
    }
}

#[component]
fn SpendingLog() -> Html {
    let state = use_store();
    let entries = state
        .user
        .courses
        .get("budget")
        .map(|c| c.expenses.clone())
        .unwrap_or_default();
    let amounts = entries.each_ref().map(|s| {
        if s.trim().is_empty() {
            Some(0)
        } else {
            s.trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|n| (0.0..=1e9).contains(n))
                .map(|n| (n * 100.).round() as i64)
        }
    });
    let total: Option<i64> = amounts.into_iter().sum();
    html! {<div class="log">
        <div>
         {for ["Travel","Lunch","Groceries"].into_iter().enumerate().map(|(i,category)|{
            let state=state.clone();
            let oninput=Callback::from(move |e:InputEvent|state.dispatch(Action::Log(i,e.target_unchecked_into::<HtmlInputElement>().value())));
            html!{<label>{t(category)}<input type="text" maxlength="12" inputmode="decimal" aria-invalid={amounts[i].is_none().to_string()}
              value={entries[i].clone()} placeholder="0" {oninput}/></label>}
         })}
        </div>
        <output aria-live="polite">
        if let Some(sum)=total {
            <span>{format!("{} {:.2}",t("Spent"), sum as f64 / 100.)}</span>
            <b>{if sum>10000 {format!("{} {:.2}",t("Over budget by"),(sum-10000) as f64 / 100.)}else{format!("{} {:.2}",t("Remaining"),(10000-sum) as f64 / 100.)}}</b>
        } else {<span class="error">{t("Enter a positive number or zero for each expense.")}</span>}
        </output>
    </div>}
}

#[derive(PartialEq, Properties)]
struct AudioProps {
    lesson: &'static Lesson,
}

#[derive(Clone, Copy, PartialEq)]
enum AudioStatus {
    Idle,
    Playing,
    Error,
}

#[component]
fn Audio(props: &AudioProps) -> Html {
    use AudioStatus::*;
    let status = use_state(|| Idle);
    let l = props.lesson;
    {
        let status = status.clone();
        use_effect_with(*status, move |playing| {
            let mut audio = None;
            if *playing == Playing {
                let text = format!(
                    "{}. {} {}. {}. {}",
                    t(l.title),
                    t(l.outcome),
                    t(l.explanation),
                    t(l.example),
                    t(l.task)
                );
                match (
                    window().speech_synthesis(),
                    web_sys::SpeechSynthesisUtterance::new_with_text(&text),
                ) {
                    (Ok(synth), Ok(utterance)) => {
                        let end = status.clone();
                        utterance.set_lang(&format!("{}-IN", locale()));
                        let done = EventListener::new(&utterance, "end", move |_| end.set(Idle));
                        let fail =
                            EventListener::new(&utterance, "error", move |_| status.set(Error));
                        synth.speak(&utterance);
                        audio = Some((synth, utterance, done, fail));
                    }
                    _ => status.set(Error),
                }
            }
            move || {
                if let Some((synth, _, done, fail)) = audio {
                    drop((done, fail));
                    synth.cancel();
                }
            }
        });
    }
    if window().speech_synthesis().is_err() {
        return Html::default();
    }
    let playing = *status == Playing;
    let failed = *status == Error;
    let onclick = Callback::from(move |_| status.set(if playing { Idle } else { Playing }));
    html! {<div class="listen">
        <button class="text-link" {onclick}>{icon(if playing{"square"}else{"volume-2"})}{if playing{t("Stop audio")}else{t("Listen")}}</button>
        if failed {<small role="status">{t("Audio unavailable on this device.")}</small>}
    </div>}
}

#[derive(PartialEq, Properties)]
struct QuestionProps {
    path: &'static Path,
    step: usize,
    repeat: bool,
    #[prop_or_default]
    review: Option<Callback<MouseEvent>>,
}

#[component]
fn Question(props: &QuestionProps) -> Html {
    let state = use_store();
    let path = props.path;
    let step = props.step;
    let lesson = &path.lessons[step];
    let choice = use_state(|| None::<usize>);
    let passed = *choice == Some(lesson.answer);
    let is_review = props.review.is_some();
    let final_lesson = step + 1 == STEPS;
    let mut order = [0, 1, 2];
    if props.repeat {
        order.rotate_left(1);
    }
    html! {
      <section class="question">
        <h2>{t(lesson.question)}</h2>
        <div class="options">
          {for order.into_iter().enumerate().map(|(pos,index)|{
            let selected=*choice==Some(index);
            let choice=choice.clone();
            let state=state.clone();
            let onclick=Callback::from(move |_|{
                choice.set(Some(index));
                if index==lesson.answer{state.dispatch(Action::Check(path,step,index));}
            });
            html!{<button class={classes!(selected.then_some(if passed{"right"}else{"wrong"}))} {onclick} disabled={passed} aria-pressed={selected.to_string()}>
                <span>{["A","B","C"][pos]}</span>
                <span>{t(lesson.options[index])}</span>
                if selected {{icon(if passed {"circle-check"}else{"x"})}}
            </button>}
          })}
        </div>
        <div aria-live="polite" aria-atomic="true">
          if choice.is_some(){
            <div class={classes!("feedback",if passed{"success"}else{"hint"})}>
              <h3>{icon(if passed {"circle-check"}else{"lightbulb"})}
                {if !passed{t("Try another answer")}else if props.repeat{t("Correct!")}else if final_lesson{t("Path mastered!")}else{t("Lesson mastered!")}}</h3>
              <p>{t(if passed {lesson.why}else{lesson.hint})}</p>
              if passed && !is_review && !props.repeat && !final_lesson {
                <p class="unlocked">{format!("{} · {}",t("Unlocked"),t(path.lessons[step+1].title))}</p>
              }
            </div>
          }
        </div>
        if passed {
            <div class="reader-end">
              if let Some(next)=&props.review {<button class="primary" onclick={next}>{t("Continue")}{icon("arrow-right")}</button>}
              else {
                if final_lesson {<a class="primary" href="#/progress">{t("View progress")}{icon("arrow-right")}</a>}
                else {<a class="primary" href={path.link(step+1,false)}>{t("Next lesson")}{icon("arrow-right")}</a>}
                <a class="text-link" href="#/learning">{t("My learning")}</a>
              }
            </div>
        } else if !is_review {
            <a class="text-link" href={path.link(step,false)}>{icon("book-open")}{t("Read the example again")}</a>
        }
      </section>
    }
}

#[component]
pub fn Review() -> Html {
    let state = use_store();
    // Freeze the order until the review ends, even as today's answers update.
    let deck = use_state(|| state.user.review());
    let index = use_state(|| 0);
    let focus = use_node_ref();
    {
        let focus = focus.clone();
        use_effect_with(*index, move |_| {
            if let Some(el) = focus.cast::<HtmlElement>() {
                let _ = el.focus();
            }
            window().scroll_to_with_x_and_y(0., 0.);
        });
    }
    let next = {
        let index = index.clone();
        Callback::from(move |_| index.set(*index + 1))
    };
    html! {
        <div class="review space">
            <a href="#/learning" class="back">{icon("arrow-left")}{t("My learning")}</a>
            <div class="reader panel" tabindex="-1" ref={focus}>
                if let Some(&(path,step))=deck.get(*index) {
                    <span class="eyebrow">{format!("{} · {} / {}",t("Quick review"),*index+1,deck.len())}</span>
                    <h1>{t(path.lessons[step].title)}</h1>
                    <Question key={*index} {path} {step} repeat={true} review={next}/>
                } else if deck.is_empty(){
                    <h1>{t("Build your review deck")}</h1><p>{t("Pass a lesson’s practice check to add it here.")}</p>
                    <a class="primary" href="#/">{t("Explore lessons")}</a>
                } else {
                    <span class="eyebrow">{icon("trophy")}{t("Quick review")}</span>
                    <h1>{t("Review complete!")}</h1>
                    <p>{format!("{} · {}",plural(deck.len(),"skill"),t("Your progress is up to date."))}</p>
                    <a class="primary" href="#/progress">{t("View progress")}{icon("arrow-right")}</a>
                }
            </div>
        </div>
    }
}
