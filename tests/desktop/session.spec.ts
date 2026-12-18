import {
  answerTrust,
  chooseMenu,
  expectRememberedTrust,
  openPath,
} from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile, stat } from 'node:fs/promises'
import { join } from 'node:path'

const sessionPath = process.env.ARP_SESSION_DEMO
const desktopTest = sessionPath ? it : it.skip

desktopTest(
  'cria sem sobrescrever, restaura a pasta escolhida e esquece a sessão',
  async function () {
    this.timeout(100000)
    assert.ok(sessionPath)
    const { base, repo, marker } = JSON.parse(
      await readFile(sessionPath, 'utf8'),
    ) as { base: string; repo: string; marker: string }
    assert.match(base, /^\/tmp\/arp-poc-validation-[\w-]+$/)
    assert.equal(repo, join(base, 'repo'))
    assert.match(marker, /^ARP_POC_SENTINEL_[a-f0-9]+$/)
    const launcher = '[data-testid="workspace-open"]'
    const trust = '[data-testid="workspace-trust"]'
    const size = 'dialog.preferences label:nth-of-type(2) select'
    const divider = '.splitter-project'
    const tab = 'button[aria-label="work/Test.php"]'
    const newFile = 'button[aria-label="Novo arquivo"]'
    const path = join(repo, 'work/Test.php')
    // The first folder is trusted below, so its later openings skip the modal (ADR 023).
    async function openProject(remembered = false) {
      await $(launcher).waitForDisplayed({ timeout: 10000 })
      await $(launcher).click()
      await $('[data-path="src"]').waitForDisplayed({ timeout: 15000 })
      if (remembered) return expectRememberedTrust()
      await answerTrust(false)
      assert.equal(await $(newFile).isExisting(), false)
      assert.equal(await $(trust).getText(), 'Confiar no projeto')
    }
    async function closeProject() {
      await chooseMenu('Arquivo', 'project.close')
      await $(launcher).waitForDisplayed({ timeout: 15000 })
    }
    await openProject()
    await chooseMenu('Arquivo', 'files.quickOpen')
    await $('dialog.quick-open input').waitForDisplayed()
    await $('dialog.quick-open input').setValue('demo.php')
    await $('dialog.quick-open [role="option"]').waitForDisplayed({
      timeout: 15000,
    })
    assert.equal(
      await $('dialog.quick-open [role="option"]').getText(),
      'src/demo.php',
    )
    await browser.keys('\uE007')
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="editor-buffer"]').getText()).includes(marker),
      { timeout: 15000 },
    )
    await $(trust).click()
    await $('button[aria-label="Nova pasta"]').waitForEnabled()
    await $('button[aria-label="Nova pasta"]').click()
    await $('.explorer-form select').selectByVisibleText('Raiz do projeto')
    await $('.explorer-form input').setValue('work')
    await $('button=Criar pasta').click()
    await $('[data-path="work"]').waitForDisplayed()
    await $('[data-path="work"]').click()
    async function createFile() {
      await $(newFile).click()
      assert.equal(await $('.explorer-form select').getValue(), 'work')
      await $('.explorer-form input').setValue('Test.php')
      await $('button=Criar arquivo').click()
    }
    await createFile()
    await $(tab).waitForDisplayed()
    assert.equal(await readFile(path, 'utf8'), '')
    assert.equal((await stat(path)).mode & 0o777, 0o600)
    const visible =
      '.editor-panel:not([style*="display: none"]) [data-testid="editor-buffer"]'
    await $(visible).click()
    await browser.keys('ArP local')
    await browser.keys(['\uE009', 's', '\uE000'])
    await browser.waitUntil(async () =>
      (await readFile(path, 'utf8')).includes('ArP local'),
    )
    await createFile()
    await $('.explorer [role="alert"]').waitForDisplayed()
    assert.match(await $('.explorer [role="alert"]').getText(), /existe/)
    assert.equal(await readFile(path, 'utf8'), 'ArP local')
    await $('.explorer-form button[type="button"]').click()
    await chooseMenu('Editar', 'settings.open')
    await $(size).selectByVisibleText('18 px')
    await $('button=Concluir').click()
    await $(divider).click()
    await browser.keys('\uE014')
    const width = await $(divider).getAttribute('aria-valuenow')
    assert.equal(width, '260')
    await browser.saveScreenshot(join(base, 'project.png'))
    await closeProject()

    await openProject()
    assert.equal(await $(tab).isExisting(), false)
    assert.equal(await $(divider).getAttribute('aria-valuenow'), '248')
    await chooseMenu('Editar', 'settings.open')
    assert.equal(await $(size).getValue(), '18')
    await $('button=Concluir').click()
    await closeProject()

    await openProject(true)
    await $(tab + '[aria-current]').waitForDisplayed({ timeout: 15000 })
    assert.equal(await $(divider).getAttribute('aria-valuenow'), width)
    assert.ok(await $('button[aria-label="src/demo.php"]').isExisting())
    assert.equal(
      await browser.execute(
        () => document.querySelectorAll('.editor-panel').length,
      ),
      1,
    )
    await browser.waitUntil(async () =>
      (await $(visible).getText()).includes('ArP local'),
    )
    await $('button[aria-label="src/demo.php"]').click()
    await browser.waitUntil(async () =>
      (await $(visible).getText()).includes(marker),
    )
    await chooseMenu('Editar', 'settings.open')
    await $('[data-testid="forget-session"]').click()
    await $('[data-testid="forget-session"]').waitForExist({ reverse: true })
    await $('button=Concluir').click()
    await closeProject()
    await openProject(true)
    assert.equal(await $(tab).isExisting(), false)
    assert.equal(
      await $('button[aria-label="src/demo.php"]').isExisting(),
      false,
    )
    await closeProject()
  },
)

const dockDemo = process.env.ARP_DOCK_DEMO
;(dockDemo ? it : it.skip)(
  'mede o terminal por arraste e teclado e restaura em janela menor',
  async function () {
    this.timeout(90000)
    const open = $('[data-testid="workspace-open"]')
    const terminal = $('[data-tool="terminal"]')
    const separator = $('.splitter-bottom')
    async function geometry() {
      return browser.execute(() => ({
        body: document.querySelector('.workbench-body')!.getBoundingClientRect()
          .height,
        dock: document
          .querySelector('[data-panel="terminal"]')!
          .getBoundingClientRect().height,
        top: document.querySelector('.workbench-body')!.getBoundingClientRect()
          .top,
      }))
    }
    async function verify() {
      const { body, dock } = await geometry()
      console.log('Altura do terminal e do corpo (px)', dock, body)
      assert.ok(dock >= body * 0.9)
      assert.equal(
        Math.round(dock),
        Number(await separator.getAttribute('aria-valuenow')),
      )
    }
    await open.click()
    await answerTrust(false)
    await terminal.click()
    await separator.waitForDisplayed()
    await separator.click()
    await browser.keys('End')
    await verify()
    await browser.keys('Home')
    const { top } = await geometry()
    await browser
      .action('pointer')
      .move({ origin: separator })
      .down()
      .move({
        x: Math.round((await separator.getLocation()).x + 10),
        y: Math.ceil(top + 4),
        duration: 350,
      })
      .up()
      .perform()
    await verify()
    await chooseMenu('Arquivo', 'project.close')
    await open.waitForDisplayed()
    const old = await browser.getWindowSize()
    await browser.setWindowSize(old.width, Math.max(320, old.height - 180))
    await open.click()
    await answerTrust(false)
    await terminal.click()
    await separator.waitForDisplayed()
    await verify()
    await $('[data-testid="workspace-trust"]').click()
    const host = $('[data-testid="terminal-host"]')
    await host.waitForDisplayed({ timeout: 15000 })
    await host.click()
    // WebKitWebDriver drops identical keys sent back to back (stty); pace them.
    let typing = browser.action('key')
    for (const key of "stty size | sed 's/^/DOCK_ROWS_/'")
      typing = typing.down(key).up(key).pause(20)
    await typing.perform()
    await browser.keys('Enter')
    let rows = 0
    let screen = ''
    try {
      await browser.waitUntil(
        async () => {
          screen = await $('.xterm-rows').getText()
          rows = Number(/DOCK_ROWS_(\d+) \d+/.exec(screen)?.[1] ?? 0)
          return rows > 0
        },
        { timeout: 15000 },
      )
    } catch (error) {
      console.log('Diagnóstico da PTY:', JSON.stringify(screen))
      throw error
    }
    const drawn = await browser.execute(
      () => document.querySelector('.xterm-rows')?.childElementCount ?? 0,
    )
    console.log('Linhas da PTY e do xterm com o terminal ampliado', rows, drawn)
    assert.equal(rows, drawn)
    await verify()
    await separator.click()
    await browser.keys('Home')
    assert.ok((await geometry()).dock <= 120)
    await terminal.click()
    await openPath('src/demo.php')
    await $('[data-testid="editor-buffer"]').waitForDisplayed()
  },
)
