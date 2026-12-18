import { $, browser } from '@wdio/globals'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'
import assert from 'node:assert/strict'
import {
  answerTrust,
  chooseMenu,
  expectRememberedTrust,
  openPath,
} from './menu'
import { selectPhp82 } from './analysis'

const demo = process.env.ARP_STARTUP_DEMO
const expectedTarget = process.env.ARP_STARTUP_TARGET ?? 'PHP 8.2 (plataforma)'
;(demo ? it : it.skip)(
  'abre o diretório atual, identifica PHP e reabre sem confiança pelo portal',
  async function () {
    this.timeout(60000)
    assert.ok(demo)
    const sentinel = (await readFile(join(demo, 'src/demo.php'), 'utf8')).match(
      /ARP_POC_SENTINEL_[a-f0-9]+/,
    )?.[0]
    assert.ok(sentinel)
    const label = $('[data-testid="workspace-label"]')
    // WebKitWebDriver omits text clipped by overflow from getText.
    const labelText = async () => String(await label.getProperty('innerText'))
    await label.waitForDisplayed()
    await answerTrust(false)
    const initial = await labelText()
    assert.match(initial, /^repo · /)
    assert.ok((await $('.project-info').getText()).includes(expectedTarget))
    const pending = await $('[data-testid="analysis-later"]').isExisting()
    if (pending) await $('[data-testid="analysis-later"]').click()
    await openPath('src/demo.php')
    await browser.waitUntil(async () =>
      (await $('[data-testid="editor-buffer"]').getText()).includes(sentinel),
    )
    if (pending) {
      await selectPhp82()
      assert.ok(
        (await $('.project-info').getText()).includes('PHP 8.2 (manual)'),
      )
      assert.ok(
        (await $('[data-testid="editor-buffer"]').getText()).includes(sentinel),
      )
    }
    await $('[data-testid="workspace-trust"]').click()
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').click()
    await label.waitForDisplayed()
    // ADR 023: the same folder, trusted above, reopens trusted without asking.
    await expectRememberedTrust()
    assert.notEqual(await labelText(), initial)
    assert.ok((await $('.project-info').getText()).includes(expectedTarget))
  },
)
