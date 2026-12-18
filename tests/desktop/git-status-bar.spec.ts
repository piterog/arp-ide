import { answerTrust, chooseMenu } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFile, writeFile } from 'node:fs/promises'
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
    const message = $('[data-testid="git-status-message"]')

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
    await $('[data-testid="git-status-push"]').click()
    await browser.waitUntil(
      async () =>
        (await message.isExisting()) &&
        (await text(message)) === 'Push concluído.',
      { timeout: 60000 },
    )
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
    await $('[data-testid="git-status-pull"]').waitForEnabled({
      timeout: 30000,
    })
    await $('[data-testid="git-status-pull"]').click()
    await browser.waitUntil(
      async () =>
        (await git('-C', session.repo, 'rev-parse', 'HEAD')) === remoteHead,
      { timeout: 60000 },
    )
    await browser.waitUntil(
      async () => (await text(message)) === 'Pull concluído.',
      { timeout: 30000 },
    )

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
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
