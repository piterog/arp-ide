import { $, $$, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import tauri from '../../src-tauri/tauri.conf.json' with { type: 'json' }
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
  await $('[data-testid="trust-later"]').click()
  await $('[data-testid="workspace-trust"]').waitForDisplayed()
  await $('[role="menubar"]').waitForDisplayed()
  assert.equal(await $('#relative-file-path').isExisting(), false)
  await $('button[aria-label="Arquivo"]').click()
  const openPath = $('[data-command="files.openPath"]')
  await browser.waitUntil(
    async () => !(await openPath.getAttribute('aria-disabled')),
  )
  await openPath.click()
  await $('dialog.quick-open #relative-file-path').waitForDisplayed()
  await $('dialog.quick-open #relative-file-path').setValue('shortcuts.txt')
  await $('dialog.quick-open button[type="submit"]').click()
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

async function openFileWithKeyboard() {
  await browser.execute(() => {
    document
      .querySelector<HTMLElement>('[data-testid="workspace-trust"]')
      ?.focus()
  })
  await browser.keys('\uE03A')
  await browser.waitUntil(() => $('[data-command="project.open"]').isFocused())
  for (const command of ['files.quickOpen', 'files.openPath']) {
    await browser.keys('\uE015')
    await browser.waitUntil(() => $(`[data-command="${command}"]`).isFocused())
  }
  await browser.keys('\uE007')
  const path = $('dialog.quick-open #relative-file-path')
  await path.waitForDisplayed()
  await path.setValue('shortcuts.txt')
  await browser.keys('\uE007')
  const buffer = $('[data-testid="editor-buffer"]')
  await browser.waitUntil(async () =>
    (await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )
  return buffer
}

async function selectEditorText() {
  await browser.execute(() => {
    document
      .querySelector<HTMLTextAreaElement>('.monaco-editor textarea')
      ?.focus()
  })
  await browser.keys(['\uE009', 'a', '\uE000'])
  // Monaco draws one selection layer per selected line.
  await browser.waitUntil(
    async () => (await $$('.monaco-editor .selected-text').length) > 0,
  )
}

async function choose(label: string, command: string) {
  await $(`[role="menubar"] button[aria-label="${label}"]`).click()
  const item = $(`[data-command="${command}"]`)
  assert.equal(
    await item.getAttribute('aria-disabled'),
    null,
    await item.getText(),
  )
  await item.click()
}

it('abre por menu e teclado, edita a seleção e preserva o buffer quando a cópia falha', async () => {
  await browser.url('/tests/browser/editor.html')
  assert.equal(await $('#relative-file-path').isExisting(), false)
  await $('[data-testid="workspace-open"]').waitForEnabled()
  await $('[data-testid="workspace-open"]').click()
  await $('[data-testid="trust-later"]').click()
  await $('[data-testid="workspace-trust"]').waitForDisplayed()
  const buffer = await openFileWithKeyboard()
  await browser.execute(() => {
    const host = window as unknown as {
      menuClipboard: { text: string; deny: boolean }
    }
    host.menuClipboard = { text: '', deny: false }
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: {
        async write(items: ClipboardItem[]) {
          await items[0].getType('text/plain')
        },
        async writeText(text: string) {
          if (host.menuClipboard.deny) throw new Error('Clipboard denied')
          host.menuClipboard.text = text
        },
        async readText() {
          if (host.menuClipboard.deny) throw new Error('Clipboard denied')
          return host.menuClipboard.text
        },
      },
    })
  })

  await selectEditorText()
  await choose('Editar', 'edit.copy')
  const copy = await browser.execute(
    () =>
      (window as unknown as { menuClipboard: { text: string } }).menuClipboard
        .text,
  )
  assert.match(copy, /ARP_KEYBOARD_FIXTURE/)
  assert.match(await buffer.getText(), /ARP_KEYBOARD_FIXTURE/)

  await browser.keys('\uE03A')
  const file = $('[role="menubar"] button[aria-label="Arquivo"]')
  await browser.waitUntil(
    async () => (await file.getAttribute('aria-expanded')) === 'true',
  )
  await browser.keys('\uE014')
  const copyAction = $('[data-command="edit.copy"]')
  await browser.waitUntil(() => copyAction.isFocused())
  await browser.keys('\uE015')
  await browser.keys('\uE007')
  await browser.waitUntil(
    async () => !(await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )
  await choose('Editar', 'edit.paste')
  await browser.waitUntil(async () =>
    (await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )
  await browser.keys(['\uE009', 'z', '\uE000'])
  await browser.waitUntil(
    async () => !(await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )
  await browser.keys(['\uE009', 'z', '\uE000'])
  await browser.waitUntil(async () =>
    (await buffer.getText()).includes('ARP_KEYBOARD_FIXTURE'),
  )

  await browser.execute(() => {
    ;(
      window as unknown as { menuClipboard: { deny: boolean } }
    ).menuClipboard.deny = true
  })
  await browser.keys(['\uE009', 'a', '\uE000'])
  await choose('Editar', 'edit.cut')
  const status = $('.project-info [role="status"]')
  await browser.waitUntil(
    async () =>
      (await status.getAttribute('title'))?.includes('Ctrl+X') === true,
    {
      timeoutMsg: `Recusa de recorte: ${await status.getAttribute('title')}`,
    },
  )
  assert.match(await buffer.getText(), /ARP_KEYBOARD_FIXTURE/)
  await choose('Editar', 'edit.paste')
  await browser.waitUntil(
    async () =>
      (await status.getAttribute('title'))?.includes('Ctrl+V') === true,
  )
  assert.match(await buffer.getText(), /ARP_KEYBOARD_FIXTURE/)
})

it('protege leitura, mostra Sobre e alterna Git e terminal sem operações', async () => {
  await browser.url('/tests/browser/editor.html?readOnly=1')
  const about = $('[role="menubar"] button[aria-label="Sobre"]')
  await about.waitForDisplayed()
  await about.click()
  const dialog = $('dialog.about')
  await dialog.waitForDisplayed()
  const close = $('dialog.about button')
  assert.equal(await close.isFocused(), true)
  assert.ok((await dialog.getText()).includes(`Versão ${tauri.version}`))
  await browser.keys('\uE00C')
  await dialog.waitForExist({ reverse: true })
  assert.equal(await about.isFocused(), true)

  await $('[data-testid="workspace-open"]').waitForEnabled()
  await $('[data-testid="workspace-open"]').click()
  await $('[data-testid="trust-later"]').click()
  await $('[data-testid="workspace-trust"]').waitForDisplayed()
  const buffer = await openFileWithKeyboard()
  await selectEditorText()
  await $('[role="menubar"] button[aria-label="Editar"]').click()
  assert.equal(
    await $('[data-command="edit.copy"]').getAttribute('aria-disabled'),
    null,
  )
  for (const name of ['cut', 'paste']) {
    const command = $(`[data-command="edit.${name}"]`)
    assert.equal(await command.getAttribute('aria-disabled'), 'true')
    await command.click()
    assert.match(await command.getText(), /somente leitura/)
  }
  await browser.keys('\uE00C')
  assert.match(await buffer.getText(), /ARP_KEYBOARD_FIXTURE/)
  await browser.keys(['\uE009', '\uE008', 'g', '\uE000'])
  const git = $('[data-panel="git"]')
  await git.waitForDisplayed()
  await browser.keys(['\uE009', '\uE008', 'g', '\uE000'])
  await git.waitForDisplayed({ reverse: true })
  await browser.keys(['\uE009', '\uE008', 't', '\uE000'])
  const terminal = $('[data-panel="terminal"]')
  await terminal.waitForDisplayed()
  await browser.keys(['\uE009', '\uE008', 't', '\uE000'])
  await terminal.waitForDisplayed({ reverse: true })
  const commands = await browser.execute(
    () =>
      (window as unknown as { shortcutProbe: ShortcutProbe }).shortcutProbe
        .commands,
  )
  assert.equal(
    commands.some((command) => /^(?:git|terminal)_/.test(command)),
    false,
  )
})
