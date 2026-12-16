import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const sessionPath = process.env.ARP_LANGUAGE_SESSION
const desktopTest = sessionPath ? it : it.skip

desktopTest(
  'compara dois arquivos e abre duas sessões de terminal',
  async function () {
    this.timeout(120000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.repo, join(session.base, 'repo'))
    await $('[data-testid="workspace-open"]').click()
    await $('[data-testid="workspace-close"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('#relative-file-path').setValue('src/demo.php')
    await $('button=Abrir arquivo').click()
    await $('[data-testid="editor-buffer"]').waitForDisplayed({
      timeout: 15000,
    })
    await $('button=Comparar dois arquivos').click()
    await $('[data-testid="compare-second"]').setValue('src/change.php')
    await $('button=Comparar arquivos').click()
    await $('[data-testid="file-comparison"]').waitForDisplayed({
      timeout: 15000,
    })
    assert.ok(
      (
        await $('section[aria-label="Comparar dois arquivos"]').getText()
      ).includes('src/change.php'),
    )
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-tool="terminal"]').click()
    await $('[data-testid="terminal-open"]').waitForEnabled()
    await $('[data-testid="terminal-open"]').click()
    await $('[data-testid="terminal-host"]').waitForDisplayed({
      timeout: 15000,
    })
    await $('[data-testid="terminal-host"]').click()
    await browser.keys('php -v\n')
    await browser.waitUntil(async () =>
      /PHP \d+\.\d+/.test(await $('.xterm-rows').getText()),
    )
    await $('[data-tool="terminal"]').click()
    await $('[data-testid="terminal-host"]').waitForDisplayed({ reverse: true })
    await $('[data-tool="terminal"]').click()
    await browser.waitUntil(async () =>
      /PHP \d+\.\d+/.test(await $('.xterm-rows').getText()),
    )
    await $('[data-testid="terminal-add"]').click()
    await $(
      '[role="tabpanel"]:not([style*="display: none"]) [data-testid="terminal-open"]',
    ).click()
    await $(
      '[role="tabpanel"]:not([style*="display: none"]) [data-testid="terminal-host"]',
    ).waitForDisplayed({ timeout: 15000 })
    await $('[data-testid="terminal-remove"]').click()
    await $('[data-testid="workspace-close"]').click()
    await $('[data-testid="workspace-open"]').waitForDisplayed({
      timeout: 15000,
    })
  },
)
