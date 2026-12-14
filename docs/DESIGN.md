# From an everyday question to a useful skill

[Try the prototype](https://meherpraveen.github.io/DTI-Khan-Acad/) · [Market evidence and pilot](../PRODUCT.md) · [Build and test](../README.md)

## Understand the people and the constraint

The workshop guide’s 17 stories describe adults balancing family, short breaks, costs and uncertainty about returning to study. Two people saw online video differently. One valued the speed. Another found it distracting. The companion brief describes a working adult who wants to make financial decisions, return to hobbies and learn in small gaps. These are design inputs. Aditi in the brief is a composite persona.

Our initial audience is adults in India taking on responsibility for a job, a household or a commute. New hires and apprentices are the first group to approach through placement cells or employers. Shared-phone users, returning learners and people who prefer an Indian language need to succeed on the same routes. A shopkeeper can use bookkeeping and a caregiver can use the household planner without adopting a salaried worker’s schedule.

### Design question

Can someone start with a real problem, take one useful action in a short break and return later knowing exactly what comes next?

## Choose a structure

We compared a salary-first page, a long catalogue, and a question with four illustrated courses underneath. The salary page worked well for a regular earner but gave a caregiver looking for laundry help little reason to stay. The catalogue exposed too many choices before the learner saw a useful outcome.

The final screen keeps the search banner from `ebf43cf`. A person can ask a question, choose a course or go straight to **Learn by doing**. The four filters narrow both courses and practice. Selecting a filter again clears it. **All lessons** preserves hobbies, wellbeing, career and other courses from the original catalogue.

A course shows its time, objective, syllabus, next available lesson and progress. Quick Learn previews take three cards. A learner can preview a later topic before unlocking its check. Readers can listen where a browser voice exists, watch a short example, take notes or jump to practice. Passing three checks opens a printable personal record and a related course. The record carries no accreditation.

## Prototype and test

Six agents ran simulated customer walkthroughs. Four covered subject areas, one reviewed navigation and accessibility, and one checked external resources. We used local Chromium, sample data, blocked or simulated model calls and keyboard and touch input. The baseline was commit `8b525fc`. The observations below are reproducible software behavior. We have no new customer interviews, retention measurements or willingness-to-pay evidence.

| Simulated learner and job | Obstacle in the earlier build | Change and retest |
| --- | --- | --- |
| First-time smartphone user or older adult applying for a job | Asking how to use a phone surfaced UPI safety. An applicant asking about a CV could land on interviews. | [Smartphone basics](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/phone) covers taps, Downloads and attachments. The simulated email draft accepts an old CV or an unrelated map and explains how to recover. Checking the May CV succeeds. No mail is sent or files uploaded. |
| First-time earner with rent, bills and an unexpected repair | The spending log read 1,500 as 1.50. Several scripts failed. The quiz left the timing of the balance unclear. | [Plan my month](https://meherpraveen.github.io/DTI-Khan-Acad/#/payday) shows before and after spending. The example falls from ₹200 to ₹100 per day. Spending ₹150 per day then leaves a ₹1,500 gap. Twelve scenarios included exact fits and deficits. The log now uses integer paise and validates grouping. |
| Shop operator separating profit from cash | Profit and cash drawer questions could open the same first lesson. | [Bookkeeping](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/shop) distinguishes cash, profit and reconciliation. Targeted searches open the relevant explanation. All three checks and a reload were exercised. |
| Caregiver, homemaker or shift worker sharing household work | Household chores could produce a budget and cleaning the kitchen could produce soup. | [Split the chores](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab/chores) lets learners divide 30 minutes of work, change shifts, and rebalance. All 54 partial and complete assignments across both schedules were checked. Three valid solutions passed. Assignments now survive a language switch. |
| New scooter rider, family car owner or bus commuter | Car maintenance returned plant care. No course connected service planning and trip costs. | [Vehicle care](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/vehicle) covers parked checks, service timing and asking for help. [Compare weekly costs](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab/commute) shows when ₹20 daily parking changes a scooter from ₹50 cheaper to ₹50 dearer than the bus. Both courses were completed. |
| Returning professional with two minutes between tasks | A preview could replace an unfinished exercise. After leaving, the hint disappeared. Videos exposed the correct answer before the check. | The resume card prioritises an interrupted question. Flashcards remember their position. A missed answer stays available on return. Film and transcript now close with a task and recall prompt. Review keeps its place through reload on the same day. |
| Learner using a compact phone, keyboard or Indian language | The fixed bottom bar hid hints. Tamil flashcards could change above the viewport. Machine translation changed filenames and weekdays. | The app preserves file names in all packs, uses weekday labels, keeps focus on a wrong choice, and brings the next step into view on success. The Hindi keyboard journey reached the record and a simulated next-day review. |
| Self-directed learner returning to a hobby | Unstructured results made it hard to choose between a short explanation, video and course. | Search keeps the overview in place with an explicit lesson or preview link and a separate jump to videos. The regression suite checks journaling from bookmark to a completed course, reload, record and review. |

### What changed after the first retest

Initially the budget hint paragraph was entirely below the usable screen at 320 × 568 and 375 × 667 in all 12 languages. The first fix exposed the hint but scrolled the choices away. The next revision aligned the hint above the bottom navigation and restored it after the page regained focus. We verified the choices and hint together on first error, repeated tap and return across three sizes and 12 languages.

The first search pass also over-weighted nouns. A downloaded bus ticket led to commuting and an email to a shop led to bookkeeping. Task-specific phrases now precede subject names. Broad financial questions still offer both household and business choices. The offline lookup is rule-based and can miss unanticipated wording.

### What the checks cover

- `cargo test --locked` checks progression, saved state, exact money arithmetic, search cases, translations, answer choices and media availability.
- `npm test` exercises the release at a GitHub Pages subpath, includes axe WCAG 2.1 A and AA checks on selected screens and uses a simulated model endpoint. The local homepage has a 2 MB uncompressed resource budget.
- `npm run test:mobile` exercises the budget flow on 320 × 568, 375 × 667 and 390 × 844 in every language. It checks the usable region above bottom navigation. Physical-device and screen-reader trials remain open.
- Added resources were checked against publisher pages and public video metadata. External video playback, spoken language, changing course fees and regional availability need separate checks. The 60 local clips use silent slides with translated timed text and transcripts.
- Language packs include machine translations and targeted corrections. All need review by fluent speakers. A first learner pilot should use sample finances and fictional job details.

## Next field test

Recruit people in each of the four situations. Include an older learner, a person who shares a phone, a low-bandwidth commuter, a keyboard or screen-reader user and people who prefer different Indian languages. Let participants pick their language. Ask them to show the task first without guidance. Observe where they hesitate, then ask what they expected.

Measure time to the first correct action, wrong turns, recovery after a planned interruption, and whether they explain the result in their own words. A week later, change the task. Offer a new attachment, bill, shift or fare and measure whether they can apply the skill unaided. Report the denominator, dropouts and language for each result. Course completion alone cannot establish transfer.

The proposed paid pilot is a facilitated first-month independence workshop for placement cells or employers. Learners retain free access. Validate demand with an actual paid pilot and a renewal decision before estimating revenue. Any aggregate evaluation should use opt-in research data. Personal notes, phone numbers, planner figures and individual mistakes stay out of employer reporting.
