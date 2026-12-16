import { $ } from '@wdio/globals'
import assert from 'node:assert/strict'

it('renderiza a janela inicial no WebKitGTK', async () => {
  const title = $('main h1')
  await title.waitForDisplayed()
  assert.equal(await title.getText(), 'ArP — Artisan PHP')
})
