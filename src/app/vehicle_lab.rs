use super::*;
use crate::payday::{amount, rupees};

const EXAMPLE: [Text; 5] = ["8", "5", "40", "100", "50"];
const FIELDS: [(Text, i64, i64); 5] = [
    ("One-way distance (km)", 1, 1_000),
    ("Travel days per week", 1, 7),
    ("Scooter mileage (km per litre)", 1, 100),
    ("Petrol price (₹ per litre)", 1, 1_000),
    ("Return bus fare (₹ per day)", 0, 10_000),
];

fn money(paise: i64) -> String {
    let mut text = rupees(paise / 100);
    if paise % 100 != 0 {
        text.push_str(&format!(".{:02}", paise % 100));
    }
    text
}

fn comparison(scooter: i64, bus: i64) -> Text {
    match scooter.cmp(&bus) {
        std::cmp::Ordering::Less => "The scooter costs less.",
        std::cmp::Ordering::Greater => "The bus costs less.",
        std::cmp::Ordering::Equal => "Both cost the same.",
    }
}

#[component]
pub fn VehicleLab() -> Html {
    // Follow language changes while keeping all trip details in this component.
    let _language_updates = use_store();
    let inputs = use_state(|| EXAMPLE.map(String::from));
    let parking = use_state(|| false);
    let answer = use_state(|| None::<bool>);
    let reset = {
        let (inputs, parking, answer) = (inputs.clone(), parking.clone(), answer.clone());
        Callback::from(move |_| {
            inputs.set(EXAMPLE.map(String::from));
            parking.set(false);
            answer.set(None);
        })
    };
    let toggle = {
        let (parking, answer) = (parking.clone(), answer.clone());
        Callback::from(move |_| {
            parking.set(!*parking);
            answer.set(None);
        })
    };
    let values: [Option<i64>; 5] = std::array::from_fn(|i| {
        let (_, min, max) = FIELDS[i];
        amount(&inputs[i])
            .filter(|n| (min..=max).contains(n) && (i >= 3 || !inputs[i].contains('₹')))
    });
    let mut check = Html::default();
    let result = match values {
        [Some(km), Some(days), Some(mileage), Some(price), Some(fare)] => {
            let distance = km * 2 * days;
            // Round once, to the nearest paisa, after counting both legs for the entire week.
            let fuel = (distance * price * 100 + mileage / 2) / mileage;
            let scooter = fuel + if *parking { 20 * days * 100 } else { 0 };
            let bus = fare * days * 100;
            let mut formula = format!("{distance} ÷ {mileage} × {}", rupees(price));
            if *parking {
                formula.push_str(&format!(" + ₹20 × {days}"));
            }
            let rows = [
                ("Scooter", scooter, formula),
                ("Bus", bus, format!("{} × {days}", rupees(fare))),
            ];
            let half = bus / 2;
            check = html! {
                <section class="panel ride-check" aria-labelledby="ride-question">
                    <div>
                        <h2 class="eyebrow">{icon("lightbulb")}{t("Quick recall")}</h2>
                        <p id="ride-question">{t("Would the bus cost less at half fare?")}</p>
                    </div>
                    <div class="ride-choices" role="group" aria-labelledby="ride-question">
                        {for [true, false].into_iter().map(|yes| {
                            let answer = answer.clone();
                            html! {<button type="button" class="secondary" aria-pressed={(*answer == Some(yes)).to_string()}
                                onclick={Callback::from(move |_| answer.set(Some(yes)))}>{t(if yes {"Yes"} else {"No"})}</button>}
                        })}
                    </div>
                    <div class="ride-feedback" role="status">
                        if let Some(yes) = *answer {
                            <strong>{t(if yes == (half < scooter) {"Correct!"} else {"Try another answer"})}</strong>
                            {format!(" {} {} ÷ 2 = {}. {} {}. {}", t("Bus"), money(bus), money(half), t("Scooter"), money(scooter), t(comparison(scooter, half)))}
                        }
                    </div>
                </section>
            };
            html! {<>
                <h2>{t("Weekly difference")}</h2>
                <strong class="ride-amount">{money((scooter - bus).abs())}</strong>
                <b>{t(comparison(scooter, bus))}</b>
                <p class="ride-distance">{icon("route")}{format!("{km} km × 2 × {days} = {distance} km")}</p>
                {for rows.into_iter().map(|(label, cost, formula)| {
                    let share = 100.0 * cost as f64 / scooter.max(bus) as f64;
                    html! {<div class="ride-total">
                        <div class="row"><b>{t(label)}</b><b>{money(cost)}</b></div>
                        <div class="ride-bar" aria-hidden="true"><i style={format!("width:{share}%")}/></div>
                        <small>{formula}</small>
                    </div>}
                })}
            </>}
        }
        _ => html! {<h2>{icon("circle-alert")}{t("Check the highlighted fields.")}</h2>},
    };
    html! {
        <div class="wrap space ride-page" lang={locale()}>
            <a class="back" href="#/path/commute">{icon("arrow-left")}{t("The cost of your commute")}</a>
            <h1>{t("Compare weekly travel costs")}</h1>
            <p>{t("Count only petrol and parking for the scooter. Use whole numbers.")}</p>
            <div class="ride-grid">
                <section class="panel ride-form" aria-labelledby="ride-week">
                    <div class="row">
                        <h2 id="ride-week">{t("Your week")}</h2>
                        <button type="button" class="text-link" onclick={reset}>{icon("rotate-ccw")}{t("Reset example")}</button>
                    </div>
                    {for FIELDS.into_iter().enumerate().map(|(i, (label, min, max))| {
                        let (inputs, answer) = (inputs.clone(), answer.clone());
                        let value = inputs[i].clone();
                        let oninput = Callback::from(move |event: InputEvent| {
                            let mut next = (*inputs).clone();
                            next[i] = event.target_unchecked_into::<HtmlInputElement>().value();
                            inputs.set(next);
                            answer.set(None);
                        });
                        let id = format!("ride-field-{i}");
                        let error = format!("ride-error-{i}");
                        let invalid = values[i].is_none();
                        html! {<div class="ride-field">
                            <label for={id.clone()}>{t(label)}</label>
                            <input {id} type="text" {value} {oninput} inputmode="numeric" autocomplete="off"
                                spellcheck="false" aria-invalid={invalid.to_string()} aria-describedby={invalid.then_some(error.clone())}/>
                            if invalid {
                                <small id={error}>{format!("{} ({min}–{max})",t("Enter a whole number"))}</small>
                            }
                        </div>}
                    })}
                    <label class="ride-parking">
                        <input type="checkbox" checked={*parking} onchange={toggle}/>
                        {t("Add ₹20 a day for parking")}
                    </label>
                </section>
                <section class="ride-result" aria-live="polite" aria-atomic="true">{result}</section>
            </div>
            {check}
            <div class="row ride-end">
                <small>{icon("lock")}{t("Edit the example. Your numbers are cleared when you leave this page.")}</small>
                <a class="primary" href="#/lesson/commute/1">{t("Estimate your fuel cost")}{icon("arrow-right")}</a>
            </div>
        </div>
    }
}
