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
            <a class="back" href={back}>{icon("arrow-left")}{if practice{"Back to lesson"}else{"Explore lessons"}}</a>
            <Bookmark {path}/>
          </div>
          <div class="lesson-layout">
            <article class="reader panel">
              <div class="kicker"><span class="eyebrow">{if practice{"Practice"}else{TOPICS[path.topic].0}}</span><i/>{format!("Lesson {} of {STEPS}",step+1)}</div>
              <h1>{lesson.title}</h1>
              if practice {
                <Question {path} {step} repeat={*repeat}/>
              } else {
                <p class="lead">{lesson.outcome}</p>
                <div class="read-meta">
                  <div class="meta"><span>{icon("clock")}{format!("{} min",lesson.minutes)}</span><i/>{"Free"}</div>
                  <Audio {lesson}/>
                </div>
                <p class="copy">{lesson.explanation}</p>
                <section class="example">
                  <h2>{icon("lightbulb")}{"Worked example"}</h2>
                  <p>{lesson.example}</p>
                </section>
                <section class="activity">
                  <h2>{icon("notebook-pen")}{"Try it yourself"}</h2>
                  <p>{lesson.task}</p>
                  if path.slug=="budget" && step==0 {<SpendingLog/>}
                  else {
                    <label for="notes">{"Your notes "} <span class="muted">{"(optional)"}</span></label>
                    <textarea id="notes" value={note} oninput={write} maxlength="2000" rows="3" placeholder="Try an example here…"/>
                  }
                  <small>{icon("lock")}{if has_storage{"Saved automatically in this browser."}else{"Keep sensitive details out of your notes."}}</small>
                </section>
                <div class="reader-end">
                  <a class="primary" href={path.link(step,true)}>{if *repeat {"Practice again"}else{"Start practice"}}{icon("arrow-right")}</a>
                  <a class="text-link" href="#/learning">{if has_storage{"Save & exit"}else{"Exit lesson"}}</a>
                </div>
              }
            </article>
            <aside class="path panel">
              <img src={path.image()} alt="" width="664" height="413"/>
              <div>
                <span class="eyebrow">{"Learning path"}</span>
                <h2>{path.name}</h2>
                <progress max={STEPS.to_string()} value={done.to_string()} aria-label="Lessons mastered"/>
                <span class="muted">{format!("{done} of {STEPS} lessons mastered")}</span>
                <ol>
                {for path.lessons.iter().enumerate().map(|(i,l)|{
                    let title=html!{<>
                        <span class={classes!("number",(i<done).then_some("passed"))}>{if i<done{icon("check")}else if i>done{icon("lock")}else{html!{i+1}}}</span>
                        <span>{l.title}<small>{if i>done{"Locked".into()}else if i<done{"Mastered".into()}else{format!("{} min",l.minutes)}}</small></span>
                    </>};
                    html!{<li>
                        if i<=done {<a class="path-step" aria-current={(step==i).then_some("step")} href={path.link(i,false)}>{title}</a>}
                        else {<div class="path-step disabled">{title}</div>}
                    </li>}
                })}
                </ol>
                if done<STEPS {<p class="path-hint">{"Answer the practice question correctly to unlock the next step."}</p>}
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
            html!{<label>{category}<input type="text" maxlength="12" inputmode="decimal" aria-invalid={amounts[i].is_none().to_string()}
              value={entries[i].clone()} placeholder="0" {oninput}/></label>}
         })}
        </div>
        <output aria-live="polite">
        if let Some(sum)=total {
            <span>{format!("Spent {:.2}", sum as f64 / 100.)}</span>
            <b>{if sum>10000 {format!("Over budget by {:.2}",(sum-10000) as f64 / 100.)}else{format!("Remaining {:.2}",(10000-sum) as f64 / 100.)}}</b>
        } else {<span class="error">{"Enter a positive number or zero for each expense."}</span>}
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
                    "{}. {} {} Here’s an example. {} Try it yourself. {}",
                    l.title, l.outcome, l.explanation, l.example, l.task
                );
                match (
                    window().speech_synthesis(),
                    web_sys::SpeechSynthesisUtterance::new_with_text(&text),
                ) {
                    (Ok(synth), Ok(utterance)) => {
                        let end = status.clone();
                        utterance.set_lang("en");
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
        <button class="text-link" {onclick}>{icon(if playing{"square"}else{"volume-2"})}{if playing{"Stop audio"}else{"Listen"}}</button>
        if failed {<small role="status">{"Audio unavailable on this device."}</small>}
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
        <h2>{lesson.question}</h2>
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
                <span>{lesson.options[index]}</span>
                if selected {{icon(if passed {"circle-check"}else{"x"})}}
            </button>}
          })}
        </div>
        <div aria-live="polite" aria-atomic="true">
          if choice.is_some(){
            <div class={classes!("feedback",if passed{"success"}else{"hint"})}>
              <h3>{icon(if passed {"circle-check"}else{"lightbulb"})}
                {if !passed{"Try another answer"}else if props.repeat{"Correct!"}else if final_lesson{"Path mastered!"}else{"Lesson mastered!"}}</h3>
              <p>{if passed {lesson.why}else{lesson.hint}}</p>
              if passed && !is_review && !props.repeat && !final_lesson {
                <p class="unlocked">{format!("Unlocked · {}",path.lessons[step+1].title)}</p>
              }
            </div>
          }
        </div>
        if passed {
            <div class="reader-end">
              if let Some(next)=&props.review {<button class="primary" onclick={next}>{"Continue"}{icon("arrow-right")}</button>}
              else {
                if final_lesson {<a class="primary" href="#/progress">{"View progress"}{icon("arrow-right")}</a>}
                else {<a class="primary" href={path.link(step+1,false)}>{"Next lesson"}{icon("arrow-right")}</a>}
                <a class="text-link" href="#/learning">{"My learning"}</a>
              }
            </div>
        } else if !is_review {
            <a class="text-link" href={path.link(step,false)}>{icon("book-open")}{"Read the example again"}</a>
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
            <a href="#/learning" class="back">{icon("arrow-left")}{"My learning"}</a>
            <div class="reader panel" tabindex="-1" ref={focus}>
                if let Some(&(path,step))=deck.get(*index) {
                    <span class="eyebrow">{format!("Quick review · {} of {}",*index+1,deck.len())}</span>
                    <h1>{path.lessons[step].title}</h1>
                    <Question key={*index} {path} {step} repeat={true} review={next}/>
                } else if deck.is_empty(){
                    <h1>{"Build your review deck"}</h1><p>{"Pass a lesson’s practice check to add it here."}</p>
                    <a class="primary" href="#/">{"Explore lessons"}</a>
                } else {
                    <span class="eyebrow">{icon("trophy")}{"Quick review"}</span>
                    <h1>{"Review complete!"}</h1>
                    <p>{format!("You recalled {}. Your progress is up to date.",plural(deck.len(),"skill"))}</p>
                    <a class="primary" href="#/progress">{"View progress"}{icon("arrow-right")}</a>
                }
            </div>
        </div>
    }
}
