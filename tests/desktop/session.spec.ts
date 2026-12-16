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
    const close = '[data-testid="workspace-close"]'
    const trust = '[data-testid="workspace-trust"]'
    const preferences = '[aria-label="Preferências do editor"]'
    const size = 'dialog.preferences label:nth-of-type(2) select'
    const divider = '.splitter-project'
    const tab = 'button[aria-label="work/Test.php"]'
    const newFile = 'button[aria-label="Novo arquivo"]'
    const path = join(repo, 'work/Test.php')
    async function openProject() {
      await $(launcher).waitForDisplayed({ timeout: 10000 })
      await $(launcher).click()
      await $('[data-path="src"]').waitForDisplayed({ timeout: 15000 })
      assert.equal(await $(newFile).isExisting(), false)
      assert.equal(await $(trust).getText(), 'Confiar no projeto')
    }
    async function closeProject() {
      await $(close).click()
      await $(launcher).waitForDisplayed({ timeout: 15000 })
    }
    await openProject()
    await $('button[title="Abertura rápida (Ctrl+P)"]').click()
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
    await $(preferences).click()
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
    await $(preferences).click()
    assert.equal(await $(size).getValue(), '18')
    await $('button=Concluir').click()
    await closeProject()

    await openProject()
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
    await $(preferences).click()
    await $('[data-testid="forget-session"]').click()
    await $('[data-testid="forget-session"]').waitForExist({ reverse: true })
    await $('button=Concluir').click()
    await closeProject()
    await openProject()
    assert.equal(await $(tab).isExisting(), false)
    assert.equal(
      await $('button[aria-label="src/demo.php"]').isExisting(),
      false,
    )
    await closeProject()
  },
)
