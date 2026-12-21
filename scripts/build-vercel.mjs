import { rmSync, readFileSync, writeFileSync, mkdirSync, copyFileSync, readdirSync } from 'node:fs'
import assert from 'node:assert/strict'

const read = path => readFileSync(path, 'utf8')
const config = JSON.parse(read('vercel.json'))
const out = config.outputDirectory
assert.equal(out, 'vercel-site')
assert.equal(config.headers[0].headers.find(h => h.key === 'Content-Security-Policy').value, read('src/csp.txt').trim())

const template = read('templates/project.html')
const ids = new Set()
function escapeText(value) {
  assert(typeof value === 'string' && value.trim())
  return value.trim().replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;')
}
const cards = JSON.parse(read('projects/catalog.json')).map(project => {
  const {id, name, label, description} = project
  assert(typeof id === 'string' && /^[a-z0-9-]+$/.test(id) && !ids.has(id))
  ids.add(id)
  const demo = id === 'nodeeye'
  const fields = {
    id, name: escapeText(name), label: escapeText(label), description: escapeText(description),
    layout: demo ? '' : ' text-only',
    preview: demo ? read('templates/nodeeye.html') : '',
    action: demo ? '<button class="demo-btn" type="button" aria-controls="nodeeye-demo" aria-haspopup="dialog">Try demo</button>' : ''
  }
  return template.replace(/\{(\w+)\}/g, (_, key) => fields[key])
}).join('') || '<p>No projects to show yet.</p>'

let page = read('public/index.html').replace('class="project-grid" data-live', 'class="project-grid"')
const linkedin = page.match(/href="(https:\/\/www\.linkedin\.com\/in\/[\w-]+\/)"/)[1]
page = page.replace(/<noscript>[^]*?<\/noscript>\s*<form id="inquiry"[^]*?<\/form>/,
  '<a class="action" href="' + linkedin + '"><span>Connect on LinkedIn ↗</span></a>')
assert(!page.includes('<form'))
const production = process.env.VERCEL_ENV === 'production'
let meta = ''
let robots = 'User-agent: *\nDisallow: /\n'
mkdirSync(out, {recursive:true})
if (production) {
  const origin = process.env.PUBLIC_ORIGIN || 'https://' + process.env.VERCEL_PROJECT_PRODUCTION_URL
  assert(/^https:\/\/[a-z0-9-]+(?:\.[a-z0-9-]+)+$/i.test(origin), 'Set PUBLIC_ORIGIN to the HTTPS origin without a trailing slash')
  meta = '<link rel="canonical" href="' + origin + '/">\n' +
    '<meta property="og:url" content="' + origin + '/">\n' +
    '<meta property="og:image" content="' + origin + '/images/share.png">\n' +
    '<meta name="twitter:image" content="' + origin + '/images/share.png">'
  robots = 'User-agent: *\nAllow: /\nSitemap: ' + origin + '/sitemap.xml\n'
  writeFileSync(out + '/sitemap.xml', '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>' + origin + '/</loc></url></urlset>')
} else {
  rmSync(out + '/sitemap.xml', {force:true})
  page = page.replace('index,follow,max-image-preview:large', 'noindex,nofollow')
}
assert(page.includes('<!-- PROJECT_CARDS -->'))
page = page.replace('<!-- URL_META -->', meta).replace('<!-- PROJECT_CARDS -->', () => cards)
writeFileSync(out + '/index.html', page)
writeFileSync(out + '/robots.txt', robots)
for (const dir of ['fonts','images','css','js']) {
  mkdirSync(out + '/' + dir, {recursive:true})
  for (const entry of readdirSync('public/' + dir, {withFileTypes:true})) {
    assert(entry.isFile() && /^[\w-]+\.(woff2|txt|svg|png|webp|css|js)$/.test(entry.name))
    const asset = '/' + dir + '/' + entry.name
    copyFileSync('public' + asset, out + asset)
  }
}
