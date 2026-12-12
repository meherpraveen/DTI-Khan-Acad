use super::*;
use wasm_bindgen_futures::spawn_local;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Panel {
    #[default]
    Closed,
    SignIn,
    Language,
    Preferences,
    Profile,
}
pub type Panels = UseStateHandle<Panel>;
#[hook]
pub fn use_panels() -> Panels {
    use_context::<Panels>().expect("Dialog state")
}

#[derive(PartialEq, Properties)]
pub struct ModalProps {
    pub title: Text,
    pub children: Children,
}
#[component]
fn Modal(props: &ModalProps) -> Html {
    let panels = use_panels();
    let node = use_node_ref();
    {
        let node = node.clone();
        let panels = panels.clone();
        use_effect_with((), move |_| {
            let modal = node.cast::<HtmlDialogElement>().unwrap();
            let cancel = EventListener::new(&modal, "cancel", move |_| panels.set(Panel::Closed));
            let _ = modal.show_modal();
            move || {
                drop(cancel);
                modal.close();
            }
        });
    }
    let close = {
        let panels = panels.clone();
        Callback::from(move |_| panels.set(Panel::Closed))
    };
    html! {<dialog class="sheet" ref={node} aria-labelledby="sheet-title" onclick={Callback::from(move |e:MouseEvent|if e.target_dyn_into::<HtmlDialogElement>().is_some(){panels.set(Panel::Closed)})}>
        <div><div class="row"><h2 id="sheet-title">{t(props.title)}</h2><button class="circle" aria-label={t("Close")} onclick={close}>{icon("x")}</button></div>
            {props.children.clone()}
        </div>
    </dialog>}
}

#[component]
pub fn Languages() -> Html {
    let state = use_store();
    let panels = use_panels();
    let status = use_state(|| "");
    let busy = *status == "Loading…";
    let active = locale();
    html! {<Modal title="Learning language">
        <p class="muted">{t("Choose a language for lessons, practice and the assistant.")}</p>
        <div class="languages">
            {for LANGS.into_iter().map(|(code,native,label)|{
                let state=state.clone();
                let panels=panels.clone();
                let status=status.clone();
                let onclick=Callback::from(move |_|{
                    status.set("Loading…");
                    let (status,panels,state)=(status.clone(),panels.clone(),state.clone());
                    spawn_local(async move {
                        if language(code).await.is_ok(){
                            state.dispatch(Action::Locale(code.into()));
                            panels.set(Panel::Closed);
                        }else{status.set("Couldn’t download this language. Try again.")}
                    })
                });
                html!{<button {onclick} aria-pressed={(active==code).to_string()} disabled={busy}>
                    <span><b lang={code}>{native}</b><small lang="en">{label}</small></span>
                    if active==code {{icon("circle-check")}}
                </button>}
            })}
        </div>
        <p role="status">{t(*status)}</p>
    </Modal>}
}

#[component]
pub fn SignIn() -> Html {
    let panels = use_panels();
    let state = use_store();
    let name = use_node_ref();
    let phone = use_node_ref();
    let create = use_state(|| false);
    let error = use_state(|| "");
    let busy = use_state(|| false);
    let onsubmit = {
        let (name, phone, panels, busy, error) = (
            name.clone(),
            phone.clone(),
            panels.clone(),
            busy.clone(),
            error.clone(),
        );
        let new = *create;
        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();
            if *busy {
                return;
            }
            let username = name.cast::<HtmlInputElement>().unwrap().value();
            let number = phone.cast::<HtmlInputElement>().unwrap().value();
            let (panels, busy, error, state) =
                (panels.clone(), busy.clone(), error.clone(), state.clone());
            busy.set(true);
            spawn_local(async move {
                let result = login(&username, &number, new)
                    .await
                    .ok()
                    .and_then(|v| v.as_string());
                busy.set(false);
                match result.as_deref(){
                    Some("ok")=>{
                        state.dispatch(Action::Account);
                        panels.set(if new {Panel::Preferences}else{Panel::Closed});
                    },
                    Some("missing")=>error.set("No matching profile in this browser. Check your details or create a profile."),
                    Some("exists")=>error.set("This profile already exists. Choose Sign in."),
                    Some("invalid")=>error.set("Enter at least two characters for your username and a valid Indian mobile number."),
                    _=>error.set("Device storage is unavailable. Use a secure browser or continue as a guest."),
                }
            })
        })
    };
    let toggle = {
        let create = create.clone();
        let error = error.clone();
        Callback::from(move |_| {
            create.set(!*create);
            error.set("");
        })
    };
    html! {<Modal title={if *create{"Create your profile"}else{"Sign in"}}>
        <p class="muted">{t("Keep your saved lessons, notes and progress together on this device.")}</p>
        <form {onsubmit}>
            <label for="username">{t("Username")}</label>
            <input ref={name} id="username" type="text" autocomplete="username" autocapitalize="none" minlength="2" maxlength="32" required=true placeholder={t("Your username")}/>
            <label for="phone">{t("Mobile number")}</label>
            <div class="phone"><span>{"+91"}</span><input id="phone" ref={phone} type="tel" inputmode="tel" autocomplete="tel-national" required=true maxlength="18" placeholder="98765 43210"/></div>
            <p class="privacy">{icon("lock")}{t("Device profile only. No SMS verification. Anyone with both details can open it in this browser. Clearing site data deletes it.")}</p>
            if !error.is_empty(){<p class="error" role="alert">{t(*error)}</p>}
            <button type="submit" class="primary wide" disabled={*busy}>
                {t(if *busy{"Opening…"}else if *create{"Create profile"}else{"Sign in"})}{icon("arrow-right")}
            </button>
            <button type="button" class="text-link wide" onclick={toggle} disabled={*busy}>{t(if *create{"Already have a profile? Sign in"}else{"New here? Create a profile"})}</button>
        </form>
        <button class="guest wide" onclick={Callback::from(move |_|panels.set(Panel::Closed))}>{t("Continue as guest")}</button>
    </Modal>}
}

pub fn time_choices(selected: u8, change: Callback<u8>) -> Html {
    html! {<div class="choices time-choices" role="group" aria-label={t("Time available")}>
        {for TIMES.into_iter().map(|n|{
            let cb=change.clone();
            html!{<button type="button" aria-pressed={(selected==n).to_string()} onclick={Callback::from(move |_|cb.emit(n))}>{minutes(n)}</button>}
        })}
    </div>}
}

fn choices(options: &[Text], selected: usize, change: Callback<usize>) -> Html {
    html! {<div class="choices">
        {for options.iter().copied().enumerate().map(|(i,name)|{
            let cb=change.clone();
            html!{<button type="button" aria-pressed={(selected==i).to_string()} onclick={Callback::from(move |_|cb.emit(i))}>{t(name)}</button>}
        })}
    </div>}
}

#[component]
pub fn Personalize() -> Html {
    let panels = use_panels();
    let state = use_store();
    let prefs = use_state(|| state.user.prefs.clone());
    let part = use_state(|| false);
    let set = |apply: fn(&mut Preferences, usize)| {
        let prefs = prefs.clone();
        Callback::from(move |i: usize| {
            let mut next = (*prefs).clone();
            apply(&mut next, i);
            prefs.set(next);
        })
    };
    let toggle = set(|p, i| {
        if !p.topics.remove(&i) {
            p.topics.insert(i);
        }
    });
    let advance = {
        let (prefs, part, panels) = (prefs.clone(), part.clone(), panels.clone());
        Callback::from(move |_| {
            if *part {
                state.dispatch(Action::SetPreferences(Preferences {
                    configured: true,
                    ..(*prefs).clone()
                }));
                panels.set(Panel::Closed);
                link_to("#/");
            } else {
                part.set(true)
            }
        })
    };
    let back = {
        let part = part.clone();
        Callback::from(move |_| {
            if *part {
                part.set(false)
            } else {
                panels.set(Panel::Closed)
            }
        })
    };
    html! {<Modal title="Personalise your learning">
        <progress class="setup-progress" value={if *part{"2"}else{"1"}} max="2" aria-label={t("Personalisation")}/>
        if !*part {
            <fieldset><legend>{t("What interests you?")}</legend>
                <div class="choices">{for TOPICS.iter().copied().enumerate().skip(1).map(|(i,(name,symbol))|{
                    let toggle=toggle.clone();
                    html!{<button type="button" aria-pressed={prefs.topics.contains(&i).to_string()} onclick={Callback::from(move |_|toggle.emit(i))}>{icon(symbol)}{t(name)}</button>}
                })}</div>
            </fieldset>
            <fieldset><legend>{t("Your main goal")}</legend>{choices(&AIMS,prefs.aim,set(|p,i|p.aim=i))}</fieldset>
        }else{
            <fieldset><legend>{t("How familiar are you?")}</legend>{choices(&LEVELS,prefs.level,set(|p,i|p.level=i))}</fieldset>
            <fieldset><legend>{t("Time available")}</legend>{time_choices(prefs.minutes,set(|p,i|p.minutes=i as u8).reform(usize::from))}</fieldset>
            <fieldset><legend>{t("How do you like to learn?")}</legend>{choices(&MODES,prefs.mode,set(|p,i|p.mode=i))}</fieldset>
        }
        <div class="row setup-end"><button class="text-link" onclick={back}>{t(if *part{"Back"}else{"Skip"})}</button>
            <button class="primary" onclick={advance}>{t(if *part{"Show my plan"}else{"Continue"})}{icon("arrow-right")}</button>
        </div>
    </Modal>}
}
