import { chooseMenu } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { lstat, readFile, realpath } from 'node:fs/promises'
import { join } from 'node:path'
import { promisify } from 'node:util'

const sessionPath = process.env.ARP_DESKTOP_HISTORY_SESSION
const desktopTest = sessionPath ? it : it.skip
const exec = promisify(execFile)
const historySelector = '[data-testid="git-history"]'

desktopTest(
  'pagina o histórico do HEAD com merge sem mudar o repositório',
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
    const demoFile = join(session.repo, 'src/demo.php')
    const fileBefore = await readFile(demoFile)
    assert.ok(fileBefore.includes(Buffer.from(session.marker)))

    const git = async (...args: string[]) =>
      (
        await exec(
          '/usr/bin/git',
          ['-C', session.repo, '-c', 'core.hooksPath=/dev/null', ...args],
          {
            timeout: 10000,
            env: {
              PATH: '/usr/bin:/bin',
              GIT_CONFIG_NOSYSTEM: '1',
              GIT_CONFIG_GLOBAL: '/dev/null',
              GIT_AUTHOR_NAME: 'ArP Demo',
              GIT_AUTHOR_EMAIL: 'arp-demo@example.invalid',
              GIT_COMMITTER_NAME: 'ArP Demo',
              GIT_COMMITTER_EMAIL: 'arp-demo@example.invalid',
            },
          },
        )
      ).stdout.trim()
    const baseline = await git('rev-parse', '--verify', 'HEAD')
    assert.equal(
      await git('rev-list', '--count', 'HEAD'),
      '1',
      'Use uma fixture de demonstração nova.',
    )
    const tree = await git('rev-parse', 'HEAD^{tree}')
    const side = await git(
      'commit-tree',
      tree,
      '-p',
      baseline,
      '-m',
      'ARP_HISTORY_SIDE',
    )
    let main = baseline
    for (let index = 0; index < 51; index++) {
      main = await git(
        'commit-tree',
        tree,
        '-p',
        main,
        '-m',
        `ARP_HISTORY_MAIN_${index}`,
      )
    }
    const head = await git(
      'commit-tree',
      tree,
      '-p',
      main,
      '-p',
      side,
      '-m',
      'ARP_HISTORY_MERGE',
    )
    await git('update-ref', 'HEAD', head, baseline)
    const indexPath = join(session.repo, '.git/index')
    const indexBefore = await readFile(indexPath)
    const expected = new Set((await git('rev-list', 'HEAD')).split('\n'))
    assert.equal(expected.size, 54)

    await $('[data-testid="workspace-open"]').click()
    await $('[data-testid="workspace-trust"]').waitForDisplayed({
      timeout: 30000,
    })
    await $('[data-testid="workspace-trust"]').click()
    await $('[data-tool="git"]').click()
    const opener = $('[data-testid="git-history-open"]')
    await opener.waitForEnabled({ timeout: 30000 })
    await opener.click()
    const history = $(historySelector)
    async function page(number: number) {
      await history.waitForDisplayed({ timeout: 30000 })
      const alert = history.$('[role="alert"]')
      await browser.waitUntil(
        async () =>
          (await alert.isExisting()) ||
          (await history.getText()).includes(`Página ${number}`),
        { timeout: 30000 },
      )
      if (await alert.isExisting()) assert.fail(await alert.getText())
      return browser.execute(
        (selector) =>
          Array.from(
            document.querySelectorAll(
              `${selector} .commit-row details > p:first-of-type code`,
            ),
            (node) => node.textContent ?? '',
          ),
        historySelector,
      )
    }
    const first = await page(1)
    assert.equal(first.length, 50)
    assert.equal(first[0], head)
    const merge = history.$('.commit-row:first-child')
    assert.equal((await merge.$$('svg line')).length, 2)
    await merge.$('summary').click()
    const parents = await merge.$$('[aria-label="Commits pais"] li')
    assert.deepEqual(await parents.map((item) => item.getText()), [main, side])
    await history.$('button=Próxima página').click()
    const second = await page(2)
    assert.equal(second.length, 4)
    assert.deepEqual(new Set([...first, ...second]), expected)
    assert.equal(await history.$('button=Próxima página').isExisting(), false)

    await history.$('button=Atualizar histórico').click()
    assert.deepEqual(await page(1), first)
    await history.$('button=Fechar histórico').click()
    await history.waitForExist({ reverse: true })
    await opener.click()
    assert.deepEqual(await page(1), first)
    await $('[data-testid="workspace-trust"]').click()
    await history.waitForExist({ reverse: true })
    assert.equal(await opener.isEnabled(), false)
    assert.equal(await git('rev-parse', 'HEAD'), head)
    assert.deepEqual(await readFile(indexPath), indexBefore)
    assert.deepEqual(await readFile(demoFile), fileBefore)

    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed({
      timeout: 15000,
    })
  },
)
