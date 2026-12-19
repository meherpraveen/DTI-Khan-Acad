// Exercise exactly the production bundle under a Pages-style project prefix.
const { chromium } = require('playwright')
const assert = require('node:assert/strict')

const prefix = '/DTI-Khan-Acad/'
const server = require('../scripts/serve.cjs')(prefix)

async function run() {
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve))
  const base = 'http://127.0.0.1:' + server.address().port + prefix
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH })
  const errors = []
  const auditFailures = []
  async function newPage() {
    const page = await browser.newPage({ reducedMotion: 'reduce' })
    page.setDefaultTimeout(8500)
    // Never spend live API credits in CI. The connected test installs its own
    // endpoint below, while all other tests verify the no-service behaviour.
    await page.route(base, async (route) => {
      const response = await route.fetch()
      const body = (await response.text()).replace(
        /name="assistant-url" content="[^"]*"/,
        'name="assistant-url" content=""',
      )
      await route.fulfill({ response, body })
    })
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
    const activity = (name) => page.getByRole('link', { name })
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
    assert.equal(await cards.count(), 4)
    await page.waitForLoadState('networkidle')
    const coldBytes = await page.evaluate(() =>
      performance.getEntriesByType('resource').reduce((sum, r) => sum + r.transferSize, 0),
    )
    console.log('Cold homepage resource bytes', coldBytes)
    assert.ok(coldBytes > 0 && coldBytes < 2_000_000, 'Keep uncompressed initial resources under 2 MB')
    const headline = 'What do you want to learn?'
    const prompt = 'Ask a question or find a lesson…'
    const mainSearch = page.getByRole('searchbox', { name: 'Search lessons', exact: true })
    const title = page.getByRole('heading', { name: headline, exact: true })
    const subtitle = page.getByText('Free, bite-sized lessons for everyday life.', { exact: true })
    assert.equal(await mainSearch.getAttribute('placeholder'), prompt)
    const popular = page.locator('.hero .popular')
    assert.deepEqual(await popular.locator('button').allTextContents(), [
      'Journaling',
      'Excel',
      'Sewing',
      'Stock market',
    ])
    // Keep the heading outside the input and the shortcuts below it, as in ebf43cf.
    const banner = [title, subtitle, mainSearch, popular, activity('Plan my month')]
    let bottom = 0
    for (const part of banner) {
      const box = await part.boundingBox()
      assert.ok(box && box.y >= bottom, 'Homepage elements should be visible and vertically ordered')
      bottom = box.y + box.height
    }
    await audit('Homepage with four courses')
    assert.deepEqual(await cards.locator('.card-link').evaluateAll((nodes) => nodes.map((n) => n.hash)), [
      '#/path/phone',
      '#/path/budget',
      '#/path/chores',
      '#/path/vehicle',
    ])
    for (const [area, slug, url] of [
      ['Tech awareness', 'phone', 'lab/phone'],
      ['Finance & budgeting', 'budget', 'payday'],
      ['Household chores', 'chores', 'lab/chores'],
      ['Vehicles', 'vehicle', 'lab/commute'],
    ]) {
      await button(area).click()
      assert.equal(await cards.first().locator('.card-link').getAttribute('href'), '#/path/' + slug)
      assert.equal(await page.locator('.workshop').getAttribute('href'), '#/' + url)
    }
    await button('Featured').click()
    await activity('Attach a PDF to an email').click()
    await button('Attach file').click()
    await page.getByText('CV_April.pdf', { exact: true }).click()
    await page.locator('.phone-lab-open').click()
    await button('Choose another file').click()
    await page.getByText('CV_May.pdf', { exact: true }).click()
    await page.locator('.phone-lab-open').click()
    await link('Continue learning').waitFor()
    await audit('Verified attachment')
    await link('Explore').click()
    await activity('Split the chores').click()
    for (const item of ['Dev · Wash the dishes', 'Noor · Fold the laundry', 'Noor · Sweep the floor'])
      await button(item).click()
    await wait('.chores-feedback:not(.chores-over)')
    assert.match(await page.locator('.chores-feedback').innerText(), /All three chores fit/)
    await button('Try a shift change').click()
    // Keep work on screen while changing languages, including a deliberately overbooked shift.
    for (const language of ['hi', 'en']) {
      await page.locator('.language-button').click()
      await page.locator('.languages b[lang="' + language + '"]').click()
      await page.locator('.chores-lab[lang="' + language + '"]').waitFor()
      assert.equal(await page.locator('.chores-choice[aria-pressed=true]').count(), 3)
      assert.equal(await page.locator('.chores-switch').getAttribute('aria-pressed'), 'true')
    }
    await wait('.chores-feedback.chores-over')
    await button('Noor · Wash the dishes').click()
    await button('Dev · Fold the laundry').click()
    assert.match(await page.locator('.chores-feedback').innerText(), /All three chores fit/)
    await link('Explore').click()
    await activity('Compare weekly travel costs').click()
    assert.match(await page.locator('.ride-result').innerText(), /The scooter costs less/)
    await page.locator('.ride-parking').click()
    assert.match(await page.locator('.ride-result').innerText(), /The bus costs less/)
    await page.locator('.ride-parking').click()
    await page.getByLabel('Return bus fare').fill('४०')
    assert.match(await page.locator('.ride-result').innerText(), /Both cost the same/)
    await link('Explore').click()
    for (const [term, url] of [
      ['car service', 'quick/vehicle/2'],
      ['phone basics', 'lesson/phone/1'],
      ['attach my CV', 'quick/phone/3'],
      ['घर की सफाई कैसे करें?', 'lesson/chores/1'],
      ['how to check shop profit', 'quick/shop/2'],
    ]) {
      await mainSearch.fill(term)
      await mainSearch.press('Enter')
      await wait('.start-result')
      assert.equal(await page.locator('.start-result').getAttribute('href'), '#/' + url)
      await button('Clear search').click()
    }
    await page.locator('a[href="#/path/phone"]').click()
    await link('Start course').waitFor()
    assert.equal(await page.locator('.path-line.disabled small').count(), 2)
    await link('Quick Learn').click()
    await button('Next card').click()
    await link('Explore').click()
    await page.reload()
    await page.locator('.resume').click()
    assert.ok(page.url().endsWith('#/quick/phone/1'))
    assert.match(await page.locator('.quick-card').innerText(), /2 \/ 3/)
    await link('Explore').click()
    console.log('Course areas, hands-on practice, precise search and flashcard resume passed')
    await popular.getByRole('button', { name: 'Journaling' }).click()
    await wait('.answer-text')
    assert.equal(await mainSearch.inputValue(), 'Journaling')
    await button('Clear search').click()
    await title.waitFor()
    await activity('Plan my month').click()
    await page.getByText('Remaining ₹6,000').waitFor()
    const daily = page.locator('.plan-amount')
    const repair = page.locator('.repair')
    assert.equal(await daily.innerText(), '₹200')
    await audit('Planner')
    await button('Yes').click()
    await wait('.plan-feedback strong')
    assert.match(await page.locator('.plan-feedback').innerText(), /Correct!/)
    const recall = page.locator('.plan-feedback')
    assert.match(await recall.innerText(), /Before spending · Remaining ₹6,000/)
    assert.match(await recall.innerText(), /After spending · Remaining ₹1,500/)
    await repair.click()
    assert.equal(await daily.innerText(), '₹100')
    assert.equal(await page.locator('.plan-feedback strong').count(), 0)
    await button('Yes').click()
    assert.match(await page.locator('.plan-feedback').innerText(), /Try another answer/)
    await button('No').click()
    assert.match(await page.locator('.plan-feedback').innerText(), /Correct!/)
    assert.match(await recall.innerText(), /Before spending · Remaining ₹3,000/)
    assert.match(await recall.innerText(), /After spending · Shortfall ₹1,500/)
    await audit('After a surprise bill')
    assert.equal(await page.locator('.plan-next').getAttribute('href'), '#/path/investing')
    const cash = page.getByLabel('Money available now')
    await cash.fill('२५,१२३')
    await page.getByText('Shortfall ₹1,877').waitFor()
    assert.equal(await daily.innerText(), '₹0')
    assert.equal(await page.locator('.plan-next').getAttribute('href'), '#/path/budget')
    await button('No').click()
    assert.match(await recall.innerText(), /Before spending · Shortfall ₹1,877/)
    assert.match(await recall.innerText(), /After spending · Shortfall ₹6,377/)
    const [download] = await Promise.all([page.waitForEvent('download'), link('Download plan').click()])
    assert.equal(download.suggestedFilename(), 'payday.txt')
    const plan = require('node:fs').readFileSync(await download.path(), 'utf8')
    assert.ok(plan.includes('₹25,123') && plan.includes('Phone repair') && plan.includes('Shortfall  ₹1,877'))
    await cash.fill('28000.25')
    await page.getByLabel('Days until payday').fill('0')
    assert.equal(await page.locator('.plan-error').count(), 2)
    assert.equal(await page.locator('a[download]').count(), 0)
    assert.equal(await daily.count(), 0)
    await audit('Invalid inputs')
    await button('Reset example').click()
    assert.equal(await daily.innerText(), '₹200')
    await cash.fill('44678')
    for (const language of ['hi', 'en']) {
      await page.locator('.language-button').click()
      await page.locator('.languages b[lang="' + language + '"]').click()
      await page.locator('.payday-page[lang="' + language + '"]').waitFor()
      assert.equal(await page.locator('#figure-0').inputValue(), '44678')
      assert.equal(await daily.innerText(), '₹689')
    }
    // All arithmetic, active recall and download preparation work after a disconnection.
    await page.context().setOffline(true)
    await repair.click()
    assert.equal(await daily.innerText(), '₹589')
    await button('Yes').click()
    assert.match(await page.locator('.plan-feedback').innerText(), /Correct!/)
    await page.context().setOffline(false)
    await link('Explore courses').click()
    await activity('Plan my month').click()
    assert.equal(await cash.inputValue(), '30000')
    assert.ok(
      await page.evaluate(
        () => ![JSON.stringify(localStorage), JSON.stringify(sessionStorage)].join().includes('44678'),
      ),
    )
    await link('Explore').click()
    const field = page.getByRole('searchbox')
    await field.click()
    await page.keyboard.type('salary')
    assert.equal(await page.locator('.course-filters').count(), 0)
    assert.equal(await field.inputValue(), 'salary')
    assert.match(await cards.first().innerText(), /simple budget/)
    await field.press('Enter')
    await link('Payday planner').waitFor()
    await button('Clear search').click()
    assert.equal(await mainSearch.inputValue(), '')
    assert.ok(await mainSearch.evaluate((el) => el === document.activeElement))
    await link('All lessons').click()
    await wait('.time-choices')
    assert.equal(await cards.count(), 20)
    await audit('Explore')
    await button('Money').click()
    assert.equal(await cards.count(), 3)
    await button('All topics').click()
    await page.getByLabel('Lesson duration').selectOption('2')
    assert.equal(await cards.count(), 4)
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
    await wait('.feedback.hint')
    assert.equal(await page.locator('.wrong').count(), 1)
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
    await page.locator('a[href="#/record/journal"]').click()
    await wait('.record-paper')
    assert.equal(await page.locator('.record-paper li').count(), 3)
    await audit('Learning record')
    await page.emulateMedia({ media: 'print' })
    assert.ok(await page.locator('.record-paper').isVisible())
    assert.ok(await page.locator('.learning-record .actions').isHidden())
    await page.emulateMedia({ media: 'screen' })
    await page.locator('.learning-record .back').click()
    await wait('.stats')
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
      if (text.startsWith('I walked')) {
        await page
          .getByText(/2 \/ 3/)
          .first()
          .waitFor()
        await page.reload()
        await page
          .getByText(/2 \/ 3/)
          .first()
          .waitFor()
      }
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
    const travel = page.getByLabel('Travel', { exact: true })
    await travel.fill('1,500')
    await page.getByText('Spent 1547.00', { exact: true }).waitFor()
    await page.getByText('Over budget by 1447.00', { exact: true }).waitFor()
    await travel.fill('₹ २५.०५')
    await page.getByText('Remaining 27.95', { exact: true }).waitFor()
    for (const invalid of ['1e2', '1.005', '12,34']) {
      await travel.fill(invalid)
      await wait('.log .error')
      assert.equal(await travel.getAttribute('aria-invalid'), 'true')
    }
    await page.getByLabel('Travel', { exact: true }).fill('-4')
    await wait('.error')
    await link('Explore').click()
    await wait('.cards')
    await audit('Mobile Explore')
    await page.emulateMedia({ colorScheme: 'dark', reducedMotion: 'reduce' })
    for (const route of [
      '',
      'learning',
      'payday',
      'path/vehicle',
      'lab/phone',
      'lab/commute',
      'lab/chores',
      'record/journal',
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
          payday: '.plan-output',
          'path/vehicle': '.overview-head',
          'lab/phone': '.phone-lab',
          'lab/commute': '.ride-page',
          'lab/chores': '.chores-lab',
          'record/journal': '.record-paper',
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

    // Keep new flows in the same accessibility and JavaScript error audit.
    await page.emulateMedia({ colorScheme: 'light' })
    await page.setViewportSize({ width: 390, height: 840 })
    await page.goto(base)
    await wait('.course-filters')
    await page.locator('.sign-in').click()
    await audit('Sign in')
    const signIn = async (fresh = false, number = '9999999999') => {
      await page.locator('#username').fill('Aditi')
      await page.locator('#phone').fill(number)
      if (fresh) await button('New here? Create a profile').click()
      await page.locator('.sheet [type=submit]').click()
    }
    await signIn(false, '123456')
    await wait('dialog .error')
    await signIn(true)
    await wait('.setup-progress')
    await audit('Interests')
    await page.locator('dialog').getByText('Money', { exact: true }).click()
    await button('Manage money').click()
    await button('Continue').click()
    await page.locator('dialog .time-choices button').nth(3).click()
    await button('Watch').click()
    await button('Show my plan').click()
    await wait('.recommend')
    assert.match(await page.locator('.recommend').innerText(), /Build a simple budget/)
    assert.equal(await page.locator('.resume').count(), 0, 'Guest progress should be isolated')
    await page.locator('.recommend a').click()
    await wait('.overview-head')
    await audit('Path')
    await link('Quick Learn').click()
    await wait('.quick-card')
    await button('Next card').click()
    await button('Next card').click()
    await link('Check your answer').waitFor()
    await link('Deep Dive').click()
    await wait('.player')
    await page.waitForFunction(() => document.querySelector('video')?.duration === 40)
    await page.locator('video').evaluate((v) => {
      v.currentTime = 17
    })
    await page.locator('.video-caption').getByText('You have 100', { exact: false }).waitFor()
    await page.locator('.lab-link').click()
    await page.getByText('Remaining ₹4,000').waitFor()
    const housing = page.getByLabel('Housing and utilities', { exact: true })
    await housing.fill('१,००,०००')
    await page.getByText('Shortfall ₹81,000').waitFor()
    await housing.fill('१५,०००.५०')
    await wait('.balance .error')
    assert.equal(await housing.getAttribute('aria-invalid'), 'true')
    await housing.fill('15,000')
    await page.getByText('Remaining ₹4,000').waitFor()
    await page.getByLabel('Personal expenses', { exact: true }).fill('15000')
    await page.getByText('Shortfall ₹5,000').waitFor()
    await audit('Budget shortfall')
    await page.locator('.flip button').first().click()
    await wait('.flip p')
    await page.locator('.profile').click()
    await button('Sign out').click()
    await wait('.sign-in')
    await wait('.resume')
    await page.locator('.sign-in').click()
    await signIn(false, '9999999998')
    await page.getByText('No matching profile', { exact: false }).waitFor()
    await signIn(false, '+91 99999 99999')
    await wait('.profile')
    await page.goto(base + '#/lab')
    await page.getByText('Shortfall ₹5,000').waitFor()
    await button('Reset example').click()
    await page.getByText('Remaining ₹4,000').waitFor()
    await page.goto(base + '#/lesson/budget/1')
    await page.waitForFunction(() => document.querySelector('video')?.currentTime >= 16)
    await page.reload()
    await page.waitForFunction(() => document.querySelector('video')?.currentTime >= 16)
    assert.ok(
      await page.evaluate(() => !JSON.stringify([localStorage, sessionStorage]).includes('9999999999')),
    )
    await link('Explore').click()
    await wait('.hero')
    assert.equal(await page.locator('header nav a').count(), 3)
    assert.equal(await link('Assistant').count(), 0)
    assert.equal(await page.getByRole('searchbox').count(), 1)
    await input.fill('How does the stock market work?')
    await input.press('Enter')
    await page.locator('.answer-text').getByText('A share is', { exact: false }).waitFor()
    await wait('.external-list')
    assert.equal(await page.locator('.clips button').count(), 3)
    assert.equal(await button('Read more').getAttribute('aria-expanded'), 'false')
    assert.ok((await page.locator('.answer-text').innerText()).length <= 181)
    await button('Watch videos').click()
    assert.equal(await page.evaluate(() => document.activeElement.id), 'video-results')
    assert.equal(await button('Read more').getAttribute('aria-expanded'), 'false')
    await audit('Inline search overview')
    await button('Read more').click()
    await link('Quick Learn').waitFor()
    await link('Deep Dive').waitFor()
    await button('Show an example').click()
    await page.locator('.answer-text').getByText('Ten shares', { exact: false }).waitFor()
    await button('Give me a task').click()
    await page.locator('.answer-text').getByText('Calculate the value', { exact: false }).waitFor()
    assert.equal(await input.inputValue(), 'How does the stock market work?')
    await input.fill('Show an example')
    await input.press('Enter')
    await page.locator('.answer-text').getByText('Ten shares', { exact: false }).waitFor()
    await button('Show less').click()
    await button('Read more').waitFor()
    await page.locator('.clips button').first().click()
    await wait('video')
    await audit('Answer with video')
    // Out-of-library retrieval and a malicious title are tested without the network.
    await page.route('https://en.wikipedia.org/**', (route) =>
      route.fulfill({
        json: route.request().url().includes('/search/title')
          ? { pages: [{ key: 'Astronomy' }] }
          : { title: 'Astronomy', extract: 'Astronomy looks at stars. <script>bad()</script>' },
      }),
    )
    await page.route('https://commons.wikimedia.org/**', (route) =>
      route.fulfill({ json: { query: { pages: { 1: { title: 'File:Stars.webm', index: 1 } } } } }),
    )
    await input.fill('What is astronomy?')
    await button('Search').click()
    await page.locator('.answer-text').getByText('Astronomy looks at stars.', { exact: false }).waitFor()
    assert.equal(await page.locator('.answer script').count(), 0)
    await page.locator('.external-list a').getByText('Stars', { exact: true }).waitFor()
    await input.fill('Tell me more about Python')
    await button('Search').click()
    await page
      .locator('.answer-text')
      .getByText('Python is a programming language', { exact: false })
      .waitFor()
    assert.equal(await page.locator('.answer script').count(), 0)
    await page.locator('.external-list a').nth(2).waitFor()
    assert.equal(await page.locator('.external-list a').count(), 3)
    for (const href of await page
      .locator('.external-list a')
      .evaluateAll((links) => links.map((a) => a.href)))
      assert.match(href, /^https:\/\/www\.youtube\.com\/watch\?v=[a-z0-9_-]{11}$/i)
    assert.equal(await page.locator('.course-result').count(), 2)
    assert.equal(
      await page.locator('.course-result').first().getAttribute('href'),
      'https://cs50.harvard.edu/python/',
    )
    assert.equal(await page.locator('.course-finders a').count(), 2)
    await audit('Recommended videos and courses')
    assert.equal(await page.locator('video').count(), 0)
    await button('Clear search').click()
    await page.locator('.summary').waitFor({ state: 'detached' })
    assert.ok(await input.evaluate((field) => document.activeElement === field))
    await input.fill('JavaScript')
    await input.press('Enter')
    await page.locator('.course-result').getByText('Dynamic scripting with JavaScript').waitFor()
    assert.ok((await page.locator('.external-list').innerText()).includes('JavaScript'))
    assert.ok(!(await page.locator('.course-grid').innerText()).includes('Python'))
    await link('Explore').click()
    await page.locator('.language-button').click()
    await wait('.languages')
    await audit('Languages')
    for (const lang of ['hi', 'mr', 'bn', 'te', 'ta', 'pa', 'gu', 'or', 'as', 'kn', 'ml', 'en']) {
      await page.locator('.languages b[lang="' + lang + '"]').click()
      await page.locator('html[lang="' + lang + '-IN"]').waitFor()
      await page.locator('dialog').waitFor({ state: 'detached' })
      const localPrompt = await input.getAttribute('placeholder')
      const localTitle = await page.locator('.hero-body > h1').innerText()
      assert.equal(localTitle === headline, lang === 'en')
      assert.equal(localPrompt === prompt, lang === 'en')
      assert.notEqual(localTitle, localPrompt)
      for (const width of [320, 375, 768, 1024, 1366]) {
        await page.setViewportSize({ width, height: 815 })
        assert.equal(await popular.locator('button:visible').count(), 4, lang + ' missing topic shortcuts')
        const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
        assert.ok(overflow <= 1, lang + ' overflows by ' + overflow + ' at ' + width)
      }
      if (lang === 'hi') {
        await page.reload()
        await page.locator('html[lang="hi-IN"]').waitFor()
      }
      await page.locator('.workshop[href="#/payday"]').click()
      await wait('.plan-amount')
      await page.locator('.repair').click()
      assert.equal(await page.locator('.plan-amount').innerText(), '₹100')
      await page.setViewportSize({ width: 320, height: 770 })
      assert.ok(
        await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1),
        lang + ' planner overflow',
      )
      await page.locator('.plan-check button').last().click()
      await wait('.plan-feedback strong')
      await page.locator('.brand').click()
      await input.fill(lang === 'hi' ? 'बजट' : 'Budget')
      await input.press('Enter')
      await wait('.answer-text')
      await wait('.quiz-choices button')
      assert.equal(await page.locator('.quiz-choices button').count(), 3)
      assert.equal(await page.locator('.search-quiz input, .search-quiz textarea').count(), 0)
      if (lang !== 'en')
        assert.notEqual(await page.locator('.summary .source b').innerText(), 'Quick challenge')
      await page.locator('.quiz-choices button').first().click()
      await wait('.quiz-feedback')
      if (lang === 'hi') assert.match(await page.locator('.answer-text').innerText(), /[\u0900-\u097f]/)
      for (const width of [375, 320]) {
        await page.setViewportSize({ width, height: 815 })
        const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)
        assert.ok(overflow <= 1, lang + ' search overflows by ' + overflow + ' at ' + width)
      }
      if (lang === 'hi') {
        await input.fill('Python')
        await input.press('Enter')
        await page.locator('.external-list a').first().getByText('Python for beginners in Hindi').waitFor()
      }
      await page.locator('.brand').click()
      await page.locator('.summary').waitFor({ state: 'detached' })
      if (lang !== 'en') await page.locator('.language-button').click()
    }
    console.log(
      'Profiles, preferences, guided finance, video seeking, multilingual layout and inline search passed',
    )

    const connected = await newPage()
    const mock = 'https://assistant.example/ask'
    await connected.route(base, async (route) => {
      const response = await route.fetch()
      const html = (await response.text()).replace(
        /name="assistant-url" content="[^"]*"/,
        'name="assistant-url" content="' + mock + '"',
      )
      await route.fulfill({ response, body: html })
    })
    let payload
    let requests = 0
    await connected.route(mock, async (route) => {
      if (route.request().method() === 'OPTIONS')
        return route.fulfill({
          status: 204,
          headers: {
            'Access-Control-Allow-Origin': '*',
            'Access-Control-Allow-Methods': 'POST',
            'Access-Control-Allow-Headers': 'Content-Type',
          },
        })
      requests++
      payload = route.request().postDataJSON()
      return route.fulfill({
        json: {
          answer:
            payload.question === 'My answer is 350'
              ? 'Correct, the sum is 350.'
              : 'A simulated model explanation',
          next: payload.previous ? 'Follow-up exercise' : 'An example exercise',
          challenge: {
            question: 'Your trip costs ₹25 each way. What do five round trips cost?',
            correct: '₹250',
            distractors: ['₹125', '₹500'],
            hint: 'Count both journeys each day.',
            why: 'Ten rides at ₹25 each cost ₹250.',
          },
          code: payload.question === 'My answer is 350' ? 'amounts = [150, 200]\nprint(sum(amounts))' : '',
          videoQuery: 'budget lessons',
          courseQuery: 'budget planning basics',
        },
      })
    })
    await connected.goto(base + '#/assistant')
    await connected.waitForURL('**/#/')
    await connected.getByRole('searchbox').fill('Budget')
    await connected.getByRole('searchbox').press('Enter')
    await connected.getByText('A simulated model explanation').waitFor()
    assert.equal(await connected.locator('.summary .source small').innerText(), 'Gemini 3.5 Flash Lite')
    assert.equal(payload.path, 'budget')
    assert.deepEqual(Object.keys(payload).sort(), [
      'language',
      'lesson',
      'level',
      'minutes',
      'path',
      'previous',
      'question',
      'subject',
    ])
    assert.equal(await connected.locator('.clips button').count(), 3)
    const quiz = connected.locator('.search-quiz')
    const option = (name) => quiz.getByRole('button', { name, exact: true })
    assert.match(await quiz.locator('h2').innerText(), /round trips/)
    assert.equal(await quiz.getByRole('button').count(), 3)
    assert.equal(await connected.locator('.summary input:visible').count(), 0)
    assert.equal(await quiz.locator('.quiz-feedback').count(), 0)
    await connected.setViewportSize({ width: 320, height: 568 })
    await option('₹125').click()
    await quiz.getByText('Count both journeys each day.', { exact: false }).waitFor()
    await connected.waitForFunction(() => {
      const feedback = document.querySelector('.quiz-feedback').getBoundingClientRect()
      const nav = document.querySelector('header nav').getBoundingClientRect()
      return feedback.top >= 0 && feedback.bottom <= nav.top + 1
    })
    assert.equal(await option('₹125').getAttribute('aria-pressed'), 'true')
    const position = await option('₹250').locator('.quiz-letter').innerText()
    await option('₹250').press('Enter')
    await quiz.getByText('Ten rides at ₹25 each cost ₹250.', { exact: false }).waitFor()
    assert.equal(await option('₹500').isDisabled(), true)
    await option('Practice again').click()
    assert.notEqual(await option('₹250').locator('.quiz-letter').innerText(), position)
    assert.equal(await quiz.locator('.quiz-feedback').count(), 0)
    await option('₹250').click()
    assert.equal(requests, 1)
    await connected.setViewportSize({ width: 1280, height: 800 })
    assert.equal(await connected.getByText('An example exercise').count(), 0)
    await connected.getByRole('button', { name: 'Read more', exact: true }).click()
    assert.equal(await connected.getByText('An example exercise').count(), 0)
    assert.equal(await connected.locator('.summary input:visible').count(), 0)
    await connected.getByRole('button', { name: 'Give me a task' }).click()
    await connected.getByText('Follow-up exercise').waitFor()
    assert.equal(await quiz.count(), 0)
    assert.equal(payload.previous, 'Budget')
    assert.equal(payload.question, 'Give me a task')
    assert.equal(payload.context.length, 1)
    assert.ok(payload.context[0].answer.includes('An example exercise'))
    assert.equal(
      new URL(await connected.locator('.course-finders a').first().getAttribute('href')).searchParams.get(
        'query',
      ),
      'budget planning basics',
    )
    assert.equal(
      new URL(await connected.locator('.more-videos').getAttribute('href')).searchParams.get('search_query'),
      'budget lessons',
    )
    const follow = connected.getByRole('textbox', { name: 'Ask another question' })
    await follow.fill('My answer is 350')
    await follow.press('Enter')
    await connected.getByText('Correct, the sum is 350.').waitFor()
    assert.equal(payload.previous, 'Budget')
    assert.equal(payload.context.length, 2)
    assert.equal(
      await connected.locator('.sample code').textContent(),
      'amounts = [150, 200]\nprint(sum(amounts))',
    )
    assert.ok(payload.context[1].answer.includes('Follow-up exercise'))
    await connected.locator('details.history summary').click()
    assert.equal(await connected.locator('details.history > div').count(), 2)
    assert.ok(
      await connected.evaluate(
        () => !JSON.stringify([localStorage, sessionStorage]).includes('My answer is 350'),
      ),
    )
    let pending
    const received = new Promise((resolve) => {
      pending = resolve
    })
    let release
    const barrier = new Promise((resolve) => {
      release = resolve
    })
    await connected.route(mock, async (route) => {
      if (route.request().method() === 'OPTIONS') return route.fallback()
      pending(route.request().postDataJSON())
      await barrier
      await route.abort()
    })
    await connected.getByRole('searchbox').fill('Stock market')
    await connected.getByRole('searchbox').press('Enter')
    const fresh = await received
    assert.equal(fresh.previous, '')
    assert.ok(!fresh.context)
    assert.equal(await connected.locator('details.history').count(), 0)
    await connected.getByRole('button', { name: 'Watch videos' }).click()
    await connected.locator('.clips button').first().click()
    await connected.locator('video').waitFor()
    release()
    await connected.getByText('AI is unavailable.', { exact: false }).waitFor()
    assert.match(await connected.locator('.answer-text').innerText(), /ownership stake/)
    assert.equal(await quiz.locator('.quiz-choices button').count(), 3)
    assert.doesNotMatch(await quiz.innerText(), /round trips/)
    console.log('Model handoff, request fields and network fallback passed')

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
