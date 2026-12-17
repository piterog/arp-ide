import { chooseMenu, openPath } from './menu'
import { $, $$, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile, writeFile } from 'node:fs/promises'
import { basename, join } from 'node:path'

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
    await $('[data-testid="workspace-trust"]').waitForDisplayed({
      timeout: 30000,
    })
    await openPath('src/demo.php')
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
    await $('[data-testid="terminal-add"]').waitForEnabled()
    await $('[data-testid="terminal-add"]').click()
    await $('[data-testid="terminal-host"]').waitForDisplayed({
      timeout: 15000,
    })
    await $('[data-testid="terminal-host"]').click()
    await writeFile(
      join(session.repo, 'probe.sh'),
      'readlink /proc/$PPID/exe > .arp-shell\n',
      { flag: 'wx' },
    )
    await browser.keys('sh probe.sh')
    await browser.keys('Enter')
    const shellFile = join(session.repo, '.arp-shell')
    await browser.waitUntil(async () => {
      try {
        return !!(await readFile(shellFile, 'utf8')).trim()
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') return false
        throw error
      }
    })
    const shellName = basename((await readFile(shellFile, 'utf8')).trim())
    assert.ok(
      (await $('section[aria-label="Terminal"]').getText()).includes(
        shellName + ' (conta)',
      ),
    )
    await browser.keys('php -v')
    await browser.keys('Enter')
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
      '[role="tabpanel"]:not([style*="display: none"]) [data-testid="terminal-host"]',
    ).waitForDisplayed({ timeout: 15000 })
    const activeHost = $(
      '[role="tabpanel"]:not([style*="display: none"]) .xterm',
    )
    await activeHost.click()
    await browser.keys('cd src')
    await browser.keys('Enter')
    const tabs = () => $$('section[aria-label="Terminais"] [role="tab"]')
    await browser.waitUntil(async () => (await tabs()[1]!.getText()) === 'src')
    assert.equal(await tabs()[0]!.getText(), 'repo')
    await tabs()[0]!.click()
    await browser.waitUntil(
      async () => (await tabs()[0]!.getAttribute('aria-selected')) === 'true',
    )
    await tabs()[0]!.doubleClick()
    const alias = $('input[aria-label="Apelido do terminal"]')
    await alias.setValue('Testes')
    await browser.keys('Enter')
    await tabs()[1]!.click()
    await $('[aria-label="Fechar Testes"]').click()
    await browser.waitUntil(async () => (await tabs().length) === 1)
    assert.equal(await tabs()[0]!.getText(), 'src')
    await $('[aria-label="Fechar src"]').click()
    await browser.waitUntil(async () => (await tabs().length) === 0)
    // Confirm that revocation reaps a running shell, even when its tab is retained.
    await $('[data-testid="terminal-add"]').click()
    await $('[data-testid="terminal-host"]').waitForDisplayed()
    await $('[data-testid="terminal-host"]').click()
    await writeFile(join(session.repo, 'pid.sh'), 'echo $PPID > .arp-pid\n', {
      flag: 'wx',
    })
    await browser.keys('sh pid.sh')
    await browser.keys('Enter')
    let pid = 0
    await browser.waitUntil(async () => {
      try {
        pid = Number(await readFile(join(session.repo, '.arp-pid'), 'utf8'))
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error
      }
      return Number.isSafeInteger(pid) && pid > 1
    })
    const statPath = '/proc/' + pid + '/stat'
    const startTicks = (stat: string) =>
      stat.slice(stat.lastIndexOf(')') + 2).split(' ')[19]
    const identity = startTicks(await readFile(statPath, 'utf8'))
    assert.ok(identity)
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-testid="terminal-add"]').waitForEnabled({ reverse: true })
    await browser.waitUntil(async () => {
      try {
        return startTicks(await readFile(statPath, 'utf8')) !== identity
      } catch (error) {
        if ((error as NodeJS.ErrnoException).code === 'ENOENT') return true
        throw error
      }
    })
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed({
      timeout: 15000,
    })
  },
)
