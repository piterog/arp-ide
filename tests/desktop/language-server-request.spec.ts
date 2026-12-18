import { choosePendingTarget } from './analysis'
import { answerTrust, chooseMenu, openPath } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { access, readFile } from 'node:fs/promises'
import { join } from 'node:path'

const sessionPath = process.env.ARP_LANGUAGE_SESSION
const nativeTest =
  sessionPath && process.env.ARP_FAKE_SERVER_REQUEST === '1' ? it : it.skip

nativeTest(
  'responde à solicitação LSP do servidor com ID concorrente',
  async function () {
    this.timeout(240000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      marker: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.repo, join(session.base, 'repo'))
    assert.ok(
      (await readFile(join(session.repo, 'src/demo.php'), 'utf8')).includes(
        session.marker,
      ),
    )
    await $('[data-testid="workspace-open"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="workspace-open"]').click()
    await browser.waitUntil(
      async () => await $('[data-testid="workspace-trust"]').isExisting(),
      { timeout: 180000 },
    )
    await answerTrust(false)
    await choosePendingTarget()
    await openPath('src/demo.php')
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="editor-buffer"]').getText()).includes(
          session.marker,
        ),
      { timeout: 15000 },
    )
    await $('[data-testid="workspace-trust"]').click()
    await browser.waitUntil(
      async () =>
        (
          await browser.execute(
            () =>
              document.querySelector('section[aria-label="Editor de arquivo"]')
                ?.textContent ?? '',
          )
        ).includes('Análise PHP conectada.'),
      { timeout: 30000 },
    )
    await $('[data-testid="editor-buffer"]').click()
    await browser.keys(['\uE009', '\uE011', '\uE000'])
    for (let i = 0; i < 3; i++) await browser.keys('\uE015')
    for (let i = 0; i < 8; i++) await browser.keys('\uE014')
    await browser.keys('\uE03C')
    const exists = (path: string) =>
      access(path).then(
        () => true,
        () => false,
      )
    await browser.waitUntil(
      () => exists(join(session.repo, '.arp-fake-lsp-requested')),
      {
        timeout: 10000,
        timeoutMsg: 'O servidor de teste não recebeu definição.',
      },
    )
    await browser.waitUntil(
      () => exists(join(session.repo, '.arp-fake-lsp-response')),
      {
        timeout: 10000,
        timeoutMsg: 'O cliente não respondeu à solicitação do servidor LSP.',
      },
    )
    const response = JSON.parse(
      await readFile(join(session.repo, '.arp-fake-lsp-response'), 'utf8'),
    ) as { result?: unknown }
    assert.equal(response.result, null)
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
