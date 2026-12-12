// Exercise exactly the production bundle under a Pages-style project prefix.
const { chromium } = require('playwright')
const { createServer } = require('node:http')
const fs = require('node:fs')
const path = require('node:path')
const assert = require('node:assert/strict')

const prefix = '/DTI-Khan-Acad/'
const dist = path.resolve(__dirname, '../dist')
const types = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.webp': 'image/webp',
}
const server = createServer((req, res) => {
  const { pathname } = new URL(req.url, 'http://localhost')
  const file = path.resolve(dist, pathname.slice(prefix.length) || 'index.html')
  if (
    !pathname.startsWith(prefix) ||
    !file.startsWith(dist + path.sep) ||
    !fs.existsSync(file) ||
    !fs.statSync(file).isFile()
  ) {
    res.writeHead(404).end()
    return
  }
  res.setHeader('Content-Type', types[path.extname(file)] || 'text/plain')
  fs.createReadStream(file).pipe(res)
})

async function run() {
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  const base = 'http://127.0.0.1:' + server.address().port + prefix
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH })
  const errors = []
  const auditFailures = []
  async function newPage() {
    const page = await browser.newPage({ reducedMotion: 'reduce' })
    page.setDefaultTimeout(6500)
    page.on('pageerror', (error) => errors.push(error.message))
    page.on('response', (res) => {
      if (!res.ok()) errors.push(res.status() + ' at ' + res.url())
    })
    return page
  }

  try {
    const page = await newPage()
    const button = (name) => page.getByRole('button', { name, exact: true })
    const link = (name) => page.getByRole('link', { name, exact: true })
    const wait = (selector) => page.locator(selector).first().waitFor()
    const cards = page.locator('article.card')
    async function audit(screen) {
      await page.evaluate(() => document.fonts.ready)
      if (!(await page.evaluate(() => !!window.axe)))
        await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') })
      const violations = await page.evaluate(async () => {
        const { violations } = await window.axe.run({
          runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa'] },
        })
        return violations.map((v) => [v.id, v.nodes.map((n) => [n.target, n.failureSummary])])
      })
      if (violations.length) auditFailures.push({ screen, violations })
    }
    await page.goto(base)
    await wait('article.card')
    assert.equal(await cards.count(), 12)
    await audit('Explore')
    await button('Money').click()
    assert.equal(await cards.count(), 2)
    await button('All topics').click()
    await page.getByLabel('Lesson duration').selectOption('2')
    assert.equal(await cards.count(), 1)
    assert.match(await cards.first().innerText(), /mindful reset/)
    const input = page.getByRole('searchbox')
    await input.fill('unmatched topic')
    await wait('.empty')
    await button('Show all lessons').click()
    await input.fill('How do I keep track of money for my shop?')
    await input.press('Enter')
    assert.match(await cards.first().innerText(), /shop’s cash/)
    await input.fill('How do I start journaling?')
    await button('Search').click()
    await wait('.card')
    await cards.first().locator('.save').click()
    await link('My learning').click()
    await link('Saved').click()
    await wait('.card')
    assert.equal(await cards.count(), 1)
    await audit('Saved')
    await cards.first().locator('.card-link').click()
    await page.locator('textarea').fill('A quiet morning before the train.')
    await page.reload()
    assert.equal(await page.locator('textarea').inputValue(), 'A quiet morning before the train.')
    await audit('Reader')
    await link('Start practice').click()
    await wait('.options')
    await page.locator('.options button').first().click()
    await wait('.feedback.hint')
    await link('Explore').click()
    await page.reload()
    await page.locator('.resume').click()
    await wait('.options')
    assert.ok(page.url().endsWith('#/lesson/journal/1/practice'))
    await audit('Practice')
    await page.getByText('I walked home slowly.', { exact: false }).click()
    await wait('.feedback.success')
    await link('Next lesson').click()
    await link('Start practice').click()
    await page.getByText('What sound did I hear over breakfast?').click()
    await link('Next lesson').click()
    await link('Start practice').click()
    await page.getByText('Write one line after brushing my teeth.').click()
    await wait('.feedback.success')
    await link('View progress').click()
    await page.getByText('1 path mastered').waitFor()
    await audit('Progress')
    await button('Edit goal').click()
    await wait('dialog[open]')
    await audit('Profile')
    await page.getByLabel('First name', { exact: false }).fill('Sam')
    await button('2 skills').click()
    await button('Save changes').click()
    await page.getByText('Sam’s progress').waitFor()
    await page.reload()
    await page.getByText('Sam’s progress').waitFor()
    assert.match(await page.locator('.goal').innerText(), /3 \/ 2/)
    await button('Edit goal').click()
    await page.keyboard.press('Escape')
    await page.locator('dialog').waitFor({ state: 'detached' })
    assert.equal(await page.evaluate(() => document.activeElement.textContent.trim()), 'Edit goal')
    await link('Start review').click()
    for (const text of ['I walked home slowly.', 'What sound did I hear', 'Write one line after brushing']) {
      await page.getByText(text, { exact: false }).click()
      await button('Continue').click()
    }
    await page.getByText('Review complete!').waitFor()
    await link('View progress').click()
    await wait('.goal')
    assert.match(await page.locator('.goal').innerText(), /3 \/ 2/)
    console.log('Search, saving, resume, retry, mastery, profile, streaks and review passed')

    await page.setViewportSize({ width: 375, height: 740 })
    await page.goto(base + '#/lesson/budget/2')
    await page.getByText('One step at a time').waitFor()
    await link('Go to next lesson').click()
    for (const [label, value] of [
      ['Travel', '20'],
      ['Lunch', '12'],
      ['Groceries', '35'],
    ]) {
      await page.getByLabel(label, { exact: true }).fill(value)
    }
    await page.getByText('Remaining 33.00').waitFor()
    await page.reload()
    await page.getByText('Remaining 33.00').waitFor()
    await audit('Mobile reader')
    await page.getByLabel('Travel', { exact: true }).fill('-4')
    await wait('.error')
    await link('Explore').click()
    await wait('.cards')
    await audit('Mobile Explore')
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' })
    for (const route of [
      '',
      'learning',
      'progress',
      'lesson/budget/1',
      'lesson/budget/1/practice',
      'bad-route',
    ]) {
      await page.goto(base + '#/' + route)
      await page.waitForFunction(
        (r) => document.querySelector(r),
        {
          '': '.hero',
          learning: '.tabs',
          progress: '.stats',
          'lesson/budget/1': '.log',
          'lesson/budget/1/practice': '.options',
          'bad-route': '.empty',
        }[route],
      )
      await audit('Dark ' + (route || 'Explore'))
      for (const size of ['100%', '200%']) {
        await page.evaluate((size) => {
          document.documentElement.style.fontSize = size
        }, size)
        for (const [width, height] of [
          [320, 640],
          [375, 740],
          [740, 375],
          [768, 1024],
          [1024, 768],
          [1440, 900],
        ]) {
          await page.setViewportSize({ width, height })
          const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
          assert.ok(
            overflow <= 1,
            route + ' overflows by ' + overflow + ' at ' + width + ' and text size ' + size,
          )
        }
      }
      await page.evaluate(() => document.documentElement.style.removeProperty('font-size'))
    }
    console.log('Mobile log, deep links, route fallback, landscape and viewport checks passed')

    const failBoot = await newPage()
    await failBoot.route('**/*.wasm*', (route) => route.abort())
    await failBoot.goto(base)
    await failBoot.getByRole('button', { name: 'Try again' }).waitFor()
    await failBoot.unroute('**/*.wasm*')
    await failBoot.getByRole('button', { name: 'Try again' }).click()
    await failBoot.locator('article.card').first().waitFor()
    const blocked = await newPage()
    await blocked.addInitScript(() =>
      Object.defineProperty(window, 'localStorage', {
        get() {
          throw new Error('Storage blocked')
        },
      }),
    )
    await blocked.goto(base)
    await blocked.locator('.warning').waitFor()
    await blocked.locator('.card .save').first().click()
    await blocked.locator('.save.selected').waitFor()
    const broken = await newPage()
    await broken.addInitScript(
      (key) => localStorage.setItem(key, 'invalid'),
      'adult-learning:' + prefix.slice(0, -1) + ':v1',
    )
    await broken.goto(base)
    await broken.locator('.warning').waitFor()
    assert.ok(await broken.evaluate(() => Object.keys(localStorage).some((key) => key.includes('backup:'))))
    console.log('Storage fallback and recovery passed')
    assert.deepEqual(errors, [])
    assert.equal(auditFailures.length, 0, JSON.stringify(auditFailures, null, 2))
    console.log('No failed requests, uncaught exceptions or axe WCAG 2.1 A/AA violations on checked screens')
  } finally {
    await browser.close()
  }
}
run()
  .catch((error) => {
    console.error(error)
    process.exitCode = 1
  })
  .finally(() => server.close())
