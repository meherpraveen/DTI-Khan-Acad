# Everyday independence for new earners

The [final prototype and walkthroughs](docs/DESIGN.md) expand the original salary pilot to four common first-month responsibilities. The question on the home screen now leads to smartphone skills, budgeting, chores and vehicles. The private payday exercise remains the first proposed partner pilot. The market evidence below supports testing that entry point. Demand for the other areas still needs direct validation.

## First salary to next payday

[Open the planner](https://meherpraveen.github.io/DTI-Khan-Acad/#/payday) · Product decision, 12 December 2026

**Target** — Adults in India managing their first regular monthly salary, initially new hires and apprentices in their first year of paid work. Test with people who cover their own rent, commute or family commitments and prefer a phone in their own language. Age 18–30 is a recruiting starting point. The defining trait is the new responsibility.

**Promise** — In about two minutes, see what you can spend each day until payday, try a surprise bill, and learn to explain the change in your own language. No bank connection or account is required. Two minutes is a design target to validate.

**Decision** — Teach one recurring decision before asking someone to choose a course. The useful combination is a private calculation, a reversible experiment and a question whose answer changes with the learner’s figures. A learner leaves with a downloadable plan even if they never watch a video.

## Why start here

The workshop described cost pressure, limited time and difficulty choosing among scattered videos. The companion brief proposed an end-to-end personal finance journey, with AI helping when a learner asks a question. The first-job focus is a design hypothesis derived from that evidence. The documents do not establish paid demand.

| Audience | Recurring decision | Route to learners | Main barrier | Choice |
| --- | --- | --- | --- | --- |
| First monthly salary | What can I spend until payday after commitments? | College placement cells and new-hire induction | Trust and numeracy | Start here. A payroll date gives a natural reason to return. |
| Small shop owners | Does the cash drawer reconcile with sales and credit? | Merchant and trade groups | Irregular receipts, business records and tax context | Retain the shop lesson. Test a separate workflow later. |
| First-time investors | Which investment suits a goal? | Search and financial education partners | Product bias, advice risk and established alternatives | Teach foundations after cash-flow confidence. Avoid product recommendations. |
| General adult learners | Varies across work, home and hobbies | Broad search | No common trigger or buyer | Preserve search and the full library as secondary routes. |

## Market evidence and limits

- [MoSPI, PLFS 2023–24, Statements 6 and 10](https://www.mospi.gov.in/sites/default/files/publication_reports/AnnualReport_PLFS2023-24L2.pdf) reports that 47.5% of urban workers in usual status were regular wage or salaried workers. Mean preceding-month earnings among urban regular wage or salaried employees in current weekly status were ₹24,434 for April–June 2024. These are different survey measures. Neither isolates first jobs. The editable ₹30,000 example is a teaching scenario.
- [World Bank, Global Findex 2025](https://www.worldbank.org/en/publication/globalfindex/download-data) reports 65.0% for India in the category “possible and very difficult” for obtaining emergency funds within 30 days. The figure for ages 15–24 is 61.2%. See the [country CSV](https://thedocs.worldbank.org/en/doc/be6615202d1f08a25855c8ac2d615122-0050012025/related/GlobalFindexDatabase2025.csv), code IND, year 2024, indicator `fin24aVD`, rows `all` and `age_cat / ages 15-24`. These are shares of respondents. They support testing an emergency scenario and cannot size a paying market.
- [OECD, Trends in Adult Learning 2025](https://www.oecd.org/en/publications/trends-in-adult-learning_ec0624a6-en.html) identifies work, family and cost constraints. The finding is cross-country context. Test local barriers with Indian earners directly.
- Size the reachable market from partner hiring calendars, eligible cohorts, opt-in rates and repeat orders. Obtain those figures from actual partners before projecting revenue. Multiplying national employment and Findex percentages would mix populations.

### What learners already use

| Alternative | Where it helps | Our product decision |
| --- | --- | --- |
| [Kaksha](https://kaksha.ai.studio/) | Short lessons, visible duration, a ₹50,000 lab and recall | Lead with an editable payday decision. Keep the deeper fictional lab in the course. Leave out promotions, repeated chatbot buttons and streaks earned by visiting. |
| [Zerodha Varsity](https://zerodha.com/varsity/module/personalfinance/) | Detailed personal finance maths, planning and mutual funds, including Hindi material | Offer a quick experience before further reading. Competing on catalogue size has little advantage. |
| [Fold](https://fold.money/) | Connected accounts and consolidated financial activity | Start with four estimates. Let learners rehearse freely before sharing financial details with any provider. |
| [Groww EMI calculator](https://groww.in/calculators/emi-calculator) | Immediate loan repayment calculations | Use the same immediacy for everyday spending. Check whether the learner can apply the answer to another decision. |
| Search, YouTube and conversational AI | Many explanations and demonstrations | Let people ask in the main search field, then choose a short answer, a follow-up, a course or videos. The planner works independently of the model. |

This is a comparison of visible experiences and public product descriptions. It makes no claim of exclusive functionality. A calculator is easy to reproduce. The longer-term advantage to build is a collection of locally reviewed scenarios, evidence of learning transfer across languages and repeat employer distribution.

## Maslow’s needs translated into a learner journey

The model is a lens for designing choices. People can experience several needs at once. No user has to pass a psychological assessment or disclose their income.

| Need | Learner’s question and action | Product value | Evidence to collect |
| --- | --- | --- | --- |
| Physiological | Can I cover food, rent and transport? Enter cash available and unpaid essentials. | Protect basic costs before showing flexible spending. | Can the learner correctly include unpaid expenses and exclude paid ones? |
| Safety, the primary target | What happens if my phone breaks? Set savings and days, then switch on a ₹3,000 repair. | The daily limit changes instantly and a shortfall is explicit. The calculator never offers credit. | Time to a correct explanation of the change. |
| Belonging | Can I still help at home? Include a family commitment in essentials. | Learners can use their preferred language or discuss the locally downloaded plan on their own terms. | Can they model a shared obligation without disclosing it to an employer? |
| Esteem | Can I decide for myself? Test whether ₹150 per day still fits. | Feedback shows the arithmetic. Mistakes are private and retryable. Lesson mastery still requires practice. | First-try accuracy on an unseen example a week later. |
| Self-actualisation | What could I save for next? Adjust the savings amount and practise the suggested next skill. | A longer-term goal is connected to a monthly habit. A return visit can resume lessons without keeping salary amounts. | Voluntary use in the next pay cycle and a self-chosen goal. |

### A worked learner journey

1. A first-job learner opens **Plan my month** without registering. The four editable example values are ₹30,000 available now, ₹18,000 still due, ₹6,000 to set aside and 30 days remaining.
2. ₹6,000 remains for flexible spending. Whole rupees rounded down give ₹200 a day. If rent has already been paid, exclude it from bills still due.
3. A ₹3,000 phone repair lowers the limit to ₹100. Spending ₹150 for 30 days would cost ₹4,500, exceeding the new allowance by ₹1,500. Toggle the repair off and the same purchase fits again.
4. A shortfall points to budgeting. A repair or zero planned savings points to emergency reserves when the plan balances. A positive saving allocation without a shock leads to UPI safety. The challenge is practice. The course separately records mastery.
5. Download an optional plain-text snapshot or leave to clear the numbers. The next visit can resume a lesson. Enter current figures again when payday or obligations change.

For a cash-flow gap, encourage a review of due dates and essential costs. A calculation cannot solve inadequate income. Keep the product educational, never promise safety or steer people into financial products.

## Commercial test

Keep the calculator, core teaching and practice free for learners. Offer an employer or apprenticeship programme a facilitated first-pay session, local-language materials and an aggregate, consent-based learning report. A placement office can introduce a cohort. The buyer pays for delivery and evidence of understanding. No individual financial figures, scores or search histories go to managers. The prototype contains no employer dashboard, sales checkout or hidden tracking.

**Pilot design.** Recruit two employers with 50 consenting adults each. Start with English, Hindi and a locally preferred language selected with the host. Use fictional numbers and a separate voluntary assessment. Compare a planner-first session with the same content presented lesson-first. Rotate assignments within each employer. Give both groups full access after the first task. Check understanding on a new example after seven days and ask about voluntary use at the next payday. Count non-responses and report the denominator. The exercise is directional and too small for language-level effectiveness claims.

**Decisions to pre-register before the pilot**

| Question | Proposed threshold | Decision if missed |
| --- | --- | --- |
| Does a learner get a useful answer quickly? | 70% of starters explain a correct daily amount within two minutes without help. | Observe where amounts are misread. Fix the labels or example before acquiring users. |
| Does the learning transfer? | 60% of all starters solve an unseen scenario correctly on day seven. Compare both groups and report response rates. | Revise the question and feedback, then test again. |
| Is there a natural return trigger? | 30% of starters report a voluntary second use by the next payday. | Interview non-returners before adding reminders. |
| Will a buyer pay again? | At least one of two partners orders a second paid cohort at a price above measured delivery cost. | Rework the offer or distribution channel before scaling. |

**Unit economics to test.** Quote ₹10,000 for a 50-person cohort, equivalent to ₹200 per available seat. With an assumed ₹6,000 in facilitation, support and variable service costs, contribution would be ₹4,000 per cohort before acquisition, localisation, engineering, compliance and overhead. At ₹8,000 in delivery cost it falls to ₹2,000. These are planning assumptions. No customer, price acceptance or commercial outcome has been verified.

**Before commercial release.** Adopt a cleared independent brand or obtain permission for the current name. Commission native-language and financial-education review, test on low-end phones with assistive technology, review privacy and data retention, and replace device-only profile lookup with verified authentication if cross-device accounts are needed. Establish consent and minimum cohort sizes for reporting. Never require a bank connection, salary upload or sharing a downloaded plan to take part.
