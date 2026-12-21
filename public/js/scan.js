// Run before the main page is parsed so the hero never flashes behind the intro.
;(() => {
  const entry = document.getElementById('entry')
  if ((location.hash && location.hash !== '#home') || !entry.showModal) return

  const scan = entry.querySelector('.action')
  const label = scan.querySelector('span')
  const ring = entry.querySelector('.scan-ring')
  const status = entry.querySelector('[role="status"]')
  const reduced = matchMedia('(prefers-reduced-motion: reduce)')
  const duration = 3200
  const finish = () => entry.close()

  scan.addEventListener('click', () => {
    window.scrollTo({top: 0, behavior: 'instant'})
    if (reduced.matches || document.documentElement.classList.contains('paused')) {
      finish()
      return
    }
    scan.disabled = true
    status.textContent = 'Scanning profile'
    entry.style.setProperty('--duration', duration + 'ms')
    entry.classList.add('scanning')
    const start = performance.now()
    let frame, grantTimer
    function progress(now) {
      const ratio = Math.max(0, Math.min(1, (now - start) / duration))
      ring.setAttribute('stroke-dashoffset', 100 * (1 - ratio))
      label.lastChild.textContent = 'Scanning ' + Math.floor(ratio * 100) + '%'
      if (ratio < 1) {
        frame = requestAnimationFrame(progress)
      } else {
        grantTimer = setTimeout(() => {
          status.textContent = label.textContent = 'ACCESS GRANTED'
          entry.classList.add('granted')
        }, 300)
      }
    }
    progress(start)
    entry.addEventListener('animationend', event => {
      if (event.animationName === 'reveal-site') finish()
    })
    entry.querySelector('.motion').addEventListener('click', finish, {once:true})
    reduced.addEventListener('change', finish, {once:true})
    const fallback = setTimeout(finish, duration + 2600)
    entry.addEventListener('close', () => {
      cancelAnimationFrame(frame)
      clearTimeout(grantTimer)
      clearTimeout(fallback)
      reduced.removeEventListener('change', finish)
    }, {once:true})
  }, {once:true})
  entry.showModal()
})()
