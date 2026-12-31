import { answerTrust, chooseMenu } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFile, writeFile } from 'node:fs/promises'
import { createServer, type Socket } from 'node:net'
import { join } from 'node:path'
import { promisify } from 'node:util'

const sessionPath = process.env.ARP_DESKTOP_SESSION
const nativeTest = sessionPath ? it : it.skip
const exec = promisify(execFile)

nativeTest(
  'rodapé mostra a branch e sincroniza com o upstream sem abrir o painel Git',
  async function () {
    this.timeout(240000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      remote: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.remote, join(session.base, 'remote.git'))
    const git = async (...args: string[]) =>
      (
        await exec('/usr/bin/git', args, {
          env: {
            PATH: '/usr/bin:/bin',
            GIT_CONFIG_NOSYSTEM: '1',
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_AUTHOR_NAME: 'ArP Demo',
            GIT_AUTHOR_EMAIL: 'arp-demo@example.invalid',
            GIT_COMMITTER_NAME: 'ArP Demo',
            GIT_COMMITTER_EMAIL: 'arp-demo@example.invalid',
          },
        })
      ).stdout.trim()
    const remoteMain = () =>
      git('--git-dir', session.remote, 'rev-parse', 'refs/heads/main')
    const branch = $('[data-testid="git-status-branch"]')
    // WebKitWebDriver returns '' from getText() for these clipped (overflow: hidden) elements.
    const text = async (element: typeof branch) =>
      String(await element.getProperty('textContent')).trim()

    await $('[data-testid="workspace-open"]').click()
    await browser.waitUntil(
      async () => await $('[data-testid="workspace-trust"]').isExisting(),
      { timeout: 180000 },
    )
    assert.equal(await $('[data-testid="git-status-bar"]').isExisting(), false)
    await answerTrust(true)
    await browser.waitUntil(async () => (await text(branch)) === '⎇ main', {
      timeout: 30000,
    })
    assert.equal(
      await branch.getAttribute('title'),
      'Branch atual main · upstream origin/main. Abrir branches',
    )
    const footerFetch = $('[data-testid="git-status-fetch"]')
    assert.equal(await footerFetch.isEnabled(), true)

    await browser.execute(() =>
      document
        .querySelector<HTMLButtonElement>('[data-testid="git-status-branch"]')
        ?.focus(),
    )
    for (const expected of [
      'git-status-fetch',
      'git-status-pull',
      'git-status-push',
    ]) {
      await browser.keys('Tab')
      assert.equal(
        await browser.execute(() =>
          document.activeElement?.getAttribute('data-testid'),
        ),
        expected,
      )
    }
    assert.notEqual(
      await browser.execute(() =>
        document.activeElement
          ? getComputedStyle(document.activeElement).outlineStyle
          : 'none',
      ),
      'none',
    )

    // Local commit made outside the ArP, pushed from the footer.
    await writeFile(join(session.repo, 'src/footer.php'), '<?php\n// rodapé\n')
    await git('-C', session.repo, 'add', '--', 'src/footer.php')
    await git(
      '-C',
      session.repo,
      '-c',
      'commit.gpgSign=false',
      'commit',
      '-m',
      'demo: commit para o rodapé',
      '--',
      'src/footer.php',
    )
    const head = await git('-C', session.repo, 'rev-parse', 'HEAD')
    assert.notEqual(await remoteMain(), head)
    await browser.keys('Enter')
    await $(
      '[data-testid="git-status-push"] [data-testid="git-sync-success"]',
    ).waitForExist({ timeout: 60000 })
    assert.equal(await remoteMain(), head)

    // Another clone advances the remote; Pull from the footer brings it in.
    const peer = join(session.base, 'peer-footer')
    await git('clone', '--', session.remote, peer)
    await writeFile(join(peer, 'remote-footer.txt'), 'Mudança de outro clone\n')
    await git('-C', peer, 'add', '--', 'remote-footer.txt')
    await git(
      '-C',
      peer,
      '-c',
      'commit.gpgSign=false',
      'commit',
      '-m',
      'demo: avança o remoto',
    )
    await git('-C', peer, 'push', 'origin', 'main')
    const remoteHead = await remoteMain()
    await $('[data-tool="git"]').click()
    const fetchButton = $('[data-testid="git-fetch"]')
    await fetchButton.waitForDisplayed({ timeout: 30000 })
    await fetchButton.waitForEnabled({ timeout: 30000 })
    assert.equal(await fetchButton.getAttribute('title'), 'Fetch do upstream')
    await browser.execute(() =>
      document
        .querySelector<HTMLButtonElement>('[data-testid="git-status"]')
        ?.focus(),
    )
    await browser.keys('Tab')
    assert.equal(
      await browser.execute(() =>
        document.activeElement?.getAttribute('data-testid'),
      ),
      'git-fetch',
    )
    await browser.keys(' ')
    await browser.waitUntil(
      async () =>
        (await git(
          '-C',
          session.repo,
          'rev-parse',
          'refs/remotes/origin/main',
        )) === remoteHead,
      { timeout: 60000 },
    )
    assert.equal(
      await git('-C', session.repo, 'rev-parse', 'refs/remotes/origin/main'),
      remoteHead,
    )
    assert.equal(await git('-C', session.repo, 'rev-parse', 'HEAD'), head)
    await fetchButton
      .$('[data-testid="git-sync-success"]')
      .waitForExist({ timeout: 30000 })
    await $('[data-testid="git-status-pull"]').waitForEnabled({
      timeout: 30000,
    })
    await browser.execute(() =>
      document
        .querySelector<HTMLButtonElement>('[data-testid="git-status-fetch"]')
        ?.focus(),
    )
    await browser.keys('Tab')
    assert.equal(
      await browser.execute(() =>
        document.activeElement?.getAttribute('data-testid'),
      ),
      'git-status-pull',
    )
    await browser.keys('Enter')
    await browser.waitUntil(
      async () =>
        (await git('-C', session.repo, 'rev-parse', 'HEAD')) === remoteHead,
      { timeout: 60000 },
    )
    await $(
      '[data-testid="git-status-pull"] [data-testid="git-sync-success"]',
    ).waitForExist({ timeout: 30000 })

    // A branch switch in the terminal reaches the footer through the HEAD watch.
    await git('-C', session.repo, 'switch', '-c', 'sem-upstream')
    await browser.waitUntil(
      async () => (await text(branch)) === '⎇ sem-upstream',
      { timeout: 30000 },
    )
    assert.equal(
      await $('[data-testid="git-status-push"]').getAttribute('disabled'),
      'true',
    )
    assert.equal(
      await $('[data-testid="git-status-push"]').getAttribute('title'),
      'A branch atual não tem upstream',
    )
    await branch.click()
    await $('[data-testid="git-branch-comparison"]').waitForDisplayed({
      timeout: 30000,
    })
    // A local server accepts TLS but never replies, allowing revocation after
    // the network process is demonstrably running. No external host is used.
    let connection: Socket | undefined
    let connectionClosed = false
    const server = createServer((socket) => {
      connection = socket
      socket.resume()
      socket.on('close', () => {
        connectionClosed = true
      })
    })
    await new Promise<void>((resolve, reject) => {
      server.once('error', reject)
      server.listen(0, '127.0.0.1', resolve)
    })
    try {
      const address = server.address()
      assert.ok(address && typeof address !== 'string')
      await git('-C', session.repo, 'switch', 'main')
      await git(
        '-C',
        session.repo,
        'remote',
        'set-url',
        'origin',
        `https://127.0.0.1:${address.port}/fixture`,
      )
      await footerFetch.waitForEnabled({ timeout: 30000 })
      await browser.execute(() =>
        document
          .querySelector<HTMLButtonElement>('[data-testid="git-status-fetch"]')
          ?.focus(),
      )
      await browser.keys('Enter')
      await browser.waitUntil(async () => !!connection, { timeout: 30000 })
      assert.equal(
        await $(
          '[data-testid="git-status-fetch"] [data-testid="git-sync-loading"]',
        ).isExisting(),
        true,
      )
      for (const kind of ['fetch', 'pull', 'push'])
        assert.equal(
          await $(`[data-testid="git-status-${kind}"]`).isEnabled(),
          false,
        )
      await browser.execute(() =>
        document
          .querySelector<HTMLButtonElement>('[data-testid="git-status-cancel"]')
          ?.focus(),
      )
      await browser.keys(' ')
      await browser.waitUntil(async () => connectionClosed, { timeout: 15000 })
      await $(
        '[data-testid="git-status-message"][role="alert"]',
      ).waitForDisplayed({ timeout: 15000 })
      assert.equal(
        await $(
          '[data-testid="git-status-fetch"] [data-testid="git-sync-success"]',
        ).isExisting(),
        false,
      )
      assert.equal(
        await $(
          '[data-testid="git-status-fetch"] [data-testid="git-sync-loading"]',
        ).isExisting(),
        false,
      )
      connection = undefined
      connectionClosed = false
      const started = await browser.execute(async () => {
        const bridge = (
          window as unknown as {
            __TAURI_INTERNALS__: {
              invoke: (command: string, args: unknown) => Promise<unknown>
              transformCallback: (handler: (event: unknown) => void) => number
            }
          }
        ).__TAURI_INTERNALS__
        const workspace = (await bridge.invoke('workspace_open', {
          startup: true,
        })) as { id: string }
        const state = window as unknown as { arpFetchEvent?: unknown }
        state.arpFetchEvent = undefined
        const callback = bridge.transformCallback((raw) => {
          if (raw && typeof raw === 'object' && 'message' in raw)
            state.arpFetchEvent = raw.message
        })
        const operation = (await bridge.invoke('git_start', {
          workspaceId: workspace.id,
          request: { type: 'fetchUpstream' },
          onResult: `__CHANNEL__:${callback}`,
        })) as { id: string }
        return { workspaceId: workspace.id, operationId: operation.id }
      })
      await browser.waitUntil(async () => !!connection, { timeout: 30000 })
      await browser.execute(async (workspaceId) => {
        const bridge = (
          window as unknown as {
            __TAURI_INTERNALS__: {
              invoke: (command: string, args: unknown) => Promise<unknown>
            }
          }
        ).__TAURI_INTERNALS__
        await bridge.invoke('workspace_set_trust', {
          id: workspaceId,
          trust: 'untrusted',
        })
      }, started.workspaceId)
      await browser.waitUntil(async () => connectionClosed, { timeout: 15000 })
      await browser.waitUntil(
        () =>
          browser.execute(
            () =>
              !!(window as unknown as { arpFetchEvent?: unknown })
                .arpFetchEvent,
          ),
        { timeout: 15000 },
      )
      const event = (await browser.execute(
        () => (window as unknown as { arpFetchEvent: unknown }).arpFetchEvent,
      )) as {
        operationId: string
        reply: { type: string; data: { code: string; mayHaveChanged: boolean } }
      }
      assert.equal(event.operationId, started.operationId)
      assert.equal(event.reply.type, 'error')
      assert.equal(event.reply.data.code, 'CANCELLED')
      assert.equal(event.reply.data.mayHaveChanged, true)
    } finally {
      connection?.destroy()
      await new Promise<void>((resolve, reject) => {
        server.close((error) => (error ? reject(error) : resolve()))
      })
    }
    const revokedFetch = await browser.execute(async () => {
      const bridge = (
        window as unknown as {
          __TAURI_INTERNALS__: {
            invoke: (command: string, args: unknown) => Promise<unknown>
            transformCallback: (handler: () => void) => number
          }
        }
      ).__TAURI_INTERNALS__
      const workspace = (await bridge.invoke('workspace_open', {
        startup: true,
      })) as { id: string }
      await bridge.invoke('workspace_set_trust', {
        id: workspace.id,
        trust: 'untrusted',
      })
      const callback = bridge.transformCallback(() => {})
      try {
        await bridge.invoke('git_start', {
          workspaceId: workspace.id,
          request: { type: 'fetchUpstream' },
          onResult: `__CHANNEL__:${callback}`,
        })
        return 'accepted'
      } catch (error) {
        return (error as { code?: string }).code ?? String(error)
      }
    })
    assert.equal(revokedFetch, 'UNTRUSTED')
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
