// Reproduce the budget retry walkthrough with fresh guest profiles. Prevent
// external requests and measure the space above the fixed navigation.
const assert = require('node:assert/strict')
const { chromium } = require('playwright')
const prefix = '/DTI-Khan-Acad/'
const server = require('../scripts/serve.cjs')(prefix)
const languages = ['en', 'hi', 'ta', 'te', 'bn', 'mr', 'gu', 'kn', 'ml', 'pa', 'or', 'as']
const sizes = [
  [320, 568],
  [375, 667],
  [390, 844],
]
async function walkthrough(browser, origin, width, height, language) {
  const page = await browser.newPage({
    viewport: { width, height },
    isMobile: true,
    hasTouch: true,
    reducedMotion: 'reduce',
    serviceWorkers: 'block',
  })
  try {
    page.setDefaultTimeout(9000)
    await page.route('**/*', (r) => (new URL(r.request().url()).origin === origin ? r.continue() : r.abort()))
    const get = (sel) => page.locator(sel)
    async function visible(selector) {
      await get(selector).waitFor()
      await page.waitForFunction((sel) => {
        const rect = document.querySelector(sel)?.getBoundingClientRect()
        const nav = document.querySelector('header nav').getBoundingClientRect()
        return (
          rect &&
          rect.top >= -1 &&
          rect.bottom <= nav.top + 1 &&
          rect.left >= -1 &&
          rect.right <= innerWidth + 1
        )
      }, selector)
    }
    async function tap(selector) {
      const target = get(selector)
      await target.evaluate((node) => {
        const box = node.getBoundingClientRect()
        const bottom = document.querySelector('header nav').getBoundingClientRect().top
        if (box.top < 0) scrollBy(0, box.top - 12)
        else if (box.bottom > bottom - 12) scrollBy(0, box.bottom - bottom + 12)
      })
      await target.tap()
    }
    await page.goto(origin + prefix + '#/path/budget')
    await get('.overview-head').waitFor()
    if (language !== 'en') {
      await get('.language-button').tap()
      await get('.languages b[lang="' + language + '"]').tap()
      await get('html[lang="' + language + '-IN"]').waitFor()
      await get('dialog').waitFor({ state: 'detached' })
    }
    await page.evaluate(() => document.fonts.ready)
    await visible('.overview-head .primary')
    await tap('.overview-head a[href*="quick/budget/1"]')
    for (const number of [2, 3]) {
      await tap('.quick button.primary')
      await get('.quick-card')
        .filter({ hasText: number + ' / 3' })
        .waitFor()
      await visible('.quick-card')
    }
    await tap('.quick a.primary')
    async function checkHint() {
      await visible('.feedback.hint p')
      await visible('.options')
      assert.equal(await get('.options button.wrong').count(), 1)
    }
    await tap('.options button:first-child')
    await checkHint()
    await tap('header nav a[href="#/learning"]')
    await get('.resume').waitFor()
    await page.reload()
    await tap('.resume')
    await checkHint()
    await tap('.options button:first-child')
    await checkHint()
    await tap('.options button:nth-child(2)')
    await visible('.feedback.success')
    await visible('.reader-end .primary')
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1))
  } catch (e) {
    throw new Error(language + ' at ' + width + 'x' + height + ' ' + page.url() + ' ' + e.message, {
      cause: e,
    })
  } finally {
    await page.close()
  }
}
async function run() {
  await new Promise((r) => server.listen(0, '127.0.0.1', r))
  const origin = 'http://127.0.0.1:' + server.address().port
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH })
  try {
    await Promise.all(
      sizes.map(async ([w, h]) => {
        for (const lang of languages) await walkthrough(browser, origin, w, h, lang)
        console.log(w + 'x' + h + ' passed for all ' + languages.length + ' languages')
      }),
    )
  } finally {
    await browser.close()
  }
}
run()
  .catch((e) => {
    console.error(e)
    process.exitCode = 1
  })
  .finally(() => server.close())
