import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
type ShortcutProbe = { events: string[]; savedText: string; commands: string[] }

it('desfaz, refaz e envia save pelo teclado no Monaco/WebKit com arquivos simulados', async function () {
  this.timeout(30000)
  await browser.url('/tests/browser/editor.html')
  await $('main h1').waitForDisplayed()
  await browser.execute(() => {
    const host = window as unknown as {
      shortcutProbe: ShortcutProbe
    }
    document.addEventListener(
      'keydown',
      (event) => {
        if (event.ctrlKey || event.metaKey)
          host.shortcutProbe.events.push(
            JSON.stringify({
              key: event.key,
              code: event.code,
              ctrl: event.ctrlKey,
              shift: event.shiftKey,
              composing: event.isComposing,
              target: (event.target as HTMLElement | null)?.className,
            }),
          )
      },
      true,
    )
  })
  await $('[data-testid="workspace-open"]').click()
  await $('#relative-file-path').waitForExist()
  await $('#relative-file-path').setValue('shortcuts.txt')
  await $('button=Abrir arquivo').click()
  const buffer = $('[data-testid="editor-buffer"]')
  await browser.waitUntil(async () =>
    (await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )
  await buffer.click()
  await browser.keys(['\uE009', '\uE010', '\uE000'])
  const original = await buffer.getText()
  const probe = 'ARP_SHORTCUT_PROBE'
  await browser.keys(probe)
  await browser.waitUntil(async () => (await buffer.getText()).includes(probe))
  const edited = await buffer.getText()

  await browser.keys(['\uE009', 'z', '\uE000'])
  await browser.pause(250)
  const undone = await buffer.getText()
  await browser.keys(['\uE009', '\uE008', 'z', '\uE000'])
  await browser.pause(250)
  const redone = await buffer.getText()
  await browser.keys(['\uE009', 's', '\uE000'])
  await browser.pause(500)
  const result = await browser.execute(
    () => (window as unknown as { shortcutProbe: ShortcutProbe }).shortcutProbe,
  )
  console.log(
    JSON.stringify({
      undo: undone === original,
      redo: redone === edited,
      save: result.savedText.includes(probe),
      ...result,
      editorStatus: await $(
        'section[aria-label="Editor de arquivo"]',
      ).getText(),
    }),
  )
  assert.equal(
    undone,
    original,
    'Ctrl+Z must restore the original editor content',
  )
  assert.equal(redone, edited, 'Ctrl+Shift+Z must restore the edited content')
  assert.ok(
    result.savedText.includes(probe),
    'Ctrl+S must send the edited content to file_save',
  )
})
