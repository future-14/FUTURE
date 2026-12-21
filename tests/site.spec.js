const { test, expect } = require('@playwright/test')
const { AxeBuilder } = require('@axe-core/playwright')
const config = require('../vercel.json')

test.use({ channel: process.env.BROWSER_CHANNEL || 'chrome', reducedMotion: 'reduce' })
for (const width of [320, 390, 700, 768, 1024, 1440]) {
  test('portfolio at ' + width, async ({ page }) => {
    const errors = []
    page.on('pageerror', error => errors.push(error.message))
    await page.setViewportSize({ width, height: 850 })
    const headers = Object.fromEntries(config.headers[0].headers.map(h => [h.key, h.value]))
    await page.route('**/*', route => {
      const url = new URL(route.request().url())
      if (url.origin !== 'https://portfolio.test') return route.abort()
      return route.fulfill({ path: 'vercel-site' + (url.pathname === '/' ? '/index.html' : url.pathname), headers })
    })
    await page.goto('https://portfolio.test/')
    await expect(page.locator('#entry')).toBeVisible()
    await expect(page.locator('#entry p')).toHaveText('CYBERSECURITY STUDENT')
    await page.getByRole('button', { name: 'Scan Profile' }).click()
    await expect(page.locator('#entry')).toBeHidden()
    await expect(page.locator('.hello')).toContainText('University of Wolverhampton')
    await expect(page.locator('.project-grid')).not.toHaveAttribute('data-live')
    await page.evaluate(() => document.fonts.ready)
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width)
    const bar = await page.locator('.topbar').boundingBox()
    expect((await page.locator('.byline').boundingBox()).y).toBeGreaterThan(bar.y + bar.height)
    if (width <= 700) {
      await page.locator('.menu').click()
      await expect(page.locator('#navigation a').first()).toBeFocused()
      await page.keyboard.press('Escape')
      await expect(page.locator('.menu')).toBeFocused()
    }
    await page.locator('[data-area=audit]').click()
    await expect(page.locator('#audit')).toBeVisible()
    await page.locator('[data-area=profile]').click()
    await expect(page.getByText('Connect on LinkedIn')).toBeVisible()
    if ([390,1440].includes(width)) {
      const { violations } = await new AxeBuilder({ page }).withTags(['wcag2a','wcag2aa','wcag21a','wcag21aa']).analyze()
      expect.soft(violations.map(v => [v.id, v.nodes.map(n => n.target)])).toEqual([])
    }
    await page.locator('.demo-btn').click()
    await page.locator('#device').selectOption('KTM-03')
    await expect(page.locator('#metrics')).toBeHidden()
    await page.keyboard.press('Escape')
    await expect(page.locator('.demo-btn')).toBeFocused()
    expect(errors).toEqual([])
  })
}
