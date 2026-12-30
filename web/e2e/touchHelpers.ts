import type { Page } from '@playwright/test'

interface Point {
  x: number
  y: number
}

/** Moves one finger from `from` to `to` through the browser's real input
 * pipeline, so native scrolling and `pointercancel` behave as on a phone.
 * `holdMs` keeps the finger still before lifting it, so it's no fling. */
export async function touchSwipe(
  page: Page,
  from: Point,
  to: Point,
  holdMs = 0,
) {
  const client = await page.context().newCDPSession(page)
  await client.send('Input.dispatchTouchEvent', {
    type: 'touchStart',
    touchPoints: [from],
  })
  const steps = 10
  for (let step = 1; step <= steps; step += 1) {
    await client.send('Input.dispatchTouchEvent', {
      type: 'touchMove',
      touchPoints: [
        {
          x: from.x + ((to.x - from.x) * step) / steps,
          y: from.y + ((to.y - from.y) * step) / steps,
        },
      ],
    })
    await page.waitForTimeout(16)
  }
  await page.waitForTimeout(holdMs)
  await client.send('Input.dispatchTouchEvent', {
    type: 'touchEnd',
    touchPoints: [],
  })
}

export async function touchTap(page: Page, point: Point) {
  const client = await page.context().newCDPSession(page)
  await client.send('Input.dispatchTouchEvent', {
    type: 'touchStart',
    touchPoints: [point],
  })
  await client.send('Input.dispatchTouchEvent', {
    type: 'touchEnd',
    touchPoints: [],
  })
}

/** Makes the page see a touchscreen (`pointer: coarse`, touch events). */
export async function emulateTouchscreen(page: Page) {
  const client = await page.context().newCDPSession(page)
  await client.send('Emulation.setTouchEmulationEnabled', { enabled: true })
}
