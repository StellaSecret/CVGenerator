import http from 'node:http'
import fs from 'node:fs'
import path from 'node:path'

const PORT = Number(process.argv[2] ?? 4190)
const DIR = path.resolve(process.argv[3] ?? '.')
const BASE_PATH = (process.argv[4] ?? '').replace(/\/+$/, '')

const CACHE_IMMUTABLE = new Set(['.wasm', '.js', '.css', '.png', '.jpg', '.svg', '.woff2'])
const MIME = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.mjs': 'text/javascript',
  '.css': 'text/css',
  '.json': 'application/json',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.txt': 'text/plain',
}

const server = http.createServer((req, res) => {
  res.on('error', (err) => {
    if (err.code !== 'ECONNRESET' && err.code !== 'EPIPE') console.error(err)
  })

  let pathname
  try {
    pathname = decodeURIComponent(new URL(req.url ?? '/', 'http://localhost').pathname)
  } catch {
    res.writeHead(400).end('Bad Request')
    return
  }

  if (BASE_PATH && pathname.startsWith(BASE_PATH + '/')) {
    pathname = pathname.slice(BASE_PATH.length)
  }

  let filePath = path.resolve(DIR, '.' + pathname)
  if (filePath !== DIR && !filePath.startsWith(DIR + path.sep)) {
    res.writeHead(403).end('Forbidden')
    return
  }

  let stat
  try {
    stat = fs.statSync(filePath)
  } catch {
    stat = null
  }

  if (!stat || stat.isDirectory()) {
    filePath = path.join(DIR, 'index.html')
    try {
      stat = fs.statSync(filePath)
    } catch {
      res.writeHead(404).end('Not Found')
      return
    }
  }

  const ext = path.extname(filePath).toLowerCase()
  const headers = {
    'Content-Type': MIME[ext] ?? 'application/octet-stream',
  }

  const accept = req.headers['accept-encoding'] ?? ''
  if (accept.includes('br') && fs.existsSync(filePath + '.br')) {
    headers['Content-Encoding'] = 'br'
    headers['Content-Length'] = fs.statSync(filePath + '.br').size
    if (CACHE_IMMUTABLE.has(ext)) {
      headers['Cache-Control'] = 'public, max-age=86400, immutable'
    }
    res.writeHead(200, headers)
    if (req.method === 'HEAD') {
      res.end()
    } else {
      fs.createReadStream(filePath + '.br').pipe(res)
    }
    return
  }

  headers['Content-Length'] = stat.size
  res.writeHead(200, headers)
  if (req.method === 'HEAD') {
    res.end()
  } else {
    fs.createReadStream(filePath).pipe(res)
  }
})

server.listen(PORT, () => {
  console.log(`SPA server on port ${PORT}, directory=${DIR}, base=${BASE_PATH || '/'}`)
})
