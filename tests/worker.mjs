import assert from 'node:assert/strict'
import worker from '../worker/assistant.mjs'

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
  let called = 0
  const reply = { answer: 'बजट एक योजना है।', next: 'खर्च लिखें।', videoQuery: 'बजट कैसे बनाएं' }
  globalThis.fetch = async (url, options) => {
    ++called
    assert.equal(url, 'https://openrouter.ai/api/v1/chat/completions')
    assert.equal(options.headers.Authorization, 'Bearer fixture-only')
    const payload = JSON.parse(options.body)
    assert.equal(payload.model, 'meta/muse-spark-1.3-contributor')
    assert.match(payload.messages[0].content, /Hindi/)
    assert.doesNotMatch(options.body, /should never|untrusted/)
    return Response.json({
      choices: [{ message: { content: JSON.stringify({ ...reply, extra: 'unsafe' }) } }],
    })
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
  assert.deepEqual(await result.json(), reply)
  assert.equal(called, 1)
  globalThis.fetch = async () => Response.json({ choices: [] })
  assert.equal((await ask()).status, 502)
  console.log('OpenRouter proxy contract, request limits, fallback and origin checks passed')
} finally {
  globalThis.fetch = original
}
