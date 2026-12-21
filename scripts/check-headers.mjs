// Checks the security headers.
//   node scripts/check-headers.mjs              -> checks vercel.json before a deploy
//   node scripts/check-headers.mjs <https-url>  -> checks a live site after a deploy
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const config = JSON.parse(readFileSync('vercel.json', 'utf8'))
const rule = config.headers.find(h => h.source === '/(.*)')
assert(rule, 'vercel.json needs a header rule for "/(.*)"')
const expected = Object.fromEntries(rule.headers.map(h => [h.key.toLowerCase(), h.value]))

// Minimum policy: removing or weakening any of these fails the pipeline.
const required = {
  'content-security-policy': v => [
    "default-src 'self'", "script-src 'self'", "object-src 'none'", "base-uri 'none'",
    "frame-ancestors 'none'", "form-action 'self'", "require-trusted-types-for 'script'"
  ].every(d => v.includes(d)) && !/unsafe-|\*|data:|http:/.test(v),
  'strict-transport-security': v => Number(/max-age=(\d+)/.exec(v)?.[1]) >= 31536000,
  'x-content-type-options': v => v === 'nosniff',
  'x-frame-options': v => v === 'DENY',
  'referrer-policy': v => ['no-referrer', 'strict-origin-when-cross-origin', 'same-origin'].includes(v),
  'permissions-policy': v => ['camera=()', 'microphone=()', 'geolocation=()', 'payment=()'].every(d => v.includes(d)),
  'cross-origin-opener-policy': v => v === 'same-origin',
  'cross-origin-resource-policy': v => v === 'same-origin',
}
assert.equal(expected['content-security-policy'], readFileSync('src/csp.txt', 'utf8').trim(),
  'The CSP in vercel.json must match src/csp.txt')
assert.equal(expected['permissions-policy'], readFileSync('src/permissions-policy.txt', 'utf8').trim(),
  'The Permissions-Policy in vercel.json must match src/permissions-policy.txt')

function check(get, where) {
  const failures = []
  for (const [key, ok] of Object.entries(required)) {
    const value = get(key)
    if (value == null) failures.push(`${key}: missing`)
    else if (!ok(value)) failures.push(`${key}: too weak -> ${value}`)
  }
  if (failures.length) {
    console.error(`Security header check failed for ${where}:\n  ` + failures.join('\n  '))
    process.exit(1)
  }
}

const url = process.argv[2]
if (!url) {
  check(key => expected[key], 'vercel.json')
  console.log(`vercel.json: ${Object.keys(required).length} required security headers OK`)
} else {
  assert(url.startsWith('https://'), 'Pass an https:// URL')
  let response, lastError
  for (let attempt = 1; attempt <= 5; attempt++) {
    try {
      response = await fetch(url, { redirect: 'manual', signal: AbortSignal.timeout(15000) })
      if (response.status === 200) break
    } catch (error) {
      response = undefined
      lastError = error
    }
    if (attempt < 5) await new Promise(r => setTimeout(r, 5000 * attempt))
  }
  if (!response) {
    console.error(`${url} could not be reached after 5 tries: ${lastError?.message}`)
    process.exit(1)
  }
  if (response.status !== 200) {
    console.error(`${url} answered ${response.status}, expected 200` +
      (response.status === 401 ? ' (Vercel Deployment Protection is on for this URL)' : ''))
    process.exit(1)
  }
  check(key => response.headers.get(key), url)
  const missing = Object.keys(expected).filter(key => response.headers.get(key) == null)
  if (missing.length) {
    console.error(`${url} is missing headers set in vercel.json: ${missing.join(', ')}`)
    process.exit(1)
  }
  console.log(`${url}: all ${Object.keys(expected).length} security headers present`)
}
