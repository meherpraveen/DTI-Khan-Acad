# Khan Academy for Adults

[Open the learning app](https://meherpraveen.github.io/DTI-Khan-Acad/) · [Deployment status](https://github.com/meherpraveen/DTI-Khan-Acad/actions/workflows/pages.yml)

A free, independent learning app built with Rust, Yew and WebAssembly. Adults in India can ask a question or choose a practical course on technology, finance, household chores or vehicles. The full library includes 20 courses, 60 short lessons, 60 original video explainers and a practice check for every lesson. The interface and lessons are available in English, Hindi, Bengali, Telugu, Tamil, Marathi, Gujarati, Kannada, Malayalam, Punjabi, Odia and Assamese.

[Try the payday planner](https://meherpraveen.github.io/DTI-Khan-Acad/#/payday) · [See all lessons](https://meherpraveen.github.io/DTI-Khan-Acad/#/explore) · [Read the target audience, Maslow journey, market analysis and pilot proposal](PRODUCT.md)

## Try the four practical tasks

| Course | Try it in the browser |
| --- | --- |
| [Smartphone basics](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/phone) | [Check a job attachment](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab/phone). Open the old CV, then find the version with the latest job. |
| [Everyday money management](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/budget) | [Plan my month](https://meherpraveen.github.io/DTI-Khan-Acad/#/payday). Test the impact of a surprise repair. |
| [Everyday household chores](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/chores) | [Split the chores](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab/chores). Change shifts and find a new schedule that fits. |
| [Vehicle care](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/vehicle) and [commuting](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/commute) | [Compare weekly travel costs](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab/commute). Add parking to see which option costs less. |

The activities use fictional examples. They work without a profile, keep edits during a language change and discard them on exit. Complete all three checks in a course to print a personal learning record. This is a self-study milestone with no formal credit.

[Read the design decisions, simulated walkthroughs and next field test](docs/DESIGN.md).

## Try the two-minute salary exercise

1. Choose **Plan my month**. Use the sample or change the money available now, unpaid essentials, planned savings and number of days. Count a paid bill only once by leaving it out of the amount still due.
2. With ₹30,000 in hand, ₹18,000 still due and ₹6,000 set aside, the daily limit for 30 days is ₹200. Switch on **Try a surprise bill**. The phone repair leaves ₹100 a day. Decide whether you can still spend ₹150 a day. Change any amount to try the question again.
3. Download the scenario as a plain-text file if useful. The next lesson depends on the result. A gap leads to budgeting, a balanced repair scenario or zero savings leads to emergency funds, and a balanced plan with savings and no repair leads to UPI safety.

The exercise works after the page has loaded even if the connection drops. It accepts whole rupees up to eight digits, optional Indian separators, local digits and 1–31 days. It rounds a positive daily limit down, shows a shortfall separately and never awards course credit for setting numbers.

## Explore the rest of the library

1. Browse as a guest or open **Sign in → New here? Create a profile**. Use a test username and a fictional Indian-format mobile number. You can switch the language in the header.
2. Select **All lessons → Personalise**. Choose interests, a goal, familiarity, preferred format and the time you have. You can change them later. Picking two minutes brings up flashcards or a due review. Five minutes starts a short lesson, ten takes you into a lesson with practice, and twenty or more opens the connected path.
3. Search for “How do I start budgeting?” and choose **Read more**. Try the [budget path](https://meherpraveen.github.io/DTI-Khan-Acad/#/path/budget), then open the [Practice Lab](https://meherpraveen.github.io/DTI-Khan-Acad/#/lab). The starting ₹46,000 allocation leaves ₹4,000. Set personal expenses to ₹15,000 to see a ₹5,000 shortfall. All figures are examples.
4. Answer a practice question, leave the lesson and open **My learning**. Correct answers unlock further practice. Quick previews can explain later concepts without granting mastery. The next finance path covers emergency savings, interest and shares.
5. Search for “How does the stock market work?” on [Explore](https://meherpraveen.github.io/DTI-Khan-Acad/). **Read more** expands the short overview with examples, follow-up prompts and lesson links. **Watch videos** jumps directly to the clips, which load independently of the explanation. For topics outside the catalogue, try “What is photosynthesis?” or “Astronomy”.

The prototype brief informed the time choices, optional onboarding, finance lab and distinction between a quick explanation and an ordered course. Actual adoption, retention and language quality still need evaluation with adult learners.

## What the workshop changed

The design thinking guide describes 17 learner stories. People balanced work and caregiving, worried about cost, doubted their ability to learn again and lost time sorting through distracting material. The team favored a single useful recommendation for a specific question. Those preferences informed these product decisions.

| Learner need | How the app responds |
| --- | --- |
| I know the task but don’t know the course name | Search accepts phrases such as “write down what I spend” and “sew a button back on.” More general searches such as “budget” can lead to household or shop lessons. |
| I have a few minutes and want to know the commitment | The library shows time and cost. Results include the outcome. Learners can filter by topic and time, read or listen, and start without signing in. |
| I want a useful result today | A worked example leads into a practical task. The first budget lesson includes a live three-entry spending log. Other lessons include an optional notebook. |
| I might have to stop in the middle | Lesson notes, practice log entries and the current step save as the learner works. The resume card remembers the current flashcard or interrupted practice question, including a wrong choice and hint. A same-day review keeps its place on reload. |
| I want to know whether I understood | A correct answer to a new scenario unlocks the next step. A missed answer gives a hint and allows another attempt. The three checks together establish path mastery. |
| I want a habit I can sustain | Set a daily goal of one to three distinct skills. Review up to five previously mastered questions, starting with those least recently practiced. A review can count again on a new day. |

The recommender scores topic and goal matches, familiarity, available time, bookmarks and the last four visited paths. It prioritises unfinished learning, keeps the current path in a separate resume card and lowers the priority of completed paths. Successful practice on different days expands the suggested review interval from one day to three, seven and fourteen days. No missed day removes mastery. This is a deterministic local ranking algorithm.

## Search recommendations and videos

The default build works without credentials. It matches local lessons and authored introductions, offers examples and practice for supported topics, and links to curated YouTube videos. Questions outside the library can trigger requests to Wikipedia for a summary and Wikimedia Commons for related videos. The app links to the source article and the original media pages. Wikipedia extracts are provided by Wikipedia contributors under [CC BY-SA](https://creativecommons.org/licenses/by-sa/4.0/) and may be shortened. Some questions have no reliable result. A language-specific YouTube search is available in that case. Availability, accuracy and language of external content vary.

The short video lessons are silent English slides with timed text and a transcript in the chosen language. Each clip loads only when requested or when Watch is the preferred format. The reader also supports speech synthesis. The translation packs were produced with IndicTrans2 and selected wording was edited manually. They are drafts for user testing. Technical examples and some text fall back to English. Check the original in the lesson, especially for numerical and financial content.

### Live search and follow-ups

The public Pages project uses a separate search endpoint at `https://adult-learning-search-dti.rusticcake32.chatgpt.site/ask` for Gemini 3.5 Flash Lite. It accepts POST requests from the Pages origin. For a demo, search for “How do I learn Python?” and tap one of the three choices in **Quick challenge**. A missed answer gives a hint. A correct answer explains why and unlocks **Practice again** with the choices in a different order. The overview and videos are available at any time.

Gemini returns the question with the explanation in one request per new search. Taps and retries are checked locally, never sent to the model or saved as mastery. If the service is unavailable, matched lessons supply their own questions. The app can still show an overview without a quiz when there is no suitable question. Follow-ups stay in the same discussion. Searching for “Stock market” clears the Python discussion and starts a new challenge.

The app keeps up to six exchanges in memory for the current results. A follow-up sends the original question and short excerpts of the last two exchanges, including the exercise. The model receives the language, experience level, available time and a suggested lesson. Profile names, phone fields, notes, account identifiers and progress records are excluded. Questions go to OpenRouter and Google. Avoid including sensitive details. Third-party services have their own data policies, and AI answers can contain mistakes.

[The recommendation catalogue](static/resources.js) contains 55 YouTube videos and 67 course or study links, with five alternative Hindi destinations. Exact topic matches take priority, with language, experience and time used to order resources. Only fixed links and encoded searches are rendered. The model suggests search terms, never destination URLs. When there is no direct match, the learner can search YouTube, Coursera and edX for the topic. A link does not guarantee availability, local-language instruction or free enrolment.

The hosted Worker stores the credential as the Sites secret `OPENROUTER_API_KEY`. To rotate it, replace the secret and redeploy the Worker. The deployed code is [worker/assistant.mjs](worker/assistant.mjs), with `ALLOWED_ORIGIN=https://meherpraveen.github.io` and a D1 binding named `DB` using [this table](worker/limits.sql). It limits valid requests to eight per minute per IP (shared when unavailable) and 240 per UTC day across the app, including provider failures. The counter table contains expiring buckets, with the client address hashed per minute. It stores no conversations. These caps reduce accidental use and do not replace a spending limit at OpenRouter.

Local builds, forks, and pull request checks default to the library. The official main build uses the public endpoint in [scripts/build.sh](scripts/build.sh). Override the public URL with the Actions variable `ASSISTANT_URL`. Set it to `off` and rebuild to turn the integration off. Browser tests use intercepted responses and never spend provider credits.

### Deploy your own Worker

The standalone [Cloudflare Worker](worker/assistant.mjs) calls [OpenRouter's google/gemini-3.5-flash-lite](https://openrouter.ai/google/gemini-3.5-flash-lite) with a structured response. You need a Cloudflare account, Node.js 24 and an OpenRouter key with a spending limit. The public Pages build never needs that key.

1. In [worker/wrangler.toml](worker/wrangler.toml), check the allowed **origin**. It is the scheme and hostname of the Pages site, without the project path. The standalone configuration uses a Cloudflare rate-limit binding for ten requests per minute per IP and location. Add a D1 binding named `DB` with the schema above for the shared daily cap.
2. From the repository root run the following commands. Enter the key at the secret prompt. Before the secret exists the endpoint returns an unavailable response.

```sh
cd worker
npx wrangler@4 login
npx wrangler@4 deploy
npx wrangler@4 secret put OPENROUTER_API_KEY
```

3. Append `/ask` to the HTTPS Worker URL printed by Wrangler. Save this **public URL only** as the GitHub Actions repository variable `ASSISTANT_URL` and rerun **Test and deploy to GitHub Pages** on main. A local build can also use `ASSISTANT_URL=https://your-worker.example/ask bash scripts/build.sh` with a matching development origin.
4. Submit a search and check for **Gemini 3.5 Flash Lite** above the answer. On timeout, missing credentials, rate limits or invalid output, the app labels the fallback. To disable the integration, set the variable to `off` and rebuild.

Do not commit the key, put it in JavaScript, or enter it in the learning app. The proxy checks browser origin, limits input and output, fixes the model ID and returns only text. Links are assembled by the app. Origin checks and rate limits cannot prevent every form of abuse of a public endpoint. Configure provider spending limits and review data retention and the contributor model's terms before connecting real learners.

## Run locally

Use Bash on Linux, macOS or WSL with [rustup](https://rustup.rs/) and Node.js 24. The CI build uses Rust 1.100.1 and wasm-bindgen CLI 0.2.130. Run these commands from the folder containing Cargo.toml.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
export RUSTUP_TOOLCHAIN=1.100.1
cargo install wasm-bindgen-cli --version 0.2.130 --locked
bash scripts/build.sh
node scripts/serve.cjs
```

Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/). After editing, rerun the build and refresh. Use `bash scripts/build.sh --debug` for faster iteration. The build script checks that the CLI matches Cargo.lock and writes a shared cache key for the CSS, JavaScript loader and WebAssembly.

For a compiled site, use a static HTTP server with byte-range support for seeking in videos. Use HTTPS or localhost for Web Crypto and device profiles. Browsers block module loading from local file URLs.

## Deploy to GitHub Pages

1. Place this project at the root of a GitHub repository with a `main` branch. Include the hidden `.github` folder and both lockfiles.
2. In **Settings → Pages → Build and deployment**, choose **GitHub Actions** as the source. Enable Actions for the repository if necessary.
3. Push to `main` or run **Test and deploy to GitHub Pages** manually on `main`. The deployment job reports the resulting URL in the **github-pages** environment.

[The workflow](.github/workflows/pages.yml) checks formatting, runs Clippy on the host and WebAssembly targets, runs native tests, builds the release and tests it in headless Chromium. Pull requests run the checks without deploying. Only the deployment job can write Pages and request an identity token. The workflow uses commit-pinned GitHub actions and verifies the wasm-bindgen CLI download against its SHA-256 digest.

The upload contains only `dist/`. All assets are relative to the document. A link such as `https://meherpraveen.github.io/DTI-Khan-Acad/#/lesson/journal/1` works on refresh without server rewrites. A deep link to a locked step offers the next available lesson. A custom static host needs to serve .wasm as `application/wasm`.

## Verify changes

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --target wasm32-unknown-unknown -- -D warnings
cargo test --locked
bash scripts/build.sh
```

Node.js 24 runs the proxy contract and browser tests. The suite starts its own HTTP server on an available loopback port under a project subpath.

```sh
npm ci --ignore-scripts
npx playwright install chromium --only-shell
npm test
npm run test:mobile
```

On a minimal Linux runner, use `npx playwright install --with-deps chromium --only-shell` to include system dependencies. To use an installed Chromium, skip the browser download and run `CHROMIUM_PATH=/usr/bin/chromium npm test`.

The additional mobile suite checks the usable screen area for course start, flashcards, retry, reload and the next action across 36 combinations of viewport and language. The release test keeps initial page resources below 2 MB on the uncompressed local test server. It checks the payday arithmetic, a real scenario download, invalid input recovery, language changes, privacy on exit and a connection loss. The suite also exercises search, filters, bookmarks, drafts, retries, the full journaling path, recall, keyboard focus, profile changes, the spending log, routing, storage failures and bootstrap recovery. It also checks encrypted profile isolation, language changes, time and format settings, the budget simulator, video resume, model integration and service failure. Model and web requests are stubbed during CI. It checks for horizontal page overflow at 320–1440 pixels with 100% and 200% text, and runs automated axe WCAG 2.1 A and AA checks on key screens. These checks complement manual keyboard, screen-reader and device testing.

## Storage and privacy

The payday planner keeps its four values and optional repair in the active component only. Switching language keeps the calculation on screen. Navigating away, signing in or reloading clears it. No figures are passed to search, an employer, an analytics service or the device profile. A downloaded plan is an unencrypted file that stays on the device until the learner deletes it. Keep private amounts out of search questions.

Guest progress remains in unencrypted localStorage scoped to the site path. The original guest storage format is supported. Creating a profile starts a separate record in IndexedDB. Device profiles derive an identifier and an AES-GCM key from the username and Indian mobile number with PBKDF2. A new random IV protects each write. The raw number is neither saved by the app nor submitted to a server. A per-tab session in sessionStorage permits reloads and contains key material. Sign out before leaving a shared device.

This is a prototype device login with no SMS verification, identity proof, recovery service or cross-device synchronisation. Anyone who knows both details can open the profile in that browser. This does not defend against a compromised browser or scripts running on the same origin. Clearing site data removes all local progress. Use test details only, keep sensitive information out of notes and avoid simultaneous edits in different tabs. Before using real accounts at scale, add a verified authentication service, server-side access controls, data deletion and backup policies.

Submitted searches may send the topic to Wikimedia. If the Worker is connected it receives the question, relevant previous question, language, time, level and matched lesson identifiers. It forwards the educational context to OpenRouter. Account fields, notes, simulator amounts and progress records are excluded. Keep private details out of questions. External links open the provider’s website.

The optional Listen control uses the browser’s speech synthesis engine. Voice availability and processing depend on the browser and operating system. Only authored lesson text is passed to the speech engine. Typed notes and spending amounts stay out of narration.

## Project structure

| Location | Responsibility |
| --- | --- |
| [src/catalog.rs](src/catalog.rs) and [src/lessons.rs](src/lessons.rs) | Topic labels, search vocabulary, lesson content, practice choices and feedback |
| [src/learner.rs](src/learner.rs) | Mastery, resume order, review scheduling, streaks and data validation |
| [src/payday.rs](src/payday.rs) and [src/app/payday.rs](src/app/payday.rs) | Rupee parsing, daily limits, reversible expense, recall and local download |
| [src/app/courses.rs](src/app/courses.rs) | Featured course groups, practice links and printable learning records |
| [src/app/phone_lab.rs](src/app/phone_lab.rs), [chores_lab.rs](src/app/chores_lab.rs) and [vehicle_lab.rs](src/app/vehicle_lab.rs) | Sample email, shift planner and weekly travel comparison |
| [src/plan.rs](src/plan.rs) | Personalised ranking and time-based entry points |
| [static/platform.js](static/platform.js) | Web Crypto, IndexedDB, language loading and external lookups |
| [static/i18n](static/i18n) | One on-demand message dictionary per Indian language |
| [src/app](src/app) | Yew routes, application state, browser storage, reader, practice and progress views |
| [static](static) | Startup and retry UI, responsive styles, illustrations, icons and fonts |
| [tests](tests) | Native Rust and headless browser tests |

To add a path, assign it a stable slug, supply a WebP illustration in `static/images/<slug>.webp` and add three lessons with zero-based answer indices. Update each language dictionary, then run `node scripts/films.cjs` with Chromium, Playwright and ffmpeg with libx264 installed to regenerate the clips. Pass one or more slugs to rebuild only those courses, for example `node scripts/films.cjs phone chores`. Preserve existing slugs and lesson order so saved progress remains meaningful. If upgrading wasm-bindgen, update Cargo.toml, Cargo.lock, the CLI version and its verified release digest in the workflow together.

## Assets and identity

The illustrations were generated for this project. Plus Jakarta Sans and Fraunces are self-hosted with their [Jakarta](static/fonts/Jakarta-LICENSE.txt) and [Fraunces](static/fonts/Fraunces-LICENSE.txt) licenses. The SVG sprite contains [Lucide](static/images/Lucide-LICENSE.txt) icons. This independent educational project has no affiliation with Khan Academy.
