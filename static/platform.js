// Browser APIs used by the Rust client. No login, phone number, learner data or
// API key is sent to the host. Each tab has its own optional device session.
const base = 'adult-learning:' + location.pathname.replace(/(index\.html)?\/?$/, '').replace(/\/$/, '')
const session = base + ':session'
const langKey = base + ':language'
const encode = (s) => new TextEncoder().encode(s)
const unpack = (data) => new TextDecoder().decode(data)
const langs = ['en', 'hi', 'te', 'ta', 'bn', 'mr', 'kn', 'gu', 'ml', 'pa', 'or', 'as']
let lang = 'en',
  words = {},
  current = null,
  cache = null,
  opening
let pending = Promise.resolve()
const version = new URL(import.meta.url).search

function database() {
  if (!opening)
    opening = new Promise((resolve, reject) => {
      const request = indexedDB.open(base + ':learners', 1)
      request.onupgradeneeded = () => request.result.createObjectStore('profiles')
      request.onsuccess = () => resolve(request.result)
      request.onerror = request.onblocked = () => reject(new Error('Database unavailable'))
    })
  return opening
}

async function record(id, mode, value) {
  const db = await database()
  return new Promise((resolve, reject) => {
    const tx = db.transaction('profiles', mode === 'get' ? 'readonly' : 'readwrite')
    const store = tx.objectStore('profiles')
    const request = mode === 'get' ? store.get(id) : store[mode](value, id)
    tx.oncomplete = () => resolve(request.result)
    tx.onabort = () => reject(tx.error)
  })
}

async function credentials(name, phone) {
  const user = name.trim().normalize('NFKC').toLowerCase()
  const number = phone.replace(/[\s()-]/g, '').replace(/^(\+?91|0)(?=[6-9]\d{9}$)/, '')
  if (!/^[6-9]\d{9}$/.test(number) || !/^[\p{L}\p{N}][\p{L}\p{M}\p{N} ._-]{1,31}$/u.test(user))
    throw new Error('invalid')
  const material = await crypto.subtle.importKey('raw', encode(number + '\n' + user), 'PBKDF2', false, [
    'deriveBits',
  ])
  const bytes = new Uint8Array(
    await crypto.subtle.deriveBits(
      {
        name: 'PBKDF2',
        hash: 'SHA-256',
        iterations: 600000,
        salt: encode(location.origin + base + ':device-v1'),
      },
      material,
      512,
    ),
  )
  return { id: btoa(String.fromCharCode(...bytes.slice(0, 32))), secret: Array.from(bytes.slice(32)) }
}

async function unlock(credentials) {
  const key = await crypto.subtle.importKey('raw', new Uint8Array(credentials.secret), 'AES-GCM', false, [
    'encrypt',
    'decrypt',
  ])
  const data = await record(credentials.id, 'get')
  const user = data && unpack(await crypto.subtle.decrypt({ name: 'AES-GCM', iv: data.iv }, key, data.box))
  if (user) JSON.parse(user)
  return { id: credentials.id, key, user }
}

async function encrypt(account, data, mode) {
  const iv = crypto.getRandomValues(new Uint8Array(12))
  const box = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, account.key, encode(data))
  await record(account.id, mode, { iv, box })
}

function save(data) {
  const account = current
  if (!account) return false
  cache = data
  // Serialize writes so that slow encryption can't overwrite a newer answer.
  pending = pending
    .then(() => encrypt(account, data, 'put'))
    .catch(() => {
      if (current === account) window.dispatchEvent(new Event('profile-save-failed'))
    })
  return true
}

async function language(code) {
  if (!langs.includes(code)) throw new Error('Invalid language')
  const next = code === 'en' ? {} : await fetch('./i18n/' + code + '.json' + version).then((r) => r.json())
  if (code !== 'en' && !next['Money']) throw new Error('Language pack unavailable')
  words = next
  lang = code
  document.documentElement.lang = code === 'en' ? 'en-IN' : code + '-IN'
  try {
    localStorage.setItem(langKey, code)
  } catch {
    /* Private browsing */
  }
}

async function login(name, phone, create) {
  try {
    const details = await credentials(name, phone)
    const account = await unlock(details)
    if (!account.user && !create) return 'missing'
    if (account.user && create) return 'exists'
    if (create) {
      account.user = JSON.stringify({ name: name.trim(), language: lang })
      await encrypt(account, account.user, 'add')
    }
    const preferred = JSON.parse(account.user).language
    if (preferred && preferred !== lang) await language(preferred).catch(() => {})
    sessionStorage.setItem(session, JSON.stringify(details))
    current = account
    cache = account.user
    return 'ok'
  } catch (err) {
    return err.message === 'invalid' ? 'invalid' : 'failed'
  }
}

async function logout() {
  await pending
  sessionStorage.removeItem(session)
  current = cache = null
  location.replace('#/')
  location.reload()
}

export async function init() {
  let code
  try {
    code = localStorage.getItem(langKey)
  } catch {}
  try {
    const raw = sessionStorage.getItem(session)
    if (raw) {
      const account = await unlock(JSON.parse(raw))
      if (account.user) {
        cache = account.user
        current = account
        code = JSON.parse(cache).language || code
      }
    }
  } catch {
    try {
      sessionStorage.removeItem(session)
    } catch {}
  }
  await language(code || 'en').catch(() => language('en'))
  window.academy = {
    t: (s) => (Object.hasOwn(words, s) ? words[s] : s),
    locale: () => lang,
    language,
    login,
    logout,
    signed: () => !!current,
    read: () => cache,
    save,
    consult,
    findVideos,
    connected: () => !!endpoint,
  }
}
const endpoint = document.querySelector('meta[name="assistant-url"]')?.content || ''

// Locally indexed videos have fixed, checked destinations. The language model
// never supplies a link, embed code or markup to the page.
const curated = [
  ['javascript', 'zOjov-2OZ0E', 'Introduction to programming and computer science', 'freeCodeCamp.org'],
  ['mutual fund|mutual funds|compound interest|compounding', '4j2emMn7UaI', 'Financial literacy', 'izzitEDU'],
  ['data science', 'Gv9_4yMHFhI', 'A gentle introduction to machine learning', 'StatQuest'],
  ['python', 'kqtD5dpn9C8', 'Python for beginners in one hour', 'Programming with Mosh'],
  ['python', 'Z1Yd7upQsXY', 'Python for beginners · Variables', 'CS Dojo'],
  ['python', 'rfscVS0vtbw', 'Learn Python · Full course', 'freeCodeCamp.org'],
  [
    'artificial intelligence|ai|machine learning|neural network|deep learning|chatgpt',
    '2ePf9rue1Ao',
    'What is artificial intelligence?',
    'Dr. Raj Ramesh',
  ],
  [
    'artificial intelligence|ai|machine learning|neural network|deep learning',
    'Gv9_4yMHFhI',
    'A gentle introduction to machine learning',
    'StatQuest',
  ],
  [
    'ai|artificial intelligence|machine learning|neural network|deep learning',
    'aircAruvnKk',
    'What is a neural network?',
    '3Blue1Brown',
  ],
  ['economics|economy|inflation', '3ez10ADR_gM', 'Intro to economics', 'CrashCourse'],
  ['economics|economy|inflation', 'PHe0bXAIuk0', 'How the economic machine works', 'Ray Dalio'],
  ['evolution', 'GhHOjC4oxh8', 'What is evolution?', 'Stated Clearly'],
  ['calculus|derivative|differentiation', 'WUvTyaaNkzM', 'The essence of calculus', '3Blue1Brown'],
  ['calculus|derivative|differentiation', 'rAof9Ld5sOg', 'Taking derivatives', 'Khan Academy'],
  [
    'programming|computer science|coding',
    'zOjov-2OZ0E',
    'Introduction to programming and computer science',
    'freeCodeCamp.org',
  ],
  ['git|github', '8JJ101D3knE', 'Git tutorial for beginners', 'Programming with Mosh'],
  ['node.js|nodejs', 'TlB_eWDSMt4', 'Node.js tutorial for beginners', 'Programming with Mosh'],
  ['investing|stocks|stock market', 'p7HKvqRI_Bo', 'How does the stock market work?', 'TED-Ed'],
  ['budget|investing|financial literacy', '4j2emMn7UaI', 'Financial literacy', 'izzitEDU'],
  ['mindfulness|stress', '8jPQjjsBbIc', 'How to stay calm when you know you’ll be stressed', 'TED'],
  ['habit|habits|journal', 'o7w5r5PfBKo', 'How to enjoy doing hard things', 'FightMediocrity'],
  ['web|html', 'UB1O30fR-EE', 'HTML crash course for beginners', 'Traversy Media'],
  ['web|css', 'yfoY53QXEnI', 'CSS crash course for beginners', 'Traversy Media'],
  [
    'excel|sheets|spreadsheets',
    'rwbho0CgEAE',
    'The beginner’s guide to Excel',
    'Technology for Teachers and Students',
  ],
  ['happiness|wellbeing', '8KkKuTCFvzI', 'What makes a good life?', 'TED'],
  ['study skills|learning techniques', '5MgBikgcWnY', 'The first 20 hours', 'TEDx Talks'],
]

async function json(url, ms, options = {}) {
  const controller = new AbortController()
  const timeout = setTimeout(() => controller.abort(), ms)
  try {
    const response = await fetch(url, {
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      signal: controller.signal,
      ...options,
    })
    if (!response.ok) throw new Error('Lookup unavailable')
    return await response.json()
  } finally {
    clearTimeout(timeout)
  }
}

async function wiki(term, code) {
  const wikiHost = 'https://' + code + '.wikipedia.org'
  const search = await json(
    wikiHost + '/w/rest.php/v1/search/title?limit=3&q=' + encodeURIComponent(term),
    3600,
  )
  const hit =
    search.pages?.find(
      (row) => !row.description?.toLowerCase().includes('disambiguation') && row.description,
    ) || search.pages?.[0]
  if (!hit) throw new Error('No topic')
  const item = await json(wikiHost + '/api/rest_v1/page/summary/' + encodeURIComponent(hit.key), 3500)
  if (!item.extract || item.type === 'disambiguation') throw new Error('Ambiguous topic')
  const text =
    item.extract.length > 850 ? item.extract.slice(0, 850).replace(/\s+\S*$/, '') + '…' : item.extract
  return {
    answer: text,
    source: 'Wikipedia',
    link: wikiHost + '/wiki/' + encodeURIComponent(hit.key),
    title: item.title,
  }
}

async function commons(term) {
  const params = new URLSearchParams({
    action: 'query',
    generator: 'search',
    gsrsearch: term + ' filetype:video',
    gsrnamespace: '6',
    gsrlimit: '5',
    prop: 'videoinfo',
    viprop: 'url',
    format: 'json',
    origin: '*',
  })
  const result = await json('https://commons.wikimedia.org/w/api.php?' + params, 4500)
  return Object.values(result.query?.pages || {})
    .sort((a, b) => a.index - b.index)
    .slice(0, 3)
    .map((page) => ({
      name: page.title
        .replace(/^File:/, '')
        .replace(/\.(webm|ogv|mp4|ogg)$/i, '')
        .replaceAll('_', ' '),
      source: 'Wikimedia Commons',
      url: 'https://commons.wikimedia.org/wiki/' + encodeURIComponent(page.title),
    }))
}

// Short authored starting points for common ambiguous searches. A learner can
// still follow the source link for a longer explanation.
const introductions = [
  [
    'python',
    'Python (programming language)',
    'Python is a programming language used to automate repetitive work, analyse data and build apps. Start with a variable, a name that refers to a value. For example, store a price and a quantity, then multiply them to find the total.',
    'Try changing the quantity. How should the total change?',
  ],
  [
    'artificial intelligence|ai|chatgpt|generative ai',
    'Artificial intelligence',
    'Artificial intelligence is a field of computing that builds systems for tasks such as recognising speech, finding patterns or generating text. A language model predicts text from patterns in training data. It can produce convincing mistakes.',
    'Ask for a summary of a short article you know well. Compare each claim with the original.',
  ],
  [
    'machine learning|ml',
    'Machine learning',
    'Machine learning uses examples to fit a model that makes predictions. For example, a spam filter learns from messages marked as spam or genuine. You test it on messages it has never seen.',
    'What might happen if all the training messages were in one language?',
  ],
  [
    'photosynthesis',
    'Photosynthesis',
    'Plants use light to make sugars from carbon dioxide and water. Chlorophyll absorbs light, and oxygen is released. The sugars store energy and supply material the plant can use to grow.',
    'Think about what would change if a plant received no light for several days.',
  ],
  [
    'economics',
    'Economics',
    'Economics studies how people, businesses and governments make choices with limited resources. Choosing one use for your money often means giving up another. Economists call the best alternative you give up the opportunity cost.',
    'If you use a free evening for a class, which other activity do you give up?',
  ],
  [
    'inflation',
    'Inflation',
    'Inflation is an increase in the general level of prices over time. If a basket of goods cost ₹100 last year and ₹105 this year, its price rose by 5%. The same money now buys less of that basket.',
    'Compare prices for the same quantities over time. One unusually expensive item may be misleading.',
  ],
  [
    'compound interest|compounding',
    'Compound interest',
    'Compound interest is interest calculated on the original amount and previously added interest. At an illustrative annual rate of 10%, ₹1,000 grows to ₹1,100 after one year and ₹1,210 after two years with yearly compounding.',
    'How much of the second year’s interest came from the first year’s gain?',
  ],
  [
    'mutual funds|mutual fund',
    'Mutual fund',
    'A mutual fund pools money from investors to buy assets such as shares or bonds. Each unit represents a portion of that pool. Its value can rise or fall as the assets change in price. Fees reduce returns.',
    'Compare what two different types of funds hold and what risks those assets carry.',
  ],
  [
    'data science',
    'Data science',
    'Data science combines statistics, programming and subject knowledge to answer questions with evidence. A small shop could record sales by day, correct missing entries and compare weekdays before deciding how much stock to order.',
    'Write one question about a shop and list the data you would need to answer it.',
  ],
  [
    'english|spoken english|english speaking',
    'Spoken English',
    'Spoken English gets easier with short repeated conversations. Pick one situation, such as asking for directions. Practise a question aloud, listen to a sample answer and repeat it with one detail changed.',
    'Try asking for the nearest bus stop, then replace the bus stop with a pharmacy.',
  ],
  [
    'calculus',
    'Calculus',
    'Calculus studies change and accumulation. A derivative describes how fast a quantity changes at an instant. An integral adds up many small contributions. Speed and distance are a familiar pair of examples.',
    'Imagine a car travelling at different speeds. Which quantity would you add up over time to find distance?',
  ],
  [
    'javascript',
    'JavaScript',
    'JavaScript is a programming language that makes web pages interactive. A browser can run a small function when someone clicks a button. The function might read two input values and display their sum.',
    'Sketch the inputs, action and result for a simple tip calculator.',
  ],
]

function topic(request) {
  const term =
    request.subject
      .replace(/[?!।]+$/u, '')
      .replace(
        /^(?:please |can you )?(?:how (?:can|do) I |how to |tell me (?:more )?about |teach me |what (?:are|is) |explain |understand |learn |introduce me to )(?:(?:start )?learn(?:ing)? |the basics of |an? |the )?/i,
        '',
      )
      .replace(/ (?:for beginners|in simple terms|basics|tutorial)$/i, '')
      .trim() || request.subject
  const t = window.academy.t
  const intro = introductions.find(([keys, title]) =>
    keys
      .split('|')
      .some((key) => term.toLowerCase() === key || term.toLowerCase() === t(title).toLowerCase()),
  )
  return { term, intro, local: !!request.path && !intro }
}

// Results should be watchable even while the optional model is responding.
async function findVideos(raw) {
  const request = JSON.parse(raw)
  const { term, intro, local } = topic(request)
  const searchTerm = intro?.[1] || term
  const needle =
    ' ' + (term + ' ' + searchTerm + ' ' + request.path).toLowerCase().replace(/[^a-z0-9.]+/g, ' ') + ' '
  const videos = curated
    .filter(([keys]) => keys.split('|').some((k) => needle.includes(' ' + k + ' ')))
    .slice(0, 3)
    .map(([, id, name, source]) => ({ name, source, url: 'https://www.youtube.com/watch?v=' + id }))
  if (local || videos.length) return JSON.stringify(videos)
  return JSON.stringify(await commons(searchTerm).catch(() => []))
}

async function consult(raw) {
  const request = JSON.parse(raw)
  const { term, intro, local } = topic(request)
  const t = window.academy.t
  const answer = async () => {
    if (endpoint) {
      try {
        const result = await json(endpoint, 20000, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: raw,
        })
        if (typeof result.answer === 'string' && result.answer.trim())
          return {
            answer: result.answer.trim().slice(0, 3500),
            source: 'Muse Spark',
            video_query: typeof result.videoQuery === 'string' ? result.videoQuery.slice(0, 140) : '',
            next: typeof result.next === 'string' ? result.next.slice(0, 400) : '',
          }
      } catch {
        /* A failed model is recoverable. */
      }
    }
    if (intro) {
      const [, title, answer, next] = intro
      return { title: t(title), answer: t(answer), next: t(next), source: t('Lesson library') }
    }
    if (!local) {
      const code = /[^\x00-\x7F]/.test(term) ? lang : 'en'
      return wiki(term, code).catch(() => ({}))
    }
    return {}
  }
  const content = await answer()
  return JSON.stringify({
    ...content,
    unavailable: !!endpoint && content.source !== 'Muse Spark',
  })
}
