use super::*;
use web_sys::{ScrollIntoViewOptions, ScrollLogicalPosition};

#[derive(Clone, Deserialize, PartialEq)]
pub(super) struct Challenge {
    question: String,
    correct: String,
    distractors: [String; 2],
    hint: String,
    why: String,
}

impl Challenge {
    pub(super) fn parse(value: serde_json::Value) -> Option<Self> {
        let quiz: Self = serde_json::from_value(value).ok()?;
        let [a, b] = &quiz.distractors;
        let fields = [&quiz.question, &quiz.correct, a, b, &quiz.hint, &quiz.why];
        if fields.iter().any(|s| s.trim().is_empty()) {
            return None;
        }
        let [right, one, two] = [&quiz.correct, a, b].map(|s| s.trim().to_lowercase());
        (right != one && right != two && one != two).then_some(quiz)
    }

    pub(super) fn from_lesson(lesson: &Lesson) -> Self {
        let mut options = lesson.options;
        options.rotate_left(lesson.answer);
        let [correct, first, second] = options.map(t);
        Self {
            question: t(lesson.question),
            correct,
            distractors: [first, second],
            hint: t(lesson.hint),
            why: t(lesson.why),
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct MultipleChoiceProps {
    pub question: Challenge,
}

#[component]
pub(super) fn MultipleChoice(props: &MultipleChoiceProps) -> Html {
    let quiz = &props.question;
    // Answer locally. Neither a guess nor a retry sends a chat message or earns lesson credit.
    let choice = use_state(|| None::<usize>);
    let offset = use_state(|| (js_sys::Math::random() * 3.) as usize);
    let solved = *choice == Some(0);
    let options = [&quiz.correct, &quiz.distractors[0], &quiz.distractors[1]];
    let heading = use_node_ref();
    let feedback = use_node_ref();
    {
        let feedback = feedback.clone();
        // Leave the tapped choice focused and reveal the hint above the mobile navigation.
        use_effect_with(*choice, move |selected| {
            if selected.is_some()
                && let Some(el) = feedback.cast::<HtmlElement>()
            {
                let options = ScrollIntoViewOptions::new();
                options.set_block(ScrollLogicalPosition::Nearest);
                el.scroll_into_view_with_scroll_into_view_options(&options);
            }
        });
    }
    let again = {
        let heading = heading.clone();
        let offset = offset.clone();
        let choice = choice.clone();
        Callback::from(move |_| {
            choice.set(None);
            offset.set((*offset + 1) % 3);
            if let Some(el) = heading.cast::<HtmlElement>() {
                let _ = el.focus();
            }
        })
    };
    html! {
        <div class="search-quiz" role="group" aria-labelledby="quiz-question">
            <h2 id="quiz-question" ref={heading} tabindex="-1">{&quiz.question}</h2>
            <div class="quiz-choices">
                {for ["A", "B", "C"].into_iter().enumerate().map(|(pos, letter)| {
                    let index = (pos + *offset) % 3;
                    let selected = *choice == Some(index);
                    let choice = choice.clone();
                    let onclick = Callback::from(move |_| {
                        if !solved {
                            choice.set(Some(index));
                        }
                    });
                    html! {
                        <button type="button" {onclick} aria-pressed={selected.to_string()}
                            aria-disabled={solved.to_string()} disabled={solved && !selected}
                            class={selected.then_some(if solved {"is-correct"} else {"is-incorrect"})}>
                            <span aria-hidden="true" class="quiz-letter">
                                if selected {{icon(if solved {"check"} else {"x"})}} else {{letter}}
                            </span>
                            <span>{options[index]}</span>
                        </button>
                    }
                })}
            </div>
            <div ref={feedback} role="status" aria-atomic="true">
                if let Some(index) = *choice {
                    <div class={classes!("quiz-feedback", if solved {"solved"} else {"retry"})}>
                        {icon(if solved {"circle-check"} else {"lightbulb"})}
                        <p><span class="sr">{options[index]}{". "}</span>
                            <strong>{t(if solved {"Correct!"} else {"Try another answer"})}</strong>
                            {" "}{if solved {&quiz.why} else {&quiz.hint}}</p>
                    </div>
                }
            </div>
            if solved {
                <button type="button" class="text-link quiz-again" onclick={again}>
                    {icon("rotate-ccw")}{t("Practice again")}
                </button>
            }
        </div>
    }
}
