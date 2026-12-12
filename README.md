# Khan Academy for Adults

[Open the learning app](https://meherpraveen.github.io/DTI-Khan-Acad/) · [Deployment status](https://github.com/meherpraveen/DTI-Khan-Acad/actions/workflows/pages.yml)

A free, independent learning app built with Rust, Yew and WebAssembly. Search for a task, open a short lesson and try a practice question without creating an account. The 12 paths contain 36 lessons, each estimated at two to five minutes.

## What the workshop changed

The design thinking guide describes 17 learner stories. People balanced work and caregiving, worried about cost, doubted their ability to learn again and lost time sorting through distracting material. The team favored a single useful recommendation for a specific question. Those preferences informed these product decisions.

| Learner need | How the app responds |
| --- | --- |
| I know the task but don’t know the course name | Search accepts phrases such as “write down what I spend” and “sew a button back on.” More general searches such as “budget” can lead to household or shop lessons. |
| I have a few minutes and want to know the commitment | The library shows time and cost. Results include the outcome. Learners can filter by topic and time, read or listen, and start without signing in. |
| I want a useful result today | A worked example leads into a practical task. The first budget lesson includes a live three-entry spending log. Other lessons include an optional notebook. |
| I might have to stop in the middle | Notes, amounts and the current step save as the learner works. Continue learning opens the most recent unfinished path, including an interrupted practice question. |
| I want to know whether I understood | A correct answer to a new scenario unlocks the next step. A missed answer gives a hint and allows another attempt. The three checks together establish path mastery. |
| I want a habit I can sustain | Set a daily goal of one to three distinct skills. Review up to five previously mastered questions, starting with those least recently practiced. A review can count again on a new day. |

The workshop also explored alternative business models, live events, AI tutoring and leaderboards. This static edition prioritizes the guide’s core search, practice and return journey. It uses a curated local catalog and keyword ranking. The AI poster lesson helps the learner draft a prompt for use in an image tool.

## Run locally

Use Bash on Linux, macOS or WSL with [rustup](https://rustup.rs/) and Python 3. The CI build uses Rust 1.100.1 and wasm-bindgen CLI 0.2.130. Run these commands from the folder containing Cargo.toml.

```sh
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
export RUSTUP_TOOLCHAIN=1.100.1
cargo install wasm-bindgen-cli --version 0.2.130 --locked
bash scripts/build.sh
python3 -m http.server 3000 --directory dist --bind 127.0.0.1
```

Open [http://127.0.0.1:3000/](http://127.0.0.1:3000/). After editing, rerun the build and refresh. Use `bash scripts/build.sh --debug` for faster iteration. The build script checks that the CLI matches Cargo.lock and writes a shared cache key for the CSS, JavaScript loader and WebAssembly.

If you already have the compiled site, extract it and run `python3 -m http.server 3000 --bind 127.0.0.1` in the directory containing index.html. Serve it over HTTP or HTTPS. Browsers block module loading from local file URLs.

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

Node.js 24 is used for browser tests only. The suite starts its own HTTP server on an available loopback port under a project subpath.

```sh
npm ci --ignore-scripts
npx playwright install chromium --only-shell
npm test
```

On a minimal Linux runner, use `npx playwright install --with-deps chromium --only-shell` to include system dependencies. To use an installed Chromium, skip the browser download and run `CHROMIUM_PATH=/usr/bin/chromium npm test`.

The suite exercises search, filters, bookmarks, drafts, retries, the full journaling path, recall, keyboard focus, profile changes, the spending log, routing, storage failures and bootstrap recovery. It checks for horizontal page overflow at 320–1440 pixels with 100% and 200% text, and runs automated axe WCAG 2.1 A and AA checks on key screens. These checks complement manual keyboard, screen-reader and device testing.

## Storage and privacy

The app needs no server database, API key, tracking script or third-party asset host. It stores the learner profile, optional notes, bookmarks, resume point and activity dates in localStorage. The key is scoped to the site path. Data stays in that browser profile and origin. Clearing site data removes it, and devices do not synchronize. Storage is unencrypted. Avoid sensitive personal or financial information on shared devices. A failed write displays a warning and the current session can continue in memory. If stored JSON is unreadable, the app tries to preserve a dated backup before starting fresh.

The optional Listen control uses the browser’s speech synthesis engine. Voice availability and processing depend on the browser and operating system. Only authored lesson text is passed to the speech engine. Typed notes and spending amounts stay out of narration.

## Project structure

| Location | Responsibility |
| --- | --- |
| [src/catalog.rs](src/catalog.rs) and [src/lessons.rs](src/lessons.rs) | Topic labels, search vocabulary, lesson content, practice choices and feedback |
| [src/learner.rs](src/learner.rs) | Mastery, resume order, review scheduling, streaks and data validation |
| [src/app](src/app) | Yew routes, application state, browser storage, reader, practice and progress views |
| [static](static) | Startup and retry UI, responsive styles, illustrations, icons and fonts |
| [tests](tests) | Native Rust and headless browser tests |

To add a path, assign it a stable slug, supply a WebP illustration in `static/images/<slug>.webp` and add three lessons with zero-based answer indices. Preserve existing slugs and lesson order so saved progress remains meaningful. If upgrading wasm-bindgen, update Cargo.toml, Cargo.lock, the CLI version and its verified release digest in the workflow together.

## Assets and identity

The illustrations were generated for this project. Plus Jakarta Sans and Fraunces are self-hosted with their [Jakarta](static/fonts/Jakarta-LICENSE.txt) and [Fraunces](static/fonts/Fraunces-LICENSE.txt) licenses. The SVG sprite contains [Lucide](static/images/Lucide-LICENSE.txt) icons. This independent educational project has no affiliation with Khan Academy.
