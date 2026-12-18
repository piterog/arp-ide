import { answerTrust, chooseMenu, gitTab } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const sessionPath = process.env.ARP_WORKBENCH_SESSION
const desktopTest = sessionPath ? it : it.skip
const buffer =
  '.editor-panel:not([style*="display: none"]) [data-testid="editor-buffer"]'

desktopTest(
  'preserva abas, compara arquivos e confirma só a seleção revisada',
  async function () {
    this.timeout(120000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      marker: string
    }
    assert.match(session.base, /^\/tmp\/arp-poc-validation-[\w-]+$/)
    assert.equal(session.repo, join(session.base, 'repo'))
    assert.match(session.marker, /^ARP_POC_SENTINEL_[a-f0-9]+$/)
    const source = join(session.repo, 'src/demo.php')
    const other = join(session.repo, 'src/change.php')
    const initial = await readFile(source)
    assert.ok(initial.includes(session.marker))
    assert.equal(
      await readFile(other, 'utf8'),
      '<?php\n// staged change for local preview\n',
    )
    await $('[data-testid="workspace-open"]').click()
    const close = $('[data-testid="workspace-trust"]')
    await close.waitForDisplayed({ timeout: 15000 })
    await answerTrust(false)
    await $('[data-path="src"]').waitForDisplayed()
    await $('[data-path="src"]').click()
    await $('[data-path="src/demo.php"]').waitForDisplayed()
    await $('[data-path="src/demo.php"]').click()
    await browser.waitUntil(
      async () => (await $(buffer).getText()).includes(session.marker),
      { timeout: 15000 },
    )
    async function append(text: string) {
      await $(buffer).click()
      await browser.keys(['\uE009', '\uE010', '\uE000'])
      await browser.keys('\uE007')
      await browser.keys('# ' + text)
    }
    await append('edit A')
    const dirty = $('[data-testid="workspace-dirty"]')
    await dirty.waitForDisplayed()
    await $('[data-tool="search"]').click()
    await $('[data-testid="search-query"]').waitForDisplayed()
    await $('[data-testid="search-query"]').setValue(
      'staged change for local preview',
    )
    await $('[data-testid="search-start"]').click()
    await $('button=src/change.php:2').waitForDisplayed()
    await $('button=src/change.php:2').click()
    await $(
      'button[aria-label="src/change.php"][aria-current]',
    ).waitForDisplayed()
    await $('[data-tool="search"]').click()
    await append('edit B')
    await browser.keys(['\uE009', 's', '\uE000'])
    await browser.waitUntil(async () =>
      (await readFile(other, 'utf8')).includes('edit B'),
    )
    assert.deepEqual(await readFile(source), initial)
    await chooseMenu('Arquivo', 'project.close')
    await browser.saveScreenshot(join(session.base, 'workbench.png'))
    await browser.waitUntil(async () =>
      (
        await $('.project-info [role="status"]').getAttribute('title')
      )?.includes('Salve as abas'),
    )
    await browser.keys(['\uE009', 'p', '\uE000'])
    await $('[aria-label="Buscar arquivos e abas"]').waitForDisplayed()
    await $('[aria-label="Buscar arquivos e abas"]').setValue('demo.php')
    await browser.keys('\uE007')
    await $(
      'button[aria-label="src/demo.php"][aria-current]',
    ).waitForDisplayed()
    await dirty.waitForDisplayed()
    await $(
      '.editor-panel:not([style*="display: none"]) [data-testid="editor-save"]',
    ).click()
    await dirty.waitForExist({ reverse: true })
    const saved = await readFile(source)
    assert.ok(saved.includes('edit A'))
    assert.deepEqual([...saved.subarray(0, 3)], [239, 187, 191])
    assert.ok(!saved.toString().replaceAll('\r\n', '').includes('\n'))
    await chooseMenu('Editar', 'settings.open')
    const size = $('dialog.preferences label:nth-of-type(2) select')
    await size.selectByVisibleText('18 px')
    const fontSize = () =>
      browser.execute(() => {
        const lines = document.querySelector(
          '.editor-panel:not([style*="display: none"]) .view-lines',
        )
        return lines && getComputedStyle(lines).fontSize
      })
    await browser.waitUntil(async () => (await fontSize()) === '18px')
    await $('button=Restaurar padrões').click()
    await browser.waitUntil(async () => (await fontSize()) === '14px')
    await $('button=Concluir').click()
    await $('button[aria-label="Fechar src/demo.php"]').click()
    await $('button[aria-label="src/demo.php"]').waitForExist({ reverse: true })
    await browser.keys(['\uE009', 'e', '\uE000'])
    const recent = $('dialog.quick-open input')
    await recent.waitForDisplayed()
    await recent.setValue('demo.php')
    await browser.keys('\uE007')
    await $(
      'button[aria-label="src/demo.php"][aria-current]',
    ).waitForDisplayed()
    await browser.waitUntil(async () =>
      (await $(buffer).getText()).includes('edit A'),
    )
    await chooseMenu('Arquivo', 'files.clearRecent')
    await chooseMenu('Arquivo', 'files.recent')
    assert.match(
      await $('dialog.quick-open [role="status"]').getText(),
      /Nenhum arquivo recente/,
    )
    await $('dialog.quick-open button[aria-label^="Fechar"]').click()
    await $('[data-path="src/demo.php"]').click()
    await $('button=Selecionar para comparar').click()
    await $('[data-path="src/change.php"]').click()
    await $('button=Comparar arquivos').click()
    await $('[data-testid="file-comparison"]').waitForDisplayed({
      timeout: 15000,
    })
    await $('button=Voltar ao editor').click()
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-tool="git"]').click()
    await $('[data-testid="git-status"]').waitForEnabled()
    await $('[data-testid="git-status"]').click()
    const remove = $(
      '//ul[@data-testid="git-staged-files"]/li[contains(code,".env")]/button[1]',
    )
    await remove.waitForEnabled()
    await remove.click()
    await remove.waitForExist({ reverse: true })
    await $('[data-testid="git-review-open"]').waitForEnabled()
    await $('[data-testid="git-review-open"]').click()
    const review = $('[data-testid="git-review-diff"]')
    await review.waitForDisplayed()
    const diff = await review.getText()
    assert.ok(diff.includes('staged change for local preview'))
    assert.ok(!diff.includes('.env') && !diff.includes('edit B'))
    await gitTab('Alterações')
    await $('[data-testid="git-message"]').setValue('demo: seleção revisada')
    await $('[data-testid="git-commit"]').click()
    await browser.waitUntil(async () =>
      (await $('section[aria-label="Git"]').getText()).includes(
        'criado localmente',
      ),
    )
    const git = async (...args: string[]) =>
      (
        await promisify(execFile)('/usr/bin/git', args, {
          cwd: session.repo,
          env: {
            PATH: '/usr/bin:/bin',
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
          },
        })
      ).stdout
    assert.equal(
      (
        await git('diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD')
      ).trim(),
      'src/change.php',
    )
    assert.equal(
      await git('show', 'HEAD:src/change.php'),
      '<?php\n// staged change for local preview\n',
    )
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
