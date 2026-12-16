import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'

it('cria uma janela de workspace com capability e fecha sem afetar a principal', async () => {
  const originalHandles = await browser.getWindowHandles()
  assert.equal(originalHandles.length, 1)
  await $('[data-testid="new-window"]').click()

  await browser.waitUntil(
    async () =>
      (await browser.getWindowHandles()).length === originalHandles.length + 1,
    { timeout: 5000, timeoutMsg: 'A segunda janela não foi criada.' },
  )
  const handles = await browser.getWindowHandles()
  const childHandle = handles.find(
    (handle) => !originalHandles.includes(handle),
  )
  assert.ok(childHandle)

  await browser.switchToWindow(childHandle)
  await $('main h1').waitForDisplayed()
  assert.equal(await $('[data-testid="workspace-open"]').isDisplayed(), true)
  assert.equal(await $('[data-testid="new-window"]').isExisting(), false)

  await browser.closeWindow()
  await browser.waitUntil(
    async () =>
      (await browser.getWindowHandles()).length === originalHandles.length,
    { timeout: 5000, timeoutMsg: 'A janela secundária não foi fechada.' },
  )
  await browser.switchToWindow(originalHandles[0]!)
  assert.equal(await $('[data-testid="new-window"]').isDisplayed(), true)
})
