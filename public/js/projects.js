// A local illustration of the dashboard. No telemetry is collected.
export function mountProjects() {
  setupDemo()
  const grid = document.querySelector('.project-grid')
  if (!grid.hasAttribute("data-live")) return
  let previous = grid.innerHTML.trim()
  const request = new XMLHttpRequest()
  request.addEventListener("load", () => {
    const body = request.response?.body
    if (request.status !== 200 || !body || grid.querySelector("dialog[open]")) return
    const cards = body.innerHTML.trim()
    if (!cards || cards === previous) return
    grid.replaceChildren(...body.children)
    previous = cards
    setupDemo()
  })
  setInterval(() => {
    if (document.hidden || document.querySelector("dialog[open]")) return
    if (request.readyState !== 0 && request.readyState !== 4) return
    request.open("GET", "/api/projects")
    request.responseType = "document"
    request.timeout = 5000
    request.send()
  }, 3000)
}

function setupDemo() {
  const dialog = document.getElementById('nodeeye-demo')
  if (!dialog) return
  const select = document.getElementById('device')
  const samples = {
    'KTM-01': {cpu:18, memory:44},
    'KTM-02': {cpu:52, memory:61},
    'KTM-03': null
  }
  function render() {
    const sample = samples[select.value]
    document.getElementById('metrics').hidden = !sample
    const reading = document.getElementById('reading')
    if (!sample) {
      reading.textContent = select.value + ' · Offline\nNo recent telemetry'
      return
    }
    reading.textContent = `${select.value} · Online\nCPU ${sample.cpu}% · Memory ${sample.memory}%`
    document.getElementById('cpu').value = sample.cpu
    document.getElementById('ram').value = sample.memory
  }
  document.querySelector('[aria-controls="nodeeye-demo"]').addEventListener('click', () => {
    select.selectedIndex = 0
    render()
    dialog.showModal()
    dialog.scrollTop = 0
  })
  select.addEventListener('change', render)
  dialog.querySelector('.close').addEventListener('click', () => dialog.close())
  dialog.addEventListener('click', e => { if (e.target === dialog) dialog.close() })
}
