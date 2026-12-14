use super::*;
use crate::payday::{BILL, DAILY_PURCHASE, EXAMPLE, Plan, parse_fields, rupees};

const LABELS: [Text; 4] = [
    "Money available now",
    "Bills and essentials still due",
    "Savings to set aside",
    "Days until payday",
];
const REPAIR: Text = "Phone repair";
const LIMIT: Text = "Daily spending limit";
const NOTICE: Text = "Educational example only. This is not personal financial advice.";
const PRIVACY: Text = "Edit the example. Your numbers are cleared when you leave this page.";

fn balance(left: i64) -> Text {
    if left < 0 { "Shortfall" } else { "Remaining" }
}

fn snapshot(plan: Plan) -> String {
    let mut lines = vec![t("Payday planner"), String::new()];
    for (label, value) in LABELS.into_iter().zip([
        rupees(plan.cash),
        rupees(plan.bills),
        rupees(plan.savings),
        plan.days.to_string(),
    ]) {
        lines.push(format!("{}  {value}", t(label)));
    }
    if plan.repair > 0 {
        lines.push(format!("{}  {}", t(REPAIR), rupees(plan.repair)));
    }
    lines.push(format!(
        "{}  {}",
        t(balance(plan.left())),
        rupees(plan.left())
    ));
    lines.push(format!("{}  {}", t(LIMIT), rupees(plan.daily())));
    lines.extend([String::new(), t(NOTICE)]);
    format!(
        "data:text/plain;charset=utf-8,%EF%BB%BF{}",
        js_sys::encode_uri_component(&lines.join("\n"))
    )
}

#[derive(Properties, PartialEq)]
pub struct PlannerProps {
    pub back: String,
    pub language: String,
}

#[component]
pub fn Planner(props: &PlannerProps) -> Html {
    let inputs = use_state(|| EXAMPLE.map(String::from));
    let surprise = use_state(|| false);
    let answered = use_state(|| None::<bool>);
    let reset = {
        let (inputs, surprise, answered) = (inputs.clone(), surprise.clone(), answered.clone());
        Callback::from(move |_| {
            inputs.set(EXAMPLE.map(String::from));
            surprise.set(false);
            answered.set(None);
        })
    };
    let toggle = {
        let (surprise, answered) = (surprise.clone(), answered.clone());
        Callback::from(move |_| {
            surprise.set(!*surprise);
            answered.set(None);
        })
    };
    let values = parse_fields(&inputs);
    let plan = Plan::calculate(values, *surprise);
    html! {
        <div class="wrap payday-page" lang={props.language.clone()}>
          <a class="back" href="#/">{icon("arrow-left")}{&props.back}</a>
          <h1>{t("Payday planner")}</h1>
          <p class="plan-privacy">{icon("lock")}{t(PRIVACY)}</p>
          <div class="plan-layout">
            <section aria-label={t("Payday planner")} class="panel plan-inputs">
              <div class="row">
                <h2>{t("Until payday")}</h2>
                <button class="text-link" onclick={reset}>{icon("rotate-ccw")}{t("Reset example")}</button>
              </div>
              {for LABELS.into_iter().enumerate().map(|(index,label)|{
                  let oninput = {
                      let (inputs,answered) = (inputs.clone(),answered.clone());
                      Callback::from(move |event:InputEvent|{
                          let mut next = (*inputs).clone();
                          next[index]=event.target_unchecked_into::<HtmlInputElement>().value();
                          inputs.set(next);
                          answered.set(None);
                      })
                  };
                  let id=format!("figure-{index}");
                  let error=format!("error-{index}");
                  let invalid=values[index].is_none();
                  html!{
                    <div class="figure-row">
                      <label for={id.clone()}>{t(label)}</label>
                      <div class="plan-field">
                        if index!=3 {<span aria-hidden="true">{"₹"}</span>}
                        <input {id} type="text" inputmode="numeric" autocomplete="off" spellcheck="false" aria-invalid={invalid.to_string()} aria-describedby={invalid.then_some(error.clone())} value={inputs[index].clone()} {oninput}/>
                      </div>
                      if invalid {<small class="plan-error" id={error}>{t(if index==3 {"Enter 1 to 31 days."} else {"Enter up to 8 digits in whole rupees."})}</small>}
                    </div>
                  }
              })}
              <button class="repair" aria-pressed={surprise.to_string()} onclick={toggle}>
                {icon("phone")}<span>{t("Try a surprise bill")}<small>{t(REPAIR)}{" · "}{rupees(BILL)}</small></span><i aria-hidden="true"/>
              </button>
            </section>
            <div class="plan-right">
              <section class={classes!("plan-output",plan.is_some_and(|p|p.left()<0).then_some("gap"))} aria-live="polite" aria-atomic="true">
              if let Some(p)=plan {
                <h2>{t(LIMIT)}</h2>
                <div class="daily-compare">
                  if *surprise {
                    <del>{rupees((p.left()+BILL).max(0)/p.days)}</del>{icon("arrow-right")}
                  }
                  <strong class="plan-amount">{rupees(p.daily())}</strong>
                </div>
                <div class="balance-line">
                  <b>{t(balance(p.left()))}{" "}{rupees(p.left())}</b>
                  if !*surprise {<span>{t("Days until payday")}{" · "}{p.days}</span>}
                  else {<span>{t(REPAIR)}{" −"}{rupees(BILL)}</span>}
                </div>
                <div class="cash-bar" aria-hidden="true">
                  {for [p.bills,p.savings,p.repair,p.left().max(0)].into_iter().map(|v|html!{<i style={format!("flex:{v} 1 0%")}/>})}
                </div>
                <div class="cash-key">
                  <span>{t("Essentials")}</span><span>{t("Savings")}</span>
                  if *surprise {<span class="cost">{t(REPAIR)}</span>}
                  if p.left()>0 {<span class="flexible">{t("Remaining")}</span>}
                </div>
                if p.left()<0 {
                  <p>{t("There’s a gap. Check bills and due dates before spending more.")}</p>
                } else {
                  <p>{rupees(p.left())}{" ÷ "}{p.days}{" → "}{rupees(p.daily())}{" "}{t("per day, rounded down")}</p>
                }
                <a class="secondary" download="payday.txt" href={snapshot(p)}>{icon("notebook-pen")}{t("Download plan")}</a>
              } else {
                {icon("circle-alert")}<h2>{t("Check the highlighted fields.")}</h2>
              }
              </section>
            </div>
          </div>
          if let Some(p)=plan {
            <section class="panel plan-check">
              <div>
                <h2 class="eyebrow">{icon("lightbulb")}{t("Quick recall")}</h2>
                <p>{t("Can you spend ₹150 every day without touching bills or savings?")}</p>
              </div>
              <div class="actions">
                {for [true,false].into_iter().map(|yes|{
                    let answered=answered.clone();
                    html!{<button class="secondary" aria-pressed={(*answered==Some(yes)).to_string()} onclick={Callback::from(move |_|answered.set(Some(yes)))}>{t(if yes {"Yes"}else{"No"})}</button>}
                })}
              </div>
              <div role="status" class="plan-feedback">
                if let Some(answer)=*answered {
                  <strong>{t(if p.fits()==answer{"Correct!"}else{"Try another answer"})}</strong>
                  {format!(" {} × {} = {}.",rupees(DAILY_PURCHASE),p.days,rupees(p.purchase_cost()))}
                  <div>{format!("{} · {} {}",t("Before spending"),t(balance(p.left())),rupees(p.left()))}</div>
                  <div>{format!("{} · {} {}",t("After spending"),t(balance(p.after_purchase())),rupees(p.after_purchase()))}</div>
                }
              </div>
            </section>
            if let Some(path)=find(p.next()) {
              <a class="plan-next" href={format!("#/path/{}",path.slug)}>
                <img src={path.image()} width="88" height="60" alt=""/>
                <div><small>{t("Next lesson")}</small><b>{t(path.lessons[0].title)}</b></div>
                {icon("arrow-right")}
              </a>
            }
          }
          <small class="muted">{t(NOTICE)}</small>
        </div>
    }
}
