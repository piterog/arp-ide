import { answerTrust, chooseMenu } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { readFile, writeFile, mkdir, rm, access } from 'node:fs/promises'
import { join } from 'node:path'
import { promisify } from 'node:util'
import { randomUUID } from 'node:crypto'
import { fileURLToPath } from 'node:url'
import { loadUs5Fixture } from './us5Fixture'
import { invokeForTest, startAi, finishAi, requestAi } from './aiIpc'

const sessionPath = process.env.ARP_DESKTOP_SESSION
const fixtureTest =
  sessionPath && process.env.ARP_US5_DESKTOP_MANIFEST ? it : it.skip
const nativeTest =
  sessionPath && !process.env.ARP_US5_DESKTOP_MANIFEST ? it : it.skip
const exec = promisify(execFile)

// Runs only with the separately verified, owner-approved offline fixture build.
fixtureTest(
  'preserva edição e bloqueia uso após alteração do índice',
  async function () {
    this.timeout(180000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.repo, join(session.base, 'repo'))
    await $('[data-testid="workspace-open"]').click()
    await $('[data-testid="workspace-trust"]').waitForExist({ timeout: 60000 })
    await answerTrust(true)
    await chooseMenu('Editar', 'settings.ai')
    await $('[data-testid="ai-provider"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="ai-provider"]').selectByAttribute('value', 'claude')
    await $('[data-testid="ai-save"]').click()
    await $('[data-testid="ai-save"]').waitForExist({ reverse: true })
    await $('[data-tool="ai"]').click()
    await $('[data-testid="ai-preview"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="ai-preview"]').click()
    await $('[data-testid="ai-context"]').waitForDisplayed({ timeout: 30000 })
    const title = $('[data-testid="ai-title"]')
    const use = $('[data-testid="ai-use"]')
    await $('[data-testid="ai-generate"]').waitForEnabled({ timeout: 30000 })
    await browser.saveScreenshot(join(session.base, 'fixture-review.png'))
    await $('[data-testid="ai-generate"]').click()
    await browser.waitUntil(
      async () => (await title.getValue()) === 'demo: Sugestão sintética',
      {
        timeout: 30000,
      },
    )
    await browser.saveScreenshot(join(session.base, 'fixture-generated.png'))
    await title.setValue('Rascunho revisado')
    await use.waitForEnabled({ timeout: 30000 })
    // The index watcher starts asynchronously after the preview response.
    await browser.pause(500)
    await writeFile(
      join(session.repo, 'src/change.php'),
      '<?php\n// new staged fixture\n',
    )
    await exec('/usr/bin/git', ['add', '--', 'src/change.php'], {
      cwd: session.repo,
      env: {
        PATH: '/usr/bin:/bin',
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_CONFIG_GLOBAL: '/dev/null',
      },
    })
    await browser.waitUntil(async () => !(await use.isEnabled()), {
      timeout: 30000,
    })
    assert.equal(await title.getValue(), 'Rascunho revisado')
    await $('[data-testid="ai-preview"]').click()
    await $('[data-testid="ai-context"]').waitForDisplayed({ timeout: 30000 })
    assert.equal(await use.isEnabled(), false)
    assert.equal(await title.getValue(), 'Rascunho revisado')
    await $('[data-testid="ai-generate"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="ai-generate"]').click()
    await browser.waitUntil(async () => await use.isEnabled(), {
      timeout: 30000,
    })
    assert.equal(await title.getValue(), 'demo: Sugestão sintética')
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)

nativeTest(
  'bloqueia geração não validada e mantém edição manual',
  async function () {
    this.timeout(180000)
    await $('[data-testid="workspace-open"]').click()
    await $('[data-testid="workspace-trust"]').waitForExist({ timeout: 60000 })
    await answerTrust(true)
    await chooseMenu('Editar', 'settings.ai')
    await $('[data-testid="ai-provider"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="ai-provider"]').selectByAttribute('value', 'claude')
    assert.match(
      await $('[data-testid="ai-tool-status"]').getText(),
      /não foram validadas/,
    )
    await $('[data-testid="ai-save"]').click()
    await $('[data-testid="ai-save"]').waitForExist({ reverse: true })
    await $('[data-tool="ai"]').click()
    await $('[data-testid="ai-preview"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="ai-preview"]').click()
    await $('[data-testid="ai-context"]').waitForDisplayed({ timeout: 30000 })
    assert.equal(await $('[data-testid="ai-generate"]').isEnabled(), false)
    await $('[data-testid="ai-title"]').setValue('Mensagem manual')
    assert.equal(await $('[data-testid="ai-use"]').isEnabled(), true)
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)

fixtureTest(
  'autoriza e coleta pelo ai_start real para ambos os provedores',
  async function () {
    this.timeout(300000)
    assert.ok(sessionPath)
    const manifestPath = process.env.ARP_US5_DESKTOP_MANIFEST!
    const fixture = await loadUs5Fixture(
      manifestPath,
      fileURLToPath(new URL('../../src-tauri/target', import.meta.url)),
    )
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
    }
    const cases: string[] = []
    const record = async (label: string) => {
      cases.push(label)
      await writeFile(
        join(session.base, 'ipc-cases.json'),
        JSON.stringify(cases, null, 2),
      )
    }
    const exists = (path: string) =>
      access(path).then(
        () => true,
        () => false,
      )
    const trust = (id: string, value: 'trusted' | 'untrusted') =>
      invokeForTest('workspace_set_trust', { id, trust: value })
    const save = (id: string, provider: string, model = 'fixture') =>
      invokeForTest('ai_settings_write', {
        workspaceId: id,
        settings: { provider, model },
      })
    const openMain = async () => {
      await $('[data-testid="workspace-open"]').waitForDisplayed({
        timeout: 30000,
      })
      await $('[data-testid="workspace-open"]').click()
      await $('[data-testid="workspace-trust"]').waitForDisplayed({
        timeout: 30000,
      })
      if (await $('[data-testid="trust-dialog"]').isExisting())
        await answerTrust(true)
      const workspace = await invokeForTest<{ id: string }>('workspace_open', {
        startup: true,
      })
      await trust(workspace.id, 'trusted')
      return workspace.id
    }
    let workspaceId = await openMain()
    const main = await browser.getWindowHandle()
    const preview = async () => {
      const reply = await requestAi(workspaceId, { type: 'preview' })
      assert.ok(reply.type === 'preview', JSON.stringify(reply))
      assert.ok(reply.data.generation, JSON.stringify(reply))
      assert.equal(reply.data.generation.version, '1.2.3')
      return reply.data
    }
    const parameters = (context: Awaited<ReturnType<typeof preview>>) => ({
      type: 'generate',
      contextId: context.id,
      permitId: context.generation!.permitId,
      provider: context.generation!.provider,
      model: context.generation!.model,
    })
    const expectError = (
      reply: Awaited<ReturnType<typeof requestAi>>,
      codes: string[],
    ) => {
      assert.ok(reply.type === 'error', JSON.stringify(reply))
      assert.ok(codes.includes(reply.data.code), JSON.stringify(reply))
    }
    const stage = async (text: string) => {
      await writeFile(join(session.repo, 'src/change.php'), text)
      await exec('/usr/bin/git', ['add', '--', 'src/change.php'], {
        cwd: session.repo,
        env: {
          PATH: '/usr/bin:/bin',
          GIT_CONFIG_NOSYSTEM: '1',
          GIT_CONFIG_GLOBAL: '/dev/null',
        },
      })
    }
    for (const provider of ['claude', 'codex'] as const) {
      await save(workspaceId, provider)
      const startedPath = join(fixture.root, 'control', `${provider}-started`)
      const completedPath = join(
        fixture.root,
        'control',
        `${provider}-completed`,
      )
      const pausePath = join(fixture.root, 'control', `${provider}-pause`)
      const reset = async () => {
        for (const path of [startedPath, completedPath, pausePath])
          await rm(path, { force: true })
      }
      const noExec = async () => assert.equal(await exists(startedPath), false)
      await reset()
      const status = await invokeForTest<{ tools: { validated: boolean }[] }>(
        'ai_tools_status',
        { workspaceId },
      )
      assert.ok(status.tools.every((tool) => !tool.validated))
      const invalid = await requestAi(workspaceId, {
        type: 'generate',
        contextId: randomUUID(),
        permitId: randomUUID(),
        provider,
        model: 'fixture',
      })
      expectError(invalid, ['UNAUTHORIZED', 'CONFLICT'])
      await noExec()
      await record(`${provider}:status-alone-does-not-authorize`)
      await assert.rejects(
        startAi(workspaceId, {
          type: 'generate',
          contextId: randomUUID(),
          provider,
          model: 'fixture',
        }),
      )
      await assert.rejects(
        startAi(workspaceId, { type: 'preview', program: '/bin/sh' }),
      )
      await record(
        `${provider}:schema-refuses-missing-permit-and-execution-parameters`,
      )
      for (const mismatch of [
        { provider: provider === 'claude' ? 'codex' : 'claude' },
        { model: 'different' },
      ]) {
        const context = await preview()
        expectError(
          await requestAi(workspaceId, { ...parameters(context), ...mismatch }),
          ['CONFLICT'],
        )
        expectError(await requestAi(workspaceId, parameters(context)), [
          'CONFLICT',
        ])
        await noExec()
        await invokeForTest('ai_discard', {
          workspaceId,
          contextId: context.id,
        })
      }
      await record(`${provider}:selection-mismatch-consumes-attempt`)
      const nonce = await preview()
      expectError(
        await requestAi(workspaceId, {
          ...parameters(nonce),
          permitId: randomUUID(),
        }),
        ['CONFLICT'],
      )
      expectError(await requestAi(workspaceId, parameters(nonce)), ['CONFLICT'])
      await noExec()
      await invokeForTest('ai_discard', { workspaceId, contextId: nonce.id })
      await record(`${provider}:wrong-token-consumes-attempt`)
      const changed = await preview()
      await save(workspaceId, provider, 'changed')
      expectError(await requestAi(workspaceId, parameters(changed)), [
        'CONFLICT',
      ])
      await save(workspaceId, provider)
      await noExec()
      await invokeForTest('ai_discard', { workspaceId, contextId: changed.id })
      await record(`${provider}:saved-selection-rechecked`)
      const aba = await preview()
      await trust(workspaceId, 'untrusted')
      await trust(workspaceId, 'trusted')
      expectError(await requestAi(workspaceId, parameters(aba)), [
        'CONFLICT',
        'UNAUTHORIZED',
      ])
      await noExec()
      await record(`${provider}:trust-generation-refuses-regrant`)
      const staleIndex = await preview()
      await stage(`<?php\n// ${provider} changed staged context\n`)
      expectError(await requestAi(workspaceId, parameters(staleIndex)), [
        'CONFLICT',
      ])
      await noExec()
      await invokeForTest('ai_discard', {
        workspaceId,
        contextId: staleIndex.id,
      })
      await record(`${provider}:index-changed-before-execution`)

      // A real second Tauri window supplies a distinct caller identity and workspace.
      const earlierWindows = new Set(
        (await exec('/usr/bin/wmctrl', ['-lp'])).stdout
          .split('\n')
          .map((line) => line.split(/\s+/)[0]),
      )
      await chooseMenu('Arquivo', 'window.new')
      await browser.waitUntil(
        async () => (await browser.getWindowHandles()).length === 2,
      )
      const second = (await browser.getWindowHandles()).find(
        (handle) => handle !== main,
      )!
      await browser.switchToWindow(second)
      const other = await invokeForTest<{ id: string; label: string }>(
        'workspace_open',
        {},
      )
      await trust(other.id, 'trusted')
      await invokeForTest('file_read', {
        workspaceId: other.id,
        path: 'src/change.php',
      })
      await browser.switchToWindow(main)
      const context = await preview()
      await browser.switchToWindow(second)
      await assert.rejects(startAi(workspaceId, parameters(context)))
      await assert.rejects(
        invokeForTest('ai_discard', { workspaceId, contextId: context.id }),
      )
      await browser.switchToWindow(main)
      const generated = await requestAi(workspaceId, parameters(context))
      assert.ok(generated.type === 'suggestion', JSON.stringify(generated))
      expectError(await requestAi(workspaceId, parameters(context)), [
        'CONFLICT',
      ])
      await invokeForTest('ai_discard', { workspaceId, contextId: context.id })
      await record(`${provider}:cross-window-refused-owner-can-generate-once`)
      await browser.saveScreenshot(
        join(session.base, `${provider}-ipc-generated.png`),
      )

      for (const action of [
        'discard',
        'cancel',
        'revoke',
        'rules',
        'index',
      ] as const) {
        await reset()
        const reviewed = await preview()
        await writeFile(pausePath, 'pause', { mode: 0o600 })
        const running = await startAi(workspaceId, parameters(reviewed))
        await browser.waitUntil(() => exists(startedPath), { timeout: 15000 })
        const pid = Number((await readFile(startedPath, 'utf8')).trim())
        assert.ok(pid > 1)
        if (action === 'discard') {
          await browser.switchToWindow(second)
          await invokeForTest('file_read', {
            workspaceId: other.id,
            path: 'src/change.php',
          })
          await assert.rejects(
            invokeForTest('operation_cancel', {
              workspaceId,
              operationId: running.operationId,
            }),
          )
          assert.equal(await exists(`/proc/${pid}`), true)
          await browser.switchToWindow(main)
          await invokeForTest('ai_discard', {
            workspaceId,
            contextId: reviewed.id,
          })
          await record(
            `${provider}:other-workspace-readable-cannot-cancel-owner`,
          )
        }
        if (action === 'cancel')
          await invokeForTest('operation_cancel', {
            workspaceId,
            operationId: running.operationId,
          })
        if (action === 'revoke') await trust(workspaceId, 'untrusted')
        if (action === 'rules') {
          await mkdir(join(session.repo, '.arp'), { recursive: true })
          await writeFile(
            join(session.repo, '.arp/settings.json'),
            '{"schemaVersion":1,"git":{"aiCommit":{"subjectPrefix":"changed: "}}}',
          )
          await rm(pausePath)
        }
        if (action === 'index') {
          await stage(`<?php\n// ${provider} inflight staged mutation\n`)
          await rm(pausePath)
        }
        const result = await finishAi(running)
        expectError(
          result,
          action === 'rules' || action === 'index'
            ? ['CONFLICT']
            : ['CANCELLED', 'UNAUTHORIZED'],
        )
        await browser.waitUntil(async () => !(await exists(`/proc/${pid}`)), {
          timeout: 10000,
        })
        if (action === 'discard' || action === 'cancel' || action === 'revoke')
          assert.equal(await exists(completedPath), false)
        if (action === 'revoke') await trust(workspaceId, 'trusted')
        if (action === 'rules')
          await rm(join(session.repo, '.arp/settings.json'))
        if (action !== 'discard' && action !== 'revoke')
          await invokeForTest('ai_discard', {
            workspaceId,
            contextId: reviewed.id,
          })
        await record(
          `${provider}:inflight-${action}-collected-no-usable-late-answer`,
        )
      }
      await reset()
      await browser.switchToWindow(second)
      const otherPreview = await requestAi(other.id, { type: 'preview' })
      assert.ok(
        otherPreview.type === 'preview' && otherPreview.data.generation,
        JSON.stringify(otherPreview),
      )
      await writeFile(pausePath, 'pause', { mode: 0o600 })
      await startAi(other.id, parameters(otherPreview.data))
      await browser.waitUntil(() => exists(startedPath), { timeout: 15000 })
      const closingWindowPid = Number(
        (await readFile(startedPath, 'utf8')).trim(),
      )
      await browser.switchToWindow(main)
      await invokeForTest('file_read', { workspaceId, path: 'src/change.php' })
      // WebDriver closes a WebKit page directly; send the actual window-manager
      // close request so the same Tauri CloseRequested path used by the user runs.
      const processStat = await readFile(
        `/proc/${closingWindowPid}/stat`,
        'utf8',
      )
      const parentPid = processStat
        .slice(processStat.lastIndexOf(')') + 2)
        .split(' ')[1]!
      const windows = (await exec('/usr/bin/wmctrl', ['-lp'])).stdout.split(
        '\n',
      )
      const matching = windows
        .map((line) => line.match(/^(\S+)\s+\S+\s+(\d+)\s+\S+\s+(.*)$/))
        .filter(
          (match) =>
            match &&
            match[2] === parentPid &&
            !earlierWindows.has(match[1]) &&
            match[3]!.includes('FIXTURE US5') &&
            match[3]!.includes(other.label),
        )
      assert.equal(
        matching.length,
        1,
        'native fixture window must be identified uniquely',
      )
      await exec('/usr/bin/wmctrl', ['-ic', matching[0]![1]!])
      await browser.switchToWindow(main)
      await browser.waitUntil(
        async () => !(await exists(`/proc/${closingWindowPid}`)),
        { timeout: 10000 },
      )
      await record(
        `${provider}:native-window-close-collects-other-workspace-remains-usable`,
      )
      await reset()
      const closing = await preview()
      await writeFile(pausePath, 'pause', { mode: 0o600 })
      const running = await startAi(workspaceId, parameters(closing))
      await browser.waitUntil(() => exists(startedPath), { timeout: 15000 })
      const pid = Number((await readFile(startedPath, 'utf8')).trim())
      await invokeForTest('workspace_close', { id: workspaceId })
      expectError(await finishAi(running), ['CANCELLED', 'UNAUTHORIZED'])
      await browser.waitUntil(async () => !(await exists(`/proc/${pid}`)), {
        timeout: 10000,
      })
      await record(`${provider}:workspace-close-collects-generation`)
      await reset()
      if (provider === 'claude') {
        await browser.refresh()
        workspaceId = await openMain()
      }
    }
  },
)
