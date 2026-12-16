import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { isAbsolute, join } from 'node:path'

const paths = [
  process.env.ARP_WINDOW_SESSION_1,
  process.env.ARP_WINDOW_SESSION_2,
]
const nativeTest = paths.every(Boolean) ? it : it.skip

nativeTest(
  'mantém terminais de dois workspaces isolados ao fechar um deles',
  async function () {
    this.timeout(300000)
    const sessions = await Promise.all(
      paths.map(async (path) => {
        assert.ok(path)
        const session = JSON.parse(await readFile(path, 'utf8')) as {
          base: string
          repo: string
          marker: string
        }
        assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
        assert.ok(isAbsolute(session.repo))
        assert.equal(session.repo, join(session.base, 'repo'))
        assert.ok(
          (await readFile(join(session.repo, 'src/demo.php'), 'utf8')).includes(
            session.marker,
          ),
        )
        return session
      }),
    )
    assert.notEqual(sessions[0]!.repo, sessions[1]!.repo)

    const first = (await browser.getWindowHandles())[0]!
    await $('[data-testid="new-window"]').click()
    await browser.waitUntil(
      async () => (await browser.getWindowHandles()).length === 2,
    )
    const second = (await browser.getWindowHandles()).find(
      (handle) => handle !== first,
    )!

    for (const [index, handle] of [first, second].entries()) {
      await browser.switchToWindow(handle)
      await $('[data-testid="workspace-open"]').click()
      console.log(`Janela ${index + 1}: selecione ${sessions[index]!.repo}`)
      await browser.waitUntil(
        async () => await $('[data-testid="workspace-close"]').isExisting(),
        {
          timeout: 180000,
        },
      )
      await $('#relative-file-path').setValue('src/demo.php')
      await $('button=Abrir arquivo').click()
      try {
        await browser.waitUntil(
          async () =>
            (
              await browser.execute(
                () =>
                  document.querySelector('[data-testid="editor-buffer"]')
                    ?.textContent ?? '',
              )
            ).includes(sessions[index]!.marker),
          { timeout: 15000 },
        )
      } catch (error) {
        console.log(
          'Diagnóstico da abertura:',
          JSON.stringify(
            await browser.execute(() => ({
              editorPresent: Boolean(
                document.querySelector('[data-testid="editor-buffer"]'),
              ),
              marker:
                document
                  .querySelector('[data-testid="editor-buffer"]')
                  ?.textContent?.match(/ARP_POC_SENTINEL_[0-9a-f]{32}/)?.[0] ??
                null,
              messages: Array.from(
                document.querySelectorAll('p[role="status"]'),
              ).map((element) => element.textContent),
            })),
          ),
        )
        throw error
      }
      await $('[data-testid="workspace-trust"]').click()
      if (process.env.ARP_TEST_LANGUAGE_ISOLATION === '1') {
        await browser.waitUntil(
          async () => {
            const status = await browser.execute(
              () =>
                document
                  .querySelector('[data-testid="php-diagnostics"]')
                  ?.textContent?.trim() ?? '',
            )
            return index === 0
              ? /^0 diagnóstico/.test(status)
              : /^[1-9]\d* diagnóstico/.test(status)
          },
          {
            timeout: 60000,
            timeoutMsg: `Diagnóstico esperado não chegou à janela ${index + 1}`,
          },
        )
      }
      await $('[data-tool="terminal"]').click()
      await $('[data-testid="terminal-open"]').waitForEnabled()
      await $('[data-testid="terminal-open"]').click()
      await $('.xterm').waitForDisplayed()
      await $('[data-testid="terminal-host"]').click()
      await browser.keys(`printf 'WORKSPACE_${index + 1}_READY\\n'\n`)
      await browser.waitUntil(async () =>
        (await $('.xterm-rows').getText()).includes(
          `WORKSPACE_${index + 1}_READY`,
        ),
      )
    }

    await browser.switchToWindow(first)
    if (process.env.ARP_TEST_LANGUAGE_ISOLATION === '1') {
      const status = await browser.execute(
        () =>
          document
            .querySelector('[data-testid="php-diagnostics"]')
            ?.textContent?.trim() ?? '',
      )
      assert.match(status, /^0 diagnóstico/)
      await browser.switchToWindow(first)
    }
    await $('[data-testid="workspace-close"]').click()
    await $('[data-testid="workspace-open"]').waitForDisplayed()
    await browser.switchToWindow(second)
    assert.ok(
      (
        await browser.execute(
          () =>
            document.querySelector('[data-testid="editor-buffer"]')
              ?.textContent ?? '',
        )
      ).includes(sessions[1]!.marker),
    )
    await $('[data-testid="terminal-host"]').click()
    await browser.keys("printf '%s%s\\n' SECOND_ ACTIVE\n")
    try {
      await browser.waitUntil(async () =>
        (await $('.xterm-rows').getText()).includes('SECOND_ACTIVE'),
      )
    } catch (error) {
      console.log(
        'Diagnóstico do segundo terminal:',
        JSON.stringify(
          await browser.execute(() => ({
            rows: document.querySelector('.xterm-rows')?.textContent,
            focused: document.activeElement?.className,
            statuses: Array.from(
              document.querySelectorAll('p[role="status"]'),
            ).map((element) => element.textContent),
          })),
        ),
      )
      throw error
    }
    await $('[data-testid="workspace-close"]').click()
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
