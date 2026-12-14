// Rebuild the silent, captioned mini-lessons. Only needed after changing
// the lesson copy. Requires ffmpeg (libx264), Playwright and the Rust host.
const { chromium } = require('playwright')
const { execFileSync } = require('node:child_process')
const { mkdtempSync, rmSync, mkdirSync } = require('node:fs')
const { tmpdir } = require('node:os')
const { pathToFileURL } = require('node:url')
const path = require('node:path')
const paths = JSON.parse(execFileSync('cargo', ['run', '--quiet', '--locked', '--example', 'catalog']))
const selected = new Set(process.argv.slice(2))
const tmp = mkdtempSync(path.join(tmpdir(), 'learning-film-'))
const out = path.resolve('static/watch')
mkdirSync(out, { recursive: true })
async function render() {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM_PATH })
  try {
    const page = await browser.newPage({ viewport: { width: 960, height: 540 } })
    await page.goto(pathToFileURL(path.resolve('static/index.html')).href)
    await page.setContent(`<!doctype html><meta charset="utf-8"><base href="./images/"><style>
      @font-face{font-family:Jakarta;src:url(../fonts/jakarta.woff2)}
      @font-face{font-family:Fraunces;src:url(../fonts/fraunces.woff2)}
      *{box-sizing:border-box}body{margin:0; color:#112f29;font:650 25px Jakarta}
      main{height:540px;padding:35px 55px;display:grid;grid-template-rows:55px 1fr 14px;gap:16px}
      header{display:flex;align-items:center;gap:13px;letter-spacing:-.7px}
      header img{width:44px} b{margin-left:auto;color:#07684f;letter-spacing:1px;font-size:22px}
      article{display:flex;gap:32px;align-items:center}
      section{flex:1} h1{font:600 56px/1.06 Fraunces;letter-spacing:-2px;margin:0 0 26px}
      p{font:590 40px/1.35 Jakarta;margin:0;white-space:pre-line;overflow-wrap:anywhere;letter-spacing:-.55px}
      article img{width:395px;height:317px;border-radius:48% 48% 22px 22px;object-fit:cover}
      footer{display:flex;gap:10px} i{flex:1;background:#1431271c;border-radius:12px}
    </style><main><header><img src="mark.svg" alt="">Khan Academy for Adults<b></b></header>
    <article><section><h1></h1><p></p></section><img alt=""></article><footer></footer></main>`)
    for (const subject of paths) {
      if (selected.size && !selected.has(subject.slug)) continue
      for (const [index, lesson] of subject.lessons.entries()) {
        const scenes = [
          ['QUICK LEARN', lesson.title, lesson.outcome, '#e1f6eb'],
          ['THE IDEA', '', lesson.explanation, '#f5f8f0'],
          ['WORKED EXAMPLE', '', lesson.example, '#fff2cd'],
          ['YOUR TURN', '', lesson.task, '#e6edfd'],
          ['QUICK RECALL', '', lesson.question, '#def5ed'],
        ]
        for (const [i, scene] of scenes.entries()) {
          await page.evaluate(
            async ([i, slug, [title, h, p, color]]) => {
              const get = (selector) => document.querySelector(selector)
              get('main').style.background = color
              get('b').textContent = title
              get('h1').textContent = h
              get('h1').style.display = h ? 'block' : 'none'
              get('p').textContent = p
              const art = get('article img')
              art.style.display = i === 0 ? 'block' : 'none'
              art.src = slug + '.webp'
              get('footer').replaceChildren(
                ...Array.from({ length: 5 }, (_, n) => {
                  const part = document.createElement('i')
                  if (n <= i) part.style.background = '#118161'
                  return part
                }),
              )
              await art.decode()
              await document.fonts.ready
              for (let size = i === 0 ? 29 : 41; size >= 18; size--) {
                get('p').style.fontSize = size + 'px'
                get('h1').style.fontSize = size * (i === 0 ? 1.68 : 1.22) + 'px'
                if (get('section').offsetHeight < 345) break
              }
              if (get('section').offsetHeight > 350) throw Error('Overflow in ' + slug)
            },
            [i, subject.slug, scene],
          )
          await page.screenshot({ path: path.join(tmp, i + '.png') })
        }
        // Five eight-second scenes. The visual information is also presented
        // as accessible text in the player and in the corresponding lesson.
        execFileSync('ffmpeg', [
          '-v',
          'error',
          '-y',
          '-framerate',
          '1/8',
          '-i',
          path.join(tmp, '%d.png'),
          '-vf',
          'fps=4',
          '-c:v',
          'libx264',
          '-threads',
          '2',
          '-preset',
          'veryfast',
          '-crf',
          '24',
          '-pix_fmt',
          'yuv420p',
          '-movflags',
          '+faststart',
          path.join(out, subject.slug + '-' + (index + 1) + '.mp4'),
        ])
      }
      console.log(subject.slug)
    }
  } finally {
    await browser.close()
    rmSync(tmp, { recursive: true, force: true })
  }
}
render().catch((error) => {
  console.error(error)
  process.exitCode = 1
})
