import { answerTrust, chooseMenu, expectRememberedTrust, gitTab } from './menu'
import { $, $$, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { lstat, readFile, realpath, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { promisify } from 'node:util'

const sessionPath = process.env.ARP_DESKTOP_SESSION
const desktopTest = sessionPath ? it : it.skip
const exec = promisify(execFile)

desktopTest(
  'compara os lados staged e unstaged sem alterar o repositório',
  async function () {
    this.timeout(120000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      marker: string
    }
    assert.match(session.base, /^\/tmp\/arp-poc-validation-[^/]+$/)
    assert.equal(session.repo, join(session.base, 'repo'))
    assert.equal(await realpath(session.repo), session.repo)
    assert.ok((await lstat(join(session.repo, '.git'))).isDirectory())
    assert.match(session.marker, /^ARP_POC_SENTINEL_[a-f0-9]+$/)
    assert.ok(
      (await readFile(join(session.repo, 'src/demo.php'), 'utf8')).includes(
        session.marker,
      ),
    )
    const file = join(session.repo, 'src/change.php')
    assert.ok((await lstat(file)).isFile())
    const unstagedText = '<?php\n// ARP_UNSTAGED_VISUAL\n'
    await writeFile(file, unstagedText, 'utf8')
    const git = async (...args: string[]) =>
      (
        await exec('/usr/bin/git', ['-C', session.repo, ...args], {
          timeout: 30000,
          env: {
            PATH: '/usr/bin:/bin',
            GIT_CONFIG_NOSYSTEM: '1',
            GIT_CONFIG_GLOBAL: '/dev/null',
          },
        })
      ).stdout
    const stagedBefore = await git('show', ':src/change.php')
    assert.ok(stagedBefore.includes('staged change for local preview'))
    const indexPath = join(session.repo, '.git/index')
    const headBefore = await git('rev-parse', 'HEAD')
    await $('[data-testid="workspace-open"]').click()
    await answerTrust(true)
    await $('[data-tool="git"]').click()
    await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="git-status"]').click()
    await browser.waitUntil(
      async () =>
        (await $('section[aria-label="Git"]').getText()).includes(
          'src/change.php',
        ),
      { timeout: 30000 },
    )
    // Status may refresh Git's stat cache before the comparison under test.
    const indexBefore = await readFile(indexPath)
    const stagedRows = await $$('[data-testid="git-staged-files"] li')
    let stagedRow: (typeof stagedRows)[number] | undefined
    for (const candidate of stagedRows) {
      if ((await candidate.getText()).includes('src/change.php'))
        stagedRow = candidate
    }
    const unstagedRows = await $$('[data-testid="git-unstaged-files"] li')
    let unstagedRow: (typeof unstagedRows)[number] | undefined
    for (const candidate of unstagedRows) {
      if ((await candidate.getText()).includes('src/change.php'))
        unstagedRow = candidate
    }
    assert.ok(stagedRow)
    assert.ok(unstagedRow)
    await gitTab('Alterações')
    await stagedRow.$('button[title="Comparar selecionado"]').click()
    await browser.waitUntil(
      async () => {
        const panel = await $('[data-testid="git-file-comparison"]').getText()
        return !panel.includes('Carregando comparação Git…')
      },
      { timeout: 30000 },
    )
    assert.equal(
      await $(
        '[data-testid="git-file-comparison"] [role="alert"]',
      ).isExisting(),
      false,
      await $('[data-testid="git-file-comparison"]').getText(),
    )
    // Native scroll: WebdriverIO's wheel action would scroll Monaco's own lines instead.
    await browser.execute(() =>
      document
        .querySelector('[data-testid="git-comparison-editor"]')
        ?.scrollIntoView({ block: 'nearest' }),
    )
    const visualText = async (side = '') =>
      browser.execute(
        (selector) =>
          (document.querySelector(selector)?.textContent ?? '').replaceAll(
            '\u00a0',
            ' ',
          ),
        `[data-testid="git-comparison-editor"]${side ? ` .${side}-in-monaco-diff-editor .view-lines` : ''}`,
      )
    await browser.waitUntil(
      async () => {
        return (
          (await visualText('original')).includes('baseline') &&
          (await visualText('modified')).includes(
            'staged change for local preview',
          )
        )
      },
      {
        timeout: 30000,
        timeoutMsg: 'Comparação staged não exibiu os dois lados esperados.',
      },
    )
    await gitTab('Alterações')
    await unstagedRow.$('button[title="Comparar não selecionado"]').click()
    await browser.waitUntil(
      async () => {
        return (
          (await visualText('original')).includes(
            'staged change for local preview',
          ) && (await visualText('modified')).includes('ARP_UNSTAGED_VISUAL')
        )
      },
      {
        timeout: 30000,
        timeoutMsg: 'Comparação unstaged não exibiu os dois lados esperados.',
      },
    )
    const comparison = $('[data-testid="git-comparison-editor"]')
    const visibleBefore = await visualText()
    for (const side of ['original', 'modified']) {
      // First line: the centre of .view-lines can sit below the panel and force a scroll.
      await comparison
        .$$(`.${side}-in-monaco-diff-editor .view-line`)[0]
        .click()
      await browser.keys('X')
      assert.equal(await visualText(), visibleBefore)
    }
    assert.equal(await readFile(file, 'utf8'), unstagedText)
    assert.equal(await git('show', ':src/change.php'), stagedBefore)
    assert.deepEqual(await readFile(indexPath), indexBefore)
    assert.equal(await git('rev-parse', 'HEAD'), headBefore)
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-testid="git-file-comparison"]').waitForExist({
      reverse: true,
    })
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
    assert.equal(
      await $('[data-testid="git-file-comparison"]').isExisting(),
      false,
    )
    await $('[data-testid="git-status"]').click()
    await browser.waitUntil(
      async () =>
        (await $('section[aria-label="Git"]').getText()).includes(
          'src/change.php',
        ),
      { timeout: 30000 },
    )
    const refreshedStagedRows = await $$('[data-testid="git-staged-files"] li')
    const refreshedStagedRow = await (async () => {
      for (const candidate of refreshedStagedRows)
        if ((await candidate.getText()).includes('src/change.php'))
          return candidate
      return undefined
    })()
    const refreshedUnstagedRows = await $$(
      '[data-testid="git-unstaged-files"] li',
    )
    const refreshedUnstagedRow = await (async () => {
      for (const candidate of refreshedUnstagedRows)
        if ((await candidate.getText()).includes('src/change.php'))
          return candidate
      return undefined
    })()
    assert.ok(refreshedStagedRow)
    assert.ok(refreshedUnstagedRow)
    await gitTab('Alterações')
    await refreshedStagedRow.$('button[title="Comparar selecionado"]').click()
    await browser.waitUntil(
      async () => (await visualText('original')).includes('baseline'),
      { timeout: 30000 },
    )
    await $('button=Fechar comparação Git').click()
    await $('[data-testid="git-file-comparison"]').waitForExist({
      reverse: true,
    })
    await gitTab('Alterações')
    await refreshedUnstagedRow
      .$('button[title="Comparar não selecionado"]')
      .click()
    await browser.waitUntil(
      async () =>
        (await visualText('modified')).includes('ARP_UNSTAGED_VISUAL'),
      { timeout: 30000 },
    )
    const indexBeforeBranches = await readFile(indexPath)
    await $('[data-testid="git-branches-open"]').click()
    await $('[data-testid="git-branch-comparison"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-branch-left"]').selectByVisibleText('main')
    await $('[data-testid="git-branch-right"]').selectByVisibleText(
      'feature-preview',
    )
    await $('[data-testid="git-branch-compare"]').click()
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="git-commit-files"]').getText()).includes(
          'src/branch-preview.php',
        ),
      { timeout: 30000 },
    )
    const branchRows = await $$('[data-testid="git-commit-files"] li')
    const branchRowsText: string[] = []
    for (const row of branchRows) branchRowsText.push(await row.getText())
    assert.ok(branchRowsText.some((text) => text.includes('D .gitignore')))
    assert.ok(
      branchRowsText.some((text) => text.includes('A src/merge-preview.php')),
    )
    assert.ok(
      branchRowsText.some((text) =>
        text.includes('R100 src/renamed-change.php'),
      ),
    )
    const addedFileRow =
      branchRows[
        branchRowsText.findIndex((text) =>
          text.includes('src/branch-preview.php'),
        )
      ]
    assert.ok(addedFileRow)
    await addedFileRow.$('button=Comparar arquivo').click()
    await $('[data-testid="git-branch-file-editor"]').waitForDisplayed({
      timeout: 30000,
    })
    const branchVisualText = (side: string) =>
      browser.execute(
        (selector) =>
          (document.querySelector(selector)?.textContent ?? '').replaceAll(
            '\u00a0',
            ' ',
          ),
        `[data-testid="git-branch-file-editor"] .${side}-in-monaco-diff-editor .view-lines`,
      )
    await browser.waitUntil(
      async () =>
        (await branchVisualText('modified')).includes(
          'branch tip comparison preview',
        ),
      { timeout: 30000 },
    )
    assert.deepEqual(await readFile(indexPath), indexBeforeBranches)
    assert.equal(await git('rev-parse', 'HEAD'), headBefore)
    const featureTree = (
      await git('rev-parse', 'refs/heads/feature-preview^{tree}')
    ).trim()
    const advancedFeature = (
      await git(
        'commit-tree',
        featureTree,
        '-p',
        headBefore.trim(),
        '-m',
        'advance branch after listing',
      )
    ).trim()
    await git('branch', '--force', 'feature-preview', advancedFeature)
    await $('[data-testid="git-branch-compare"]').click()
    await browser.waitUntil(
      async () =>
        (
          await $(
            '[data-testid="git-branch-comparison"] [role="alert"]',
          ).getText()
        ).length > 0,
      { timeout: 30000, timeoutMsg: 'Ref alterada deve invalidar a sessão.' },
    )
    await $('[data-testid="git-branch-comparison"]')
      .$('button=Atualizar branches')
      .click()
    await browser.waitUntil(
      async () =>
        !(await $('[data-testid="git-branch-comparison"]').getText()).includes(
          'Carregando branches locais',
        ),
      { timeout: 30000 },
    )
    await $('[data-testid="git-branch-left"]').selectByVisibleText('main')
    await $('[data-testid="git-branch-right"]').selectByVisibleText(
      'feature-preview',
    )
    await $('[data-testid="git-branch-compare"]').click()
    await browser.waitUntil(
      async () =>
        !(await $('[data-testid="git-branch-comparison"]').getText()).includes(
          'Carregando comparação somente leitura',
        ),
      { timeout: 30000 },
    )
    assert.equal(
      await $(
        '[data-testid="git-branch-comparison"] [role="alert"]',
      ).isExisting(),
      false,
      await $('[data-testid="git-branch-comparison"]').getText(),
    )
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-testid="git-branch-comparison"]').waitForExist({
      reverse: true,
    })
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
    assert.equal(
      await $('[data-testid="git-branch-comparison"]').isExisting(),
      false,
      'revogar confiança fecha e descarta a comparação de branches',
    )
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed({
      timeout: 15000,
    })
    assert.equal(
      await $('[data-testid="git-file-comparison"]').isExisting(),
      false,
    )
    assert.deepEqual(await readFile(indexPath), indexBefore)
    assert.equal(await readFile(file, 'utf8'), unstagedText)
    assert.equal(await git('rev-parse', 'HEAD'), headBefore)

    await git('reset', '--hard', 'HEAD')
    await git('clean', '-fd')
    const mainBeforeMutations = (await git('rev-parse', 'HEAD')).trim()
    await $('[data-testid="workspace-open"]').click()
    await expectRememberedTrust()
    await $('[data-tool="git"]').click()
    await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="git-branches-open"]').click()
    await $('[data-testid="git-branch-comparison"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-branch-create-name"]').setValue(
      'desktop-created',
    )
    await $('[data-testid="git-branch-create-base"]').selectByVisibleText(
      'main (atual)',
    )
    await $('[data-testid="git-branch-create-preview"]').click()
    await $(
      '[data-testid="git-branch-mutation-confirmation"]',
    ).waitForDisplayed({
      timeout: 30000,
    })
    assert.ok(
      (
        await $('[data-testid="git-branch-mutation-confirmation"]').getText()
      ).includes('desktop-created'),
    )
    await $('[data-testid="git-branch-mutation-confirm"]').click()
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="git-branch-comparison"]').getText()).includes(
          'desktop-created',
        ),
      { timeout: 30000 },
    )
    await $('[data-testid="git-branch-right"]').waitForEnabled({
      timeout: 30000,
    })
    assert.equal((await git('rev-parse', 'HEAD')).trim(), mainBeforeMutations)
    assert.equal(
      (await git('rev-parse', 'refs/heads/desktop-created')).trim(),
      mainBeforeMutations,
    )

    await $('[data-testid="git-branch-right"]').selectByVisibleText(
      'feature-preview',
    )
    await $('[data-testid="git-branch-switch-preview"]').click()
    await $(
      '[data-testid="git-branch-mutation-confirmation"]',
    ).waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-branch-mutation-confirm"]').click()
    await browser.waitUntil(
      async () =>
        (await git('branch', '--show-current')).trim() === 'feature-preview',
      { timeout: 30000 },
    )
    // git status below may rewrite .git/index; let the panel finish reloading first.
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="git-branch-create-base"]').getText()).includes(
          'feature-preview (atual)',
        ),
      { timeout: 30000 },
    )
    assert.equal(await git('status', '--porcelain=v1'), '')

    const cleanFeatureFile = await readFile(join(session.repo, 'src/demo.php'))
    await writeFile(
      join(session.repo, 'src/demo.php'),
      Buffer.concat([
        cleanFeatureFile,
        Buffer.from('\n// dirty switch guard\n'),
      ]),
    )
    await $('[data-testid="git-branch-right"]').selectByVisibleText('main')
    await $('[data-testid="git-branch-switch-preview"]').click()
    await browser.waitUntil(
      async () =>
        (
          await $(
            '[data-testid="git-branch-comparison"] [role="alert"]',
          ).getText()
        ).includes('worktree limpo'),
      {
        timeout: 30000,
        timeoutMsg: `Resposta ao worktree modificado: ${await $(
          '[data-testid="git-branch-comparison"]',
        ).getText()}`,
      },
    )
    assert.equal(
      await $('[data-testid="git-branch-mutation-confirmation"]').isExisting(),
      false,
    )
    assert.equal(
      (await git('branch', '--show-current')).trim(),
      'feature-preview',
    )
    await writeFile(join(session.repo, 'src/demo.php'), cleanFeatureFile)
    await $('[data-testid="git-branch-switch-preview"]').click()
    await $(
      '[data-testid="git-branch-mutation-confirmation"]',
    ).waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-branch-mutation-confirm"]').click()
    await browser.waitUntil(
      async () => (await git('branch', '--show-current')).trim() === 'main',
      { timeout: 30000 },
    )
    assert.equal(await git('status', '--porcelain=v1'), '')
    assert.equal((await git('rev-parse', 'HEAD')).trim(), mainBeforeMutations)

    await git('switch', '-c', 'conflict-incoming')
    await writeFile(
      join(session.repo, 'src/demo.php'),
      '<?php\n// incoming side\n',
    )
    await git('add', 'src/demo.php')
    await git('commit', '-m', 'incoming conflict side')
    await git('switch', 'main')
    await writeFile(
      join(session.repo, 'src/demo.php'),
      '<?php\n// local side\n',
    )
    await git('add', 'src/demo.php')
    await git('commit', '-m', 'local conflict side')
    await exec(
      '/usr/bin/git',
      ['-C', session.repo, 'merge', 'conflict-incoming'],
      {
        timeout: 30000,
        env: {
          PATH: '/usr/bin:/bin',
          GIT_CONFIG_NOSYSTEM: '1',
          GIT_CONFIG_GLOBAL: '/dev/null',
        },
      },
    ).then(
      () => assert.fail('A fixture deve produzir um conflito de conteúdo.'),
      () => undefined,
    )
    // The panel may still be reloading branches after the previous mutation.
    await $('[data-testid="git-status"]').waitForEnabled({ timeout: 30000 })
    await $('[data-testid="git-status"]').click()
    await browser.waitUntil(
      async () =>
        (await $('section[aria-label="Git"]').getText()).includes(
          'src/demo.php',
        ),
      { timeout: 30000 },
    )
    await $('[data-testid="git-conflicts-open"]').click()
    await $('[data-testid="git-conflict-list"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-conflict-list"] button').click()
    await $('[data-testid="git-conflict-editor"]').waitForDisplayed({
      timeout: 30000,
    })
    await browser.execute((text) => {
      const editor = document.querySelector<HTMLTextAreaElement>(
        '[data-testid="git-conflict-editor"] textarea',
      )
      if (!editor) throw new Error('Editor de resolução não encontrado.')
      editor.value = text
      editor.dispatchEvent(new Event('input', { bubbles: true }))
    }, '<?php\n// resolved by ArP\n')
    assert.equal(
      await $('[data-testid="git-conflict-editor"] textarea').getValue(),
      '<?php\n// resolved by ArP\n',
    )
    await $('[data-testid="git-conflict-editor"]')
      .$('button=Preparar resolução')
      .click()
    await $('[data-testid="git-conflict-confirmation"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="git-conflict-confirm"]').click()
    await browser.waitUntil(
      async () => (await git('ls-files', '--unmerged')) === '',
      { timeout: 30000 },
    )
    assert.equal(
      await git('show', ':src/demo.php'),
      '<?php\n// resolved by ArP\n',
    )
    assert.equal(
      await readFile(join(session.repo, 'src/demo.php'), 'utf8'),
      '<?php\n// resolved by ArP\n',
    )
    await chooseMenu('Arquivo', 'project.close')
  },
)
