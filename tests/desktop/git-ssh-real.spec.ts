import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFile, writeFile, realpath, stat } from 'node:fs/promises'
import { join, dirname, basename } from 'node:path'
import { promisify } from 'node:util'
import { answerTrust, chooseMenu, expectRememberedTrust, gitTab } from './menu'

// Network and publication are opt-in; this test never runs on an ordinary suite invocation.
const approved = process.env.ARP_REAL_SSH_APPROVED === '1'
const manifestPath = process.env.ARP_REAL_SSH_MANIFEST
const realTest = approved && manifestPath ? it : it.skip
const exec = promisify(execFile)

realTest(
  'valida dois envios e recebimentos SSH pelo ArP no alvo autorizado',
  async function () {
    this.timeout(600000)
    assert.ok(manifestPath)
    const manifest = JSON.parse(await readFile(manifestPath, 'utf8')) as {
      root: string
      principal: string
      secondary: string
      base: string
      remote: string
      file: string
      stage1: string
      stage2: string
    }
    assert.equal(await realpath(manifest.root), manifest.root)
    assert.equal(dirname(manifest.root), '/tmp')
    assert.ok(basename(manifest.root).startsWith('arp-us1-ssh-'))
    assert.equal((await stat(manifest.root)).mode & 0o777, 0o700)
    assert.equal(manifestPath, join(manifest.root, 'manifest.json'))
    assert.equal(manifest.principal, join(manifest.root, 'principal'))
    assert.equal(manifest.secondary, join(manifest.root, 'secundario'))
    assert.equal(manifest.remote, 'git@github.com:piterog/test_arpi.git')
    assert.equal(manifest.file, 'validacao-ssh-arp.txt')
    assert.equal(
      manifest.stage1,
      'Validação SSH real do ArP — T060.\nEtapa 1: envio pelo ArP.\nConteúdo sintético, sem dados do projeto.\n',
    )
    assert.equal(
      manifest.stage2,
      manifest.stage1 + 'Etapa 2: atualização recebida pelo ArP.\n',
    )
    const resultPath = join(manifest.root, 'result.json')
    const events: object[] = []
    const record = async (event: object) => {
      events.push({ at: new Date().toISOString(), ...event })
      await writeFile(resultPath, JSON.stringify({ events }, null, 2) + '\n')
    }
    const git = async (...args: string[]) =>
      (
        await exec(
          '/usr/bin/git',
          [
            '--no-pager',
            '-c',
            'core.fsmonitor=false',
            '-c',
            'core.hooksPath=/dev/null',
            ...args,
          ],
          {
            timeout: 30000,
            env: {
              ...process.env,
              GIT_OPTIONAL_LOCKS: '0',
              GIT_TERMINAL_PROMPT: '0',
              GIT_SSH_COMMAND:
                'ssh -o BatchMode=yes -o StrictHostKeyChecking=yes -o ConnectTimeout=10',
            },
          },
        )
      ).stdout.trim()
    const local = (repo: string, ...args: string[]) => git('-C', repo, ...args)
    const remoteHead = async () =>
      (
        await git(
          'ls-remote',
          '--exit-code',
          manifest.remote,
          'refs/heads/main',
        )
      ).split(/\s+/)[0]
    const head = (repo: string) => local(repo, 'rev-parse', 'HEAD')
    const status = (repo: string) =>
      local(repo, 'status', '--porcelain=v1', '--untracked-files=all')
    const content = (repo: string) =>
      readFile(join(repo, manifest.file), 'utf8')
    const screenshot = (label: string) =>
      browser.saveScreenshot(join(manifest.root, `${label}.png`))
    for (const repo of [manifest.principal, manifest.secondary]) {
      assert.equal(await realpath(repo), repo)
      assert.equal(
        await local(repo, 'config', '--local', '--get', 'remote.origin.url'),
        manifest.remote,
      )
      assert.equal(await head(repo), manifest.base)
      assert.equal(
        await local(
          repo,
          'rev-parse',
          '--abbrev-ref',
          '--symbolic-full-name',
          '@{upstream}',
        ),
        'origin/main',
      )
      assert.equal(await local(repo, 'diff', '--cached', '--name-only'), '')
    }
    assert.equal(await remoteHead(), manifest.base)
    assert.equal(await status(manifest.principal), '?? validacao-ssh-arp.txt')
    assert.equal(await status(manifest.secondary), '')
    assert.equal(await content(manifest.principal), manifest.stage1)
    await record({ type: 'preflight', base: manifest.base })

    const open = async (remembered = false) => {
      await $('[data-testid="workspace-open"]').click()
      await $('[data-testid="workspace-trust"]').waitForExist({
        timeout: 30000,
      })
      if (remembered) await expectRememberedTrust()
      else await answerTrust(true)
      await $('[data-testid="git-status-push"]').waitForEnabled({
        timeout: 30000,
      })
    }
    const close = async () => {
      await chooseMenu('Arquivo', 'project.close')
      await $('[data-testid="workspace-open"]').waitForDisplayed({
        timeout: 30000,
      })
    }
    const commit = async (
      repo: string,
      expected: string,
      message: string,
      phase: string,
    ) => {
      if (!(await $('[data-testid="git-status"]').isExisting()))
        await $('[data-tool="git"]').click()
      await gitTab('Alterações')
      await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
      await $('[data-testid="git-status"]').click()
      const select = $(`[aria-label="Selecionar ${manifest.file} para commit"]`)
      await select.waitForEnabled({ timeout: 30000 })
      await select.click()
      await browser.waitUntil(
        async () =>
          (await local(repo, 'diff', '--cached', '--name-only')) ===
          manifest.file,
        { timeout: 30000 },
      )
      assert.equal(
        await local(repo, 'show', `:${manifest.file}`),
        expected.trim(),
      )
      await $('[data-testid="git-review-open"]').waitForEnabled({
        timeout: 30000,
      })
      await $('[data-testid="git-review-open"]').click()
      await $('[data-testid="git-review-diff"]').waitForExist({
        timeout: 30000,
      })
      await screenshot(`${phase}-review`)
      await $('[data-testid="git-message"]').setValue(message)
      const old = await head(repo)
      await $('[data-testid="git-commit"]').waitForEnabled({ timeout: 30000 })
      await $('[data-testid="git-commit"]').click()
      await browser.waitUntil(async () => (await head(repo)) !== old, {
        timeout: 30000,
      })
      const oid = await head(repo)
      assert.equal(
        await local(repo, 'show', '--format=', '--name-only', 'HEAD'),
        manifest.file,
      )
      assert.equal(
        await local(repo, 'show', `HEAD:${manifest.file}`),
        expected.trim(),
      )
      assert.equal(await local(repo, 'log', '-1', '--format=%s'), message)
      await record({ type: 'commit-ui', phase, oid })
      return oid
    }
    const sync = async (kind: 'push' | 'fetch' | 'pull', phase: string) => {
      const button = $(`[data-testid="git-status-${kind}"]`)
      await button.waitForEnabled({ timeout: 30000 })
      const start = Date.now()
      await button.click()
      await button
        .$('[data-testid="git-sync-loading"]')
        .waitForExist({ timeout: 10000, interval: 25 })
      for (const action of ['push', 'fetch', 'pull'])
        assert.equal(
          await $(`[data-testid="git-status-${action}"]`).isEnabled(),
          false,
        )
      await screenshot(`${phase}-${kind}-loading`)
      await button
        .$('[data-testid="git-sync-success"]')
        .waitForExist({ timeout: 125000, interval: 50 })
      const durationMs = Date.now() - start
      await screenshot(`${phase}-${kind}-success`)
      await button
        .$('[data-testid="git-sync-success"]')
        .waitForExist({ reverse: true, timeout: 7000 })
      assert.equal(
        await button.$('[data-testid="git-sync-loading"]').isExisting(),
        false,
      )
      await record({
        type: 'sync-ui',
        phase,
        kind,
        durationMs,
        loading: true,
        disabled: true,
        success: true,
        successCleared: true,
      })
    }
    const receive = async (
      repo: string,
      expectedOid: string,
      expectedText: string,
      phase: string,
      previousText?: string,
    ) => {
      const before = await head(repo)
      const index = await readFile(join(repo, '.git/index'))
      const initialFile = await readFile(join(repo, 'teste-arp.txt'))
      await sync('fetch', phase)
      assert.equal(await local(repo, 'rev-parse', 'origin/main'), expectedOid)
      assert.equal(await head(repo), before)
      assert.deepEqual(await readFile(join(repo, '.git/index')), index)
      assert.deepEqual(await readFile(join(repo, 'teste-arp.txt')), initialFile)
      if (previousText) assert.equal(await content(repo), previousText)
      else await assert.rejects(content(repo), { code: 'ENOENT' })
      await record({
        type: 'fetch-preserved',
        phase,
        head: before,
        originMain: expectedOid,
      })
      await sync('pull', phase)
      assert.equal(await head(repo), expectedOid)
      assert.equal(await content(repo), expectedText)
      assert.equal(
        await local(repo, 'show', `:${manifest.file}`),
        expectedText.trim(),
      )
      assert.equal(await status(repo), '')
      await record({ type: 'pull-verified', phase, head: expectedOid })
    }
    try {
      await open()
      const first = await commit(
        manifest.principal,
        manifest.stage1,
        'Valida envio SSH pelo ArP (T060)',
        'principal',
      )
      assert.equal(await remoteHead(), manifest.base)
      await sync('push', 'principal')
      assert.equal(await remoteHead(), first)
      assert.equal(await head(manifest.principal), first)
      assert.equal(await status(manifest.principal), '')
      await record({ type: 'push-verified', phase: 'principal', remote: first })
      await close()
      await open()
      await receive(manifest.secondary, first, manifest.stage1, 'secundario')
      await writeFile(join(manifest.secondary, manifest.file), manifest.stage2)
      const second = await commit(
        manifest.secondary,
        manifest.stage2,
        'Valida recebimento SSH pelo ArP (T060)',
        'secundario',
      )
      assert.equal(await remoteHead(), first)
      await sync('push', 'secundario')
      assert.equal(await remoteHead(), second)
      await record({
        type: 'push-verified',
        phase: 'secundario',
        remote: second,
      })
      await close()
      await open(true)
      await receive(
        manifest.principal,
        second,
        manifest.stage2,
        'principal',
        manifest.stage1,
      )
      for (const repo of [manifest.principal, manifest.secondary]) {
        assert.equal(await head(repo), second)
        assert.equal(await local(repo, 'rev-parse', 'origin/main'), second)
        assert.equal(await status(repo), '')
        assert.equal(await content(repo), manifest.stage2)
      }
      assert.equal(await remoteHead(), second)
      await record({ type: 'completed', first, second })
      await close()
    } catch (error) {
      await record({
        type: 'failed',
        message:
          error instanceof Error
            ? error.message.slice(0, 600)
            : 'Unknown failure',
      })
      await screenshot('failure').catch(() => {})
      throw error
    }
  },
)
