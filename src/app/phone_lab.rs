use super::*;

// The picker and preview use only these examples. No file input or email client.
#[derive(Clone, Copy, PartialEq)]
enum Sample {
    Map,
    May,
    April,
}

impl Sample {
    fn details(self) -> (Text, Text, Text) {
        match self {
            Self::Map => ("Bus_Map.pdf", "12 May", "420 KB"),
            Self::May => ("CV_May.pdf", "6 May", "126 KB"),
            Self::April => ("CV_April.pdf", "10 April", "98 KB"),
        }
    }

    fn row(self) -> Html {
        let (name, date, size) = self.details();
        html! {<>
            <span class="phone-lab-pdf" aria-hidden="true">{"PDF"}</span>
            <span class="phone-lab-filename"><strong>{name}</strong><small>{t(date)}{" · "}{size}</small></span>
        </>}
    }

    fn preview(self) -> Html {
        match self {
            Self::Map => html! {<>
                {icon("map")}<strong>{t("Bus routes")}</strong>
                <span class="phone-lab-routes" aria-hidden="true">{"12 · 17 · 28"}</span>
            </>},
            _ => html! {<>
                <strong>{"Rina"}</strong>
                <span>{t("Work history")}</span>
                if self == Self::May {<b>{t("Shop assistant")}</b>}
                <b>{t("Office assistant")}</b>
            </>},
        }
    }

    fn feedback(self) -> Text {
        match self {
            Self::Map => "This is a bus map. Choose a CV instead.",
            Self::April => "This April CV is missing the shop job. Try the May copy.",
            Self::May => "The May CV lists the shop job. You checked the right file.",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Draft,
    Downloads,
    Attached(Sample),
    Preview(Sample),
}

#[component]
pub fn PhoneLab() -> Html {
    use Screen::*;
    let state = use_store();
    let screen = use_state(|| Draft);
    let heading = use_node_ref();
    let started = use_mut_ref(|| false);
    let (title, step, back) = match *screen {
        Draft => (t("Email draft"), 1, None),
        Downloads => (t("Downloads"), 2, Some(Draft)),
        Attached(_) => (t("Email draft"), 3, None),
        Preview(file) => (file.details().0.to_owned(), 3, Some(Attached(file))),
    };
    // Restore a predictable tab order when the button just used disappears.
    {
        let heading = heading.clone();
        use_effect_with(*screen, move |_| {
            if *started.borrow()
                && let Some(el) = heading.cast::<HtmlElement>()
            {
                let _ = el.focus();
            }
            *started.borrow_mut() = true;
        });
    }
    let go = |next| {
        let screen = screen.clone();
        Callback::from(move |_: MouseEvent| screen.set(next))
    };
    let onkeydown = {
        let screen = screen.clone();
        Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Escape"
                && let Some(previous) = back
            {
                screen.set(previous);
            }
        })
    };
    html! {
        <div class="wrap space phone-lab">
            <div class="phone-lab-nav">
                <a class="back" href="#/path/phone">{icon("arrow-left")}{t("Smartphone basics")}</a>
                <button class="text-link" onclick={go(Draft)}>{icon("rotate-ccw")}{t("Reset example")}</button>
            </div>
            <div class="phone-lab-layout">
                <div class="phone-lab-brief">
                    <span class="eyebrow">{icon("phone")}{t("Practice Lab")}{" · "}{format!("{step} / 3")}</span>
                    <h1>{t("Attach a PDF to an email")}</h1>
                    <p>{t("Rina added her shop job to her CV in May. Attach the updated CV and open it to check the job is listed.")}</p>
                    <small>{icon("lock")}{t("Practice files only. Nothing is uploaded or sent.")}</small>
                </div>
                <div class="phone-lab-desk">
                    <section class="panel phone-lab-panel" aria-labelledby="phone-lab-title" {onkeydown}>
                        <div class="phone-lab-bar">
                            <h2 id="phone-lab-title" tabindex="-1" ref={heading}>{title}</h2>
                            if let Some(previous) = back {
                                <button class="text-link" onclick={go(previous)}>{icon("arrow-left")}{t("Back")}</button>
                            }
                        </div>
                        if *screen == Downloads {
                            <div class="phone-lab-files">
                                {for [Sample::Map, Sample::May, Sample::April].into_iter().map(|file|html!{
                                    <button onclick={go(Attached(file))}>{file.row()}{icon("chevron-right")}</button>
                                })}
                            </div>
                        } else if let Preview(file) = *screen {
                            <div class="phone-lab-document">{file.preview()}</div>
                            <p role="status" class={classes!("phone-lab-feedback",(file==Sample::May).then_some("phone-lab-success"))}>
                                {icon(if file==Sample::May {"circle-check"}else{"lightbulb"})}
                                <span>if file==Sample::May {<strong>{t("Correct!")}{" "}</strong>}{t(file.feedback())}</span>
                            </p>
                            if file == Sample::May {
                                <a class="primary" href={state.user.resume(find("phone").unwrap())}>{t("Continue learning")}{icon("arrow-right")}</a>
                            } else {
                                <button class="primary" onclick={go(Downloads)}>{t("Choose another file")}{icon("arrow-right")}</button>
                            }
                        } else {
                            <dl class="phone-lab-fields">
                                <div><dt>{t("To")}</dt><dd>{t("Hiring team")}</dd></div>
                                <div><dt>{t("Subject")}</dt><dd>{t("Job application")}</dd></div>
                            </dl>
                            <p class="phone-lab-message">{t("Hello, I’m applying for the cashier role. Please find my CV attached.")}<br/>{"Rina"}</p>
                            if let Attached(file) = *screen {
                                <div class="phone-lab-attachment">
                                    <button onclick={go(Preview(file))}>
                                        {file.row()}<span class="phone-lab-open">{t("Open attachment")}{icon("chevron-right")}</span>
                                    </button>
                                    <button class="circle" aria-label={t("Remove attachment")} title={t("Remove attachment")} onclick={go(Draft)}>{icon("x")}</button>
                                </div>
                            } else {
                                <button class="primary" onclick={go(Downloads)}>
                                    <svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
                                        <path d="M20 11 11 20a6 6 0 0 1-8.5-8.5L12 2a4 4 0 0 1 5.7 5.7L8.5 17a2 2 0 0 1-2.8-2.8L14 6"/>
                                    </svg>
                                    {t("Attach file")}
                                </button>
                            }
                        }
                    </section>
                </div>
            </div>
        </div>
    }
}
