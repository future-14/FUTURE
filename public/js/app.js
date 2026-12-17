import {setupMotion} from './matrix.js'
import {mountProjects} from './projects.js'

setupMotion()
const menu = document.querySelector('.menu')
const nav = document.querySelector('#navigation')
function setMenu(open) {
  menu.setAttribute('aria-expanded', String(open))
  menu.querySelector('use').setAttribute('href', open ? '#close' : '#menu')
  nav.classList.toggle('open', open)
}
menu.addEventListener('click', () => setMenu(!nav.classList.contains('open')))
document.addEventListener('click', e => { if (!menu.contains(e.target)) setMenu(false) })
document.addEventListener('keydown', e => {
  if (e.key === 'Escape' && nav.classList.contains('open')) { setMenu(false); menu.focus() }
})

const dashboard = document.querySelector('.dashboard')
const scanner = document.querySelector('#scanner')
let reset
document.querySelector('.scan-btn').addEventListener('click', () => {
  clearTimeout(reset)
  dashboard.classList.add('scanning')
  scanner.textContent = 'Scanning user_'
  reset = setTimeout(() => {
    dashboard.classList.remove('scanning')
    scanner.textContent = 'Profile loaded_'
  }, 2650)
})
const toggles = document.querySelectorAll('[data-area]')
for (const toggle of toggles) {
  toggle.setAttribute('aria-controls', toggle.dataset.area)
  toggle.addEventListener('click', () => {
    for (const item of toggles) {
      item.setAttribute('aria-pressed', item === toggle)
      document.getElementById(item.dataset.area).hidden = item !== toggle
    }
  })
}
const form = document.querySelector('form')
const submit = form.querySelector('[type=submit]')
const feedback = document.getElementById('feedback')
form.addEventListener('submit', async event => {
  event.preventDefault()
  if (submit.disabled) return
  submit.disabled = true
  feedback.classList.remove('error')
  feedback.textContent = 'Sending…'
  const data = Object.fromEntries(new FormData(form))
  data.consent = form.elements.consent.checked
  try {
    const response = await fetch('/api/contact', {
      method: 'POST', headers: {'Content-Type': 'application/json'},
      body: JSON.stringify(data), signal: AbortSignal.timeout(15000)
    })
    const result = await response.json()
    if (response.status === 201 && result.status === 201) {
      form.reset()
    } else {
      feedback.classList.add('error')
    }
    feedback.textContent = result.message || 'Message could not be saved. Please try again.'
  } catch {
    feedback.classList.add('error')
    feedback.textContent = 'No confirmation received. Please check your connection and try again.'
  } finally { submit.disabled = false }
})
mountProjects()
