import assert from 'node:assert/strict'
import worker from '../worker/assistant.mjs'
import { DatabaseSync } from 'node:sqlite'
import { readFileSync } from 'node:fs'

const origin = 'https://meherpraveen.github.io'
const env = {
  ALLOWED_ORIGIN: origin,
  OPENROUTER_API_KEY: 'fixture-only',
  LIMITER: { limit: async () => ({ success: true }) },
}
const body = {
  question: 'What is a budget?',
  previous: '',
  language: 'hi',
  level: 'New to this',
  minutes: 5,
  lesson: 'Build a simple budget',
  phone: 'should never be passed',
  model: 'untrusted',
}
const ask = (input = body, options = {}, overrides = {}) =>
  worker.fetch(
    new Request('https://assistant.example/ask', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Origin: origin },
      body: JSON.stringify(input),
      ...options,
    }),
    { ...env, ...overrides },
  )
const original = globalThis.fetch
try {
  let called = 0,
    last,
    schema
  const challenge = {
    question: '₹100 में से ₹35 खर्च किए। कितने बचे?',
    correct: '₹65',
    distractors: ['₹35', '₹135'],
    hint: 'खर्च की रकम घटाएँ।',
    why: '₹100 में से ₹35 घटाने पर ₹65 बचते हैं।',
  }
  const reply = {
    answer: 'बजट एक योजना है।',
    code: '',
    next: 'खर्च लिखें।',
    videoQuery: 'बजट कैसे बनाएं',
    courseQuery: 'personal budgeting',
  }
  globalThis.fetch = async (url, options) => {
    ++called
    assert.equal(url, 'https://openrouter.ai/api/v1/chat/completions')
    assert.equal(options.headers.Authorization, 'Bearer fixture-only')
    const payload = JSON.parse(options.body)
    schema = payload.response_format.json_schema.schema
    last = JSON.parse(payload.messages[1].content)
    assert.equal(payload.model, 'google/gemini-3.5-flash-lite')
    assert.match(payload.messages[0].content, /Hindi/)
    assert.doesNotMatch(JSON.stringify(last), /should never|untrusted/)
    const content = JSON.stringify({ ...reply, challenge: { ...challenge, extra: 'discard' }, extra: 'unsafe' })
    return Response.json({ choices: [{ message: { content } }] })
  }
  assert.equal((await ask(body, { headers: { Origin: 'https://example.com' } })).status, 403)
  assert.equal((await ask(body, { method: 'OPTIONS', body: undefined })).status, 204)
  assert.equal((await ask({ ...body, language: 'xx' })).status, 400)
  assert.equal((await ask({ ...body, question: 'x'.repeat(5000) })).status, 400)
  assert.equal((await ask(body, {}, { OPENROUTER_API_KEY: '' })).status, 503)
  assert.equal((await ask(body, {}, { LIMITER: { limit: async () => ({ success: false }) } })).status, 429)
  assert.equal(called, 0)
  const result = await ask()
  assert.equal(result.status, 200)
  assert.deepEqual(await result.json(), { ...reply, challenge })
  assert.ok(schema.required.includes('challenge'))
  assert.equal(schema.properties.challenge.properties.distractors.maxItems, 2)
  assert.equal(called, 1)
  const follow = {
    ...body,
    previous: 'Budget',
    question: 'Is 350 correct?',
    context: [{ question: 'Give me a task', answer: 'Add ₹150 and ₹200.', private: 'discard' }],
  }
  assert.deepEqual(await (await ask(follow)).json(), reply)
  assert.ok(!schema.required.includes('challenge'))
  assert.deepEqual(last.recent, [{ question: 'Give me a task', answer: 'Add ₹150 and ₹200.' }])
  assert.equal((await ask({ ...body, context: Array(3).fill(follow.context[0]) })).status, 400)
  assert.equal((await ask({ ...body, question: '90000 00000 and me@example.com' })).status, 200)
  assert.equal(last.question, '[phone] and [email]')
  const sqlite = new DatabaseSync(':memory:')
  sqlite.exec(readFileSync(new URL('../worker/limits.sql', import.meta.url), 'utf8'))
  const DB = {
    prepare: (sql) => ({
      bind: (...args) => ({
        first: () => sqlite.prepare(sql).get(...args),
        run: () => sqlite.prepare(sql).run(...args),
      }),
    }),
  }
  const now = Date.now
  try {
    let clock = Date.UTC(2026, 0, 1)
    Date.now = () => clock
    const attempt = () => ask(body, {}, { DB, LIMITER: null })
    for (let i = 0; i < 8; i++) assert.equal((await attempt()).status, 200)
    assert.equal((await attempt()).status, 429)
    clock += 60000
    assert.equal((await attempt()).status, 200)
    sqlite.exec("UPDATE limits SET hits=240 WHERE bucket LIKE 'd:%'")
    assert.equal((await attempt()).status, 429)
    clock += 86400000
    assert.equal((await attempt()).status, 200)
    assert.equal(sqlite.prepare('SELECT COUNT(*) AS count FROM limits').get().count, 2)
  } finally {
    Date.now = now
    sqlite.close()
  }
  globalThis.fetch = async () =>
    Response.json({
      choices: [
        {
          message: {
            content: JSON.stringify({
              ...reply,
              codeLines: ['for amount in [50, 20]:', '    print(amount)'],
            }),
          },
        },
      ],
    })
  assert.equal((await (await ask()).json()).code, 'for amount in [50, 20]:\n    print(amount)')
  for (const invalid of [
    null,
    { ...challenge, distractors: ['₹65 ', '₹35'] },
    { ...challenge, distractors: ['₹55'] },
    { ...challenge, question: ' ' },
    { ...challenge, why: 'x'.repeat(351) },
    { ...challenge, hint: 'https://example.org/' },
  ]) {
    globalThis.fetch = async () => Response.json({
      choices: [{ message: { content: JSON.stringify({ ...reply, challenge: invalid }) } }],
    })
    assert.deepEqual(await (await ask()).json(), reply)
  }
  globalThis.fetch = async () => Response.json({ choices: [] })
  assert.equal((await ask()).status, 502)
  console.log('OpenRouter proxy contract, request limits, fallback and origin checks passed')
} finally {
  globalThis.fetch = original
}
