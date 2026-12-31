import {
  answerTrust,
  chooseMenu,
  gitTab,
  openLocalRemote,
  openPath,
} from './menu'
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
  'sincroniza commit pela interface com remoto bare descartável',
  async function () {
    this.timeout(240000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      remote: string
      marker: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.repo, join(session.base, 'repo'))
    assert.equal(session.remote, join(session.base, 'remote.git'))
    assert.ok(
      (await readFile(join(session.repo, 'src/demo.php'), 'utf8')).includes(
        session.marker,
      ),
    )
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
    const before = await git(
      '--git-dir',
      session.remote,
      'rev-parse',
      'refs/heads/main',
    )
    await $('[data-testid="workspace-open"]').click()
    await browser.waitUntil(
      async () => await $('[data-testid="workspace-trust"]').isExisting(),
      { timeout: 180000 },
    )
    await answerTrust(false)
    await openPath('src/demo.php')
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="editor-buffer"]').getText()).includes(
          session.marker,
        ),
      { timeout: 15000 },
    )
    await $('[data-testid="workspace-trust"]').click()
    await writeFile(join(session.repo, 'src/observed.php'), '<?php // viewed\n')
    await $('[data-tool="git"]').click()
    await gitTab('Alterações')
    const selectObserved = $(
      '[aria-label="Selecionar src/observed.php para commit"]',
    )
    await selectObserved.waitForEnabled({ timeout: 30000 })
    const indexBefore = await readFile(join(session.repo, '.git/index'))
    await writeFile(
      join(session.repo, 'src/observed.php'),
      '<?php // external\n',
    )
    await selectObserved.click()
    await browser.waitUntil(
      async () =>
        (await selectObserved.getAttribute('disabled')) === 'true' &&
        (await $('.git-message').getText()).length > 0,
      { timeout: 30000 },
    )
    assert.deepEqual(
      await readFile(join(session.repo, '.git/index')),
      indexBefore,
    )
    assert.ok((await $('.git-message').getText()).length > 0)
    await $('[data-testid="git-status"]').click()
    await selectObserved.waitForEnabled({ timeout: 30000 })
    await selectObserved.click()
    const unselectObserved = $(
      '[aria-label="Retirar src/observed.php do commit"]',
    )
    await unselectObserved.waitForEnabled({ timeout: 30000 })
    assert.equal(
      await git('-C', session.repo, 'show', ':src/observed.php'),
      '<?php // external',
    )
    await unselectObserved.click()
    await selectObserved.waitForEnabled({ timeout: 30000 })
    await openLocalRemote()
    await $('button=Selecionar remoto bare local…').waitForEnabled()
    await $('button=Selecionar remoto bare local…').click()
    await $('button=Push local').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="git-review-open"]').click()
    await $('[data-testid="git-review-diff"]').waitForExist()
    await $('[data-testid="git-message"]').setValue(
      'poc: valida sincronizacao local',
    )
    await $('[data-testid="git-commit"]').click()
    await browser.waitUntil(
      async () =>
        (await $('section[aria-label="Git"]').getText()).includes(
          'criado localmente',
        ),
      { timeout: 30000 },
    )
    const head = await git('-C', session.repo, 'rev-parse', 'HEAD')
    assert.notEqual(head, before)
    await $('button=Push local').click()
    await browser.waitUntil(
      async () =>
        (await git(
          '--git-dir',
          session.remote,
          'rev-parse',
          'refs/heads/main',
        )) === head,
      { timeout: 30000 },
    )
    const peer = join(session.base, 'peer')
    await git('clone', '--', session.remote, peer)
    await writeFile(
      join(peer, 'remote-change.txt'),
      'Mudança local de demonstração\n',
    )
    await git('-C', peer, 'add', '--', 'remote-change.txt')
    await git(
      '-C',
      peer,
      '-c',
      'commit.gpgSign=false',
      'commit',
      '-m',
      'poc: atualiza remoto',
    )
    await git('-C', peer, 'push', 'origin', 'main')
    const remoteHead = await git(
      '--git-dir',
      session.remote,
      'rev-parse',
      'refs/heads/main',
    )
    assert.notEqual(remoteHead, head)
    await $('button=Pull local').waitForEnabled({ timeout: 30000 })
    await $('button=Pull local').click()
    await browser.waitUntil(
      async () =>
        (await git('-C', session.repo, 'rev-parse', 'HEAD')) === remoteHead,
      { timeout: 30000 },
    )
    await $('button=Pull local').waitForEnabled({ timeout: 30000 })
    assert.equal(
      (await $('section[aria-label="Git"] .git-message').getText()).trim(),
      '',
    )
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
