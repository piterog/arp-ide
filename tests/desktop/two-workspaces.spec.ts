import { answerTrust, chooseMenu, openPath } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile, writeFile } from 'node:fs/promises'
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
    await chooseMenu('Arquivo', 'window.new')
    await browser.waitUntil(
      async () => (await browser.getWindowHandles()).length === 2,
    )
    const second = (await browser.getWindowHandles()).find(
      (handle) => handle !== first,
    )!
    const labels: string[] = []

    for (const [index, handle] of [first, second].entries()) {
      await browser.switchToWindow(handle)
      await $('[data-testid="workspace-open"]').click()
      console.log(`Janela ${index + 1}: selecione ${sessions[index]!.repo}`)
      await browser.waitUntil(
        async () => await $('[data-testid="workspace-trust"]').isExisting(),
        {
          timeout: 180000,
        },
      )
      await answerTrust(false)
      // WebKitWebDriver omits text clipped by overflow from getText.
      labels.push(
        String(
          await $('[data-testid="workspace-label"]').getProperty('innerText'),
        ),
      )
      assert.match(labels[index]!, /^repo · [\w-]{6}$/)
      await openPath('src/demo.php')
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
      await $('.xterm').waitForDisplayed()
      await $('[data-testid="terminal-host"]').click()
      await writeFile(
        join(sessions[index]!.repo, 'probe.sh'),
        `echo WORKSPACE_${index + 1}_READY\n`,
        { flag: 'wx' },
      )
      await browser.keys('sh probe.sh')
      await browser.keys('Enter')
      await browser.waitUntil(async () =>
        (await $('.xterm-rows').getText()).includes(
          `WORKSPACE_${index + 1}_READY`,
        ),
      )
    }

    // Homonymous folders stay distinguishable by the workspace id suffix.
    assert.notEqual(labels[0], labels[1])
    await browser.switchToWindow(first)
    const firstWorkspace = await browser.execute(async () => {
      const bridge = (
        window as unknown as {
          __TAURI_INTERNALS__: {
            invoke: (command: string, args: unknown) => Promise<unknown>
          }
        }
      ).__TAURI_INTERNALS__
      return (
        (await bridge.invoke('workspace_open', { startup: true })) as {
          id: string
        }
      ).id
    })
    await browser.switchToWindow(second)
    const crossWindow = await browser.execute(async (workspaceId) => {
      const bridge = (
        window as unknown as {
          __TAURI_INTERNALS__: {
            invoke: (command: string, args: unknown) => Promise<unknown>
            transformCallback: (handler: () => void) => number
          }
        }
      ).__TAURI_INTERNALS__
      try {
        await bridge.invoke('git_start', {
          workspaceId,
          request: { type: 'status' },
          onResult: `__CHANNEL__:${bridge.transformCallback(() => {})}`,
        })
        return 'accepted'
      } catch (error) {
        return (error as { code: string }).code
      }
    }, firstWorkspace)
    assert.equal(crossWindow, 'UNAUTHORIZED')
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
    await chooseMenu('Arquivo', 'project.close')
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
    await browser.keys("printf '%s%s\\n' SECOND_ ACTIVE")
    await browser.keys('Enter')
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
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
