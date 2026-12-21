// Draw once for reduced motion. Off-screen canvases don't animate.
export function setupMotion() {
  const buttons = document.querySelectorAll('.motion')
  const entry = document.getElementById('entry')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const fields = [...document.querySelectorAll('canvas')].map(canvas => ({
    canvas, ctx: canvas.getContext('2d'), rain: canvas.id !== 'equalizer',
    columns: [], visible: false
  }))
  let paused = reduced.matches
  let frame = 0
  let last = 0
  let time = 0
  const random = (min, max) => min + Math.random() * (max - min)
  function size(field) {
    const {canvas, ctx, rain} = field
    const dpr = Math.min(devicePixelRatio || 1, 2)
    const {width, height} = canvas.getBoundingClientRect()
    canvas.width = width * dpr
    canvas.height = height * dpr
    ctx.scale(dpr, dpr)
    field.width = width
    field.height = height
    field.columns = []
    const step = rain ? Math.max(19, width / 54) : 8
    for (let x = 4; x < width; x += step) {
      const font = rain ? random(11, width < 600 ? 18 : 24) : 8
      const count = Math.ceil(height / font)
      field.columns.push({
        x: x + random(-step * .3, step * .3), font, speed: random(14, 52),
        start: random(0, 2 * height), alpha: random(.12, .45),
        digits: Array.from({length:count * 2 + 3}, () => Math.random() > .5 ? '1' : '0')
      })
    }
    draw(field)
  }
  function draw({ctx, width, height, columns, rain}) {
    ctx.clearRect(0, 0, width, height)
    ctx.fillStyle = rain ? '#29ff58' : '#00ff5c'
    for (const {x,font,speed,start,alpha,digits} of columns) {
      if (!rain) {
        const peak = .53 + Math.sin(start + time * .45) * .35
        for (let y = 0; y < height * peak; y += 8) {
          ctx.globalAlpha = (1 - y / height) * alpha * 1.65
          ctx.fillRect(x, height-y, 3, 3)
        }
        continue
      }
      ctx.font = font + 'px Plex, monospace'
      const offset = start + time * speed
      const head = offset % (height * 1.4)
      for (let j = 0; j * font < height + font; j++) {
        const y = j * font + (offset % font)
        const d = (head - y + height * 1.4) % (height * 1.4)
        const index = (j - Math.floor(offset / font) % digits.length + digits.length) % digits.length
        ctx.globalAlpha = alpha * (.11 + .84 * Math.exp(-d / (height * .29))) * (digits[index] === '0' ? 1 : .78)
        ctx.fillText(digits[index], x, y)
      }
    }
  }
  function tick(now) {
    if (now - last >= 50) {
      time += Math.min(100, now - last) / 1000
      last = now
      for (const field of fields) if (field.visible && entry.open === (field.canvas.id === 'rain')) draw(field)
    }
    frame = requestAnimationFrame(tick)
  }
  function update() {
    cancelAnimationFrame(frame)
    document.documentElement.classList.toggle('paused', paused)
    for (const button of buttons) {
      button.title = paused ? 'Play animations' : 'Pause animations'
      button.setAttribute('aria-label', button.title)
      button.querySelector('use').setAttribute('href', paused ? '#play' : '#pause')
    }
    if (!paused && !document.hidden && fields.some(f => f.visible)) frame = requestAnimationFrame(tick)
  }
  const intersection = new IntersectionObserver(entries => {
    for (const entry of entries) fields.find(f => f.canvas === entry.target).visible = entry.isIntersecting
    update()
  })
  for (const f of fields) {
    new ResizeObserver(() => size(f)).observe(f.canvas)
    intersection.observe(f.canvas)
  }
  document.fonts.ready.then(() => fields.forEach(size))
  for (const button of buttons) button.addEventListener('click', () => { paused = !paused; update() })
  reduced.addEventListener('change', () => { paused = reduced.matches; update() })
  document.addEventListener('visibilitychange', update)
  update()
}
