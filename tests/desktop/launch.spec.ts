import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import tauri from '../../src-tauri/tauri.conf.json' with { type: 'json' }

it('renderiza a janela inicial no WebKitGTK', async () => {
  const title = $('main h1')
  await title.waitForDisplayed()
  assert.equal(await title.getText(), 'ArP — Artisan PHP')
})

it('mostra a marca nas boas-vindas e em Sobre com a versão do build', async () => {
  const marks = () =>
    browser.execute(() =>
      Array.from(
        document.querySelectorAll<HTMLImageElement>('.brand-mark'),
      ).map((image) => ({
        alt: image.alt,
        loaded: image.complete && image.naturalWidth > 0,
        size: Math.round(image.getBoundingClientRect().width),
      })),
    )
  const welcome = await marks()
  assert.equal(welcome.length, 1)
  assert.ok(welcome[0]!.alt === 'ArP' && welcome[0]!.loaded)
  const about = $('[role="menubar"] button[aria-label="Sobre"]')
  await about.click()
  await $('dialog.about').waitForDisplayed()
  assert.equal(await $('dialog.about p').getText(), `Versão ${tauri.version}`)
  const both = await marks()
  assert.equal(both.length, 2)
  assert.ok(both.every((mark) => mark.alt === 'ArP' && mark.loaded))
  console.log(
    'Marca nas boas-vindas e em Sobre (px)',
    both.map((m) => m.size),
  )
  await browser.keys('Escape')
  await $('dialog.about').waitForExist({ reverse: true })
  assert.equal(await about.isFocused(), true)
})
