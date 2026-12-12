// Local static server. Byte ranges are needed to resume a video on reload.
const { createServer } = require('node:http')
const fs = require('node:fs')
const path = require('node:path')
const dist = path.resolve(__dirname, '../dist')
const types = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.css': 'text/css',
  '.svg': 'image/svg+xml',
  '.wasm': 'application/wasm',
  '.woff2': 'font/woff2',
  '.webp': 'image/webp',
  '.mp4': 'video/mp4',
  '.json': 'application/json',
}
function serve(prefix = '/') {
  return createServer((req, res) => {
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
    const range = req.headers.range?.match(/^bytes=(\d+)-(\d*)$/)
    const size = fs.statSync(file).size
    res.setHeader('Accept-Ranges', 'bytes')
    if (range) {
      const start = Number(range[1])
      const end = range[2] ? Math.min(Number(range[2]), size - 1) : size - 1
      if (start > end) return res.writeHead(416).end()
      res.writeHead(206, {
        'Content-Range': 'bytes ' + start + '-' + end + '/' + size,
        'Content-Length': end - start + 1,
      })
      return fs.createReadStream(file, { start, end }).pipe(res)
    }
    res.setHeader('Content-Length', size)
    fs.createReadStream(file).pipe(res)
  })
}
module.exports = serve
if (require.main === module) {
  const port = Number(process.env.PORT || 3000)
  serve().listen(port, '127.0.0.1', () => console.log('Serving dist at http://127.0.0.1:' + port + '/'))
}
