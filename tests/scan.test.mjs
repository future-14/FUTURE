import test from 'node:test'
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {runInNewContext} from 'node:vm'

const script = readFileSync(new URL('../public/js/scan.js', import.meta.url), 'utf8')

// Drive the actual intro script with a manual clock, without a browser dependency.
function preview(hash = '', reduced = false) {
  const entry = new EventTarget()
  const button = new EventTarget()
  const label = {lastChild: {}}
  const timers = new Map()
  let frame
  const ring = {setAttribute(key, value) { this[key] = value }}
  const controls = {'.action': button, '.scan-ring': ring, '.motion': new EventTarget(), '[role="status"]': {}}
  button.querySelector = () => label
  Object.assign(entry, {
    open: false, style: {setProperty() {}}, classList: new Set(),
    querySelector: key => controls[key],
    showModal() { this.open = true },
    close() { this.open = false; this.dispatchEvent(new Event('close')) }
  })
  runInNewContext(script, {
    location: {hash}, window: {scrollTo() {}},
    document: {getElementById: () => entry, documentElement: {classList: {contains: () => false}}},
    matchMedia: () => Object.assign(new EventTarget(), {matches: reduced}),
    performance: {now: () => 0},
    requestAnimationFrame(fn) { frame = fn }, cancelAnimationFrame() { frame = null },
    setTimeout(fn, ms) { timers.set(ms, fn); return ms }, clearTimeout: ms => timers.delete(ms)
  })
  return {entry, label, ring, timers, click: () => button.dispatchEvent(new Event('click')), tick: ms => frame(ms)}
}

test('entry waits for a click and shows the full scan before revealing the page', () => {
  const {entry, label, ring, timers, click, tick} = preview()
  assert.ok(entry.open)
  assert.equal(timers.size, 0)
  click()
  assert.equal(label.lastChild.textContent, 'Scanning 0%')
  tick(1600)
  click()
  assert.equal(label.lastChild.textContent, 'Scanning 50%')
  assert.equal(ring['stroke-dashoffset'], 50)
  tick(3200)
  assert.equal(label.lastChild.textContent, 'Scanning 100%')
  timers.get(300)()
  assert.equal(label.textContent, 'ACCESS GRANTED')
  assert.ok(entry.open)
  entry.dispatchEvent(Object.assign(new Event('animationend'), {animationName: 'reveal-site'}))
  assert.equal(entry.open, false)
  assert.equal(timers.size, 0)
})

test('direct section links bypass the intro', () => {
  assert.equal(preview('#about').entry.open, false)
  assert.equal(preview('#home').entry.open, true)
})

test('reduced motion opens immediately on click', () => {
  const site = preview('', true)
  site.click()
  assert.equal(site.entry.open, false)
  assert.equal(site.timers.size, 0)
})

test('missing animation events cannot trap a visitor', () => {
  const site = preview()
  site.click()
  site.timers.get(5800)()
  assert.equal(site.entry.open, false)
})
