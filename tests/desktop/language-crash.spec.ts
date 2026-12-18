import { choosePendingTarget } from './analysis'
import { answerTrust, openPath } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile, readlink } from 'node:fs/promises'
import { join, resolve } from 'node:path'
import { setTimeout } from 'node:timers/promises'

const sessionPath = process.env.ARP_LANGUAGE_SESSION
const crashTest =
  sessionPath && process.env.ARP_CRASH_TEST === '1' ? it : it.skip

async function status(pid: number): Promise<string | undefined> {
  return readFile(`/proc/${pid}/status`, 'utf8').catch(() => undefined)
}

function parent(data: string): number {
  const match = /^PPid:\s+(\d+)$/m.exec(data)
  assert.ok(match)
  return Number(match[1])
}

crashTest(
  'recolhe analisador e descendente após morte abrupta do ArP',
  async function () {
    this.timeout(60000)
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
    await answerTrust(false)
    await choosePendingTarget()
    await openPath('src/demo.php')
    await $('[data-testid="editor-buffer"]').waitForDisplayed({
      timeout: 15000,
    })
    await $('[data-testid="workspace-trust"]').click()
    await browser.waitUntil(
      async () =>
        (await $('section[aria-label="Editor de arquivo"]').getText()).includes(
          'Análise PHP conectada.',
        ),
      { timeout: 30000 },
    )
    const pids = JSON.parse(
      await readFile(join(session.repo, '.arp-crash-pids'), 'utf8'),
    ) as { analyzer: number; child: number }
    const analyzerStatus = await status(pids.analyzer)
    const childStatus = await status(pids.child)
    assert.ok(analyzerStatus && childStatus)
    assert.equal(parent(childStatus), pids.analyzer)
    const supervisor = parent(analyzerStatus)
    const supervisorStatus = await status(supervisor)
    assert.ok(supervisorStatus)
    const app = parent(supervisorStatus)
    assert.equal(
      await readlink(`/proc/${app}/exe`),
      resolve('src-tauri/target/release/arp-poc'),
    )
    assert.ok(
      (await readFile(`/proc/${supervisor}/cmdline`, 'utf8')).includes(
        '--internal-analyzer-supervisor',
      ),
    )
    // This PID is the verified parent of our fixture supervisor, not any preexisting app.
    process.kill(app, 'SIGKILL')
    const deadline = Date.now() + 10000
    while (
      Date.now() < deadline &&
      ((await status(pids.analyzer)) || (await status(pids.child)))
    )
      await setTimeout(100)
    assert.equal(
      await status(pids.analyzer),
      undefined,
      'analyzer process remains',
    )
    assert.equal(
      await status(pids.child),
      undefined,
      'analyzer descendant remains',
    )
  },
)
