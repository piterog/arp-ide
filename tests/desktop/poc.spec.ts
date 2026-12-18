import { answerTrust, chooseMenu, gitTab, openPath } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { execFile } from 'node:child_process'
import { createHash } from 'node:crypto'
import { access, readFile, writeFile } from 'node:fs/promises'
import { promisify } from 'node:util'
import { isAbsolute, join } from 'node:path'

const execute = promisify(execFile)
const sessionPath = process.env.ARP_DESKTOP_SESSION
const nativeTest = sessionPath ? it : it.skip

nativeTest(
  'exercita editor, terminal, Git, busca e prévia de IA em workspace descartável',
  async function () {
    this.timeout(300000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      marker: string
    }
    assert.ok(
      isAbsolute(session.repo) &&
        session.base.startsWith('/tmp/arp-poc-validation-'),
    )
    assert.equal(session.repo, join(session.base, 'repo'))
    const source = join(session.repo, 'src/demo.php')
    assert.ok((await readFile(source, 'utf8')).includes(session.marker))

    await browser.execute(() => {
      const host = window as unknown as {
        arpLayoutViolations: Record<string, number>
      }
      host.arpLayoutViolations = {}
      document.addEventListener('securitypolicyviolation', (event) => {
        const counts = host.arpLayoutViolations
        counts[event.effectiveDirective] =
          (counts[event.effectiveDirective] ?? 0) + 1
      })
    })

    await $('[data-testid="workspace-open"]').click()
    console.log(
      `Selecione no diálogo nativo a pasta de demonstração: ${session.repo}`,
    )
    await browser.waitUntil(
      async () => await $('[data-testid="workspace-trust"]').isExisting(),
      {
        timeout: 180000,
        timeoutMsg:
          'A pasta de demonstração precisa ser selecionada no diálogo nativo.',
      },
    )
    await answerTrust(false)
    await openPath('src/demo.php')
    try {
      await browser.waitUntil(
        async () =>
          (await $('[data-testid="editor-buffer"]').getText()).includes(
            session.marker,
          ),
        {
          timeout: 15000,
          timeoutMsg:
            'O workspace selecionado não contém o sentinela esperado; nenhuma mutação foi iniciada.',
        },
      )
    } catch (error) {
      const status = await browser.execute(() => ({
        editorPresent: Boolean(
          document.querySelector('[data-testid="editor-buffer"]'),
        ),
        messages: Array.from(document.querySelectorAll('p[role="status"]')).map(
          (element) => element.textContent,
        ),
      }))
      console.log(
        'File-open diagnostic (no editor content):',
        JSON.stringify(status),
      )
      throw error
    }

    await $('[data-testid="editor-buffer"]').click()
    await browser.keys(['\uE009', '\uE010', '\uE000'])
    await browser.keys('\n// automated local edit\n')
    await $('[data-testid="editor-save"]').waitForEnabled()
    await $('[data-testid="editor-save"]').click()
    await browser.waitUntil(async () =>
      (await readFile(source, 'utf8')).includes('automated local edit'),
    )
    const saved = await readFile(source)
    assert.deepEqual([...saved.subarray(0, 3)], [239, 187, 191])
    assert.ok(
      !saved.subarray(3).toString('utf8').replaceAll('\r\n', '').includes('\n'),
      'BOM/CRLF must be preserved',
    )

    // Exercise the reported multiline paste in the release WebView with real IPC/storage.
    await $('[data-testid="editor-buffer"]').click()
    await browser.keys(['\uE009', '\uE010', '\uE000'])
    await browser.execute(() => {
      const input = document.querySelector<HTMLTextAreaElement>(
        '.monaco-editor textarea',
      )
      if (!input) throw new Error('Monaco input unavailable')
      const clipboard = new DataTransfer()
      clipboard.setData('text/plain', '\n\n// ARP_PASTE_世界_🙂\n')
      input.dispatchEvent(
        new ClipboardEvent('paste', {
          clipboardData: clipboard,
          bubbles: true,
          cancelable: true,
        }),
      )
    })
    await $('[data-testid="editor-save"]').waitForEnabled()
    await browser.keys(['\uE009', 's', '\uE000'])
    await browser.waitUntil(async () =>
      (await readFile(source, 'utf8')).includes('ARP_PASTE_世界_🙂'),
    )
    await browser.execute(() => {
      const inline = document.createElement('script')
      inline.textContent = 'window.arpInlineProbeExecuted = true'
      document.head.appendChild(inline)
    })
    await browser.pause(100)
    const layout = await browser.execute(() => {
      const host = window as unknown as {
        arpLayoutViolations: Record<string, number>
        arpInlineProbeExecuted?: boolean
      }
      return {
        cspCounts: host.arpLayoutViolations,
        inlineScriptExecuted: host.arpInlineProbeExecuted === true,
        lines: Array.from(
          document.querySelectorAll<HTMLElement>('.view-lines .view-line'),
        ).map((line) => ({
          text: line.textContent ?? '',
          top: line.getBoundingClientRect().top,
          inlineTop: Number.parseFloat(line.style.top),
          computedTop: Number.parseFloat(getComputedStyle(line).top),
        })),
      }
    })
    const pastedBytes = await readFile(source)
    await $('[data-testid="editor-buffer"]').saveScreenshot(
      'docs/poc/evidence/editor-layout-native.png',
    )
    await writeFile(
      'docs/poc/evidence/editor-layout-native.json',
      JSON.stringify(
        {
          ...layout,
          fileSha256: createHash('sha256').update(pastedBytes).digest('hex'),
          bomPreserved: pastedBytes
            .subarray(0, 3)
            .equals(Buffer.from([239, 187, 191])),
          crlfPreserved: !pastedBytes
            .subarray(3)
            .toString('utf8')
            .replaceAll('\r\n', '')
            .includes('\n'),
        },
        null,
        2,
      ) + '\n',
    )
    const pastedLine = layout.lines.find((line) =>
      line.text.includes('ARP_PASTE_世界_🙂'),
    )
    assert.ok(pastedLine, 'pasted line must be rendered to verify positioning')
    assert.ok(
      pastedLine.inlineTop > 0,
      'multiline paste must target a later model line',
    )
    assert.equal(
      pastedLine.computedTop,
      pastedLine.inlineTop,
      'native CSP must apply the model line position instead of collapsing it to zero',
    )
    assert.equal(
      layout.inlineScriptExecuted,
      false,
      'native CSP must still reject inline scripts',
    )
    assert.ok(
      Object.entries(layout.cspCounts).every(
        ([directive, count]) =>
          !directive.startsWith('style-src') || count === 0,
      ),
      'native rendering must not violate style CSP',
    )
    assert.deepEqual([...pastedBytes.subarray(0, 3)], [239, 187, 191])
    assert.ok(
      !pastedBytes
        .subarray(3)
        .toString('utf8')
        .replaceAll('\r\n', '')
        .includes('\n'),
    )

    await $('[data-testid="workspace-trust"]').click()
    await $('[data-tool="terminal"]').click()
    await $('.xterm').waitForDisplayed()
    await $('[data-testid="terminal-host"]').click()
    await browser.keys("printf 'terminal:%s\\n' ready")
    await browser.keys('Enter')
    await browser.waitUntil(
      async () => (await $('.xterm-rows').getText()).includes('terminal:ready'),
      { timeout: 5000 },
    )
    await writeFile(
      join(session.repo, 'hold.sh'),
      'echo $$ > .arp-main-terminal.pid\nexec sleep 90\n',
      { flag: 'wx' },
    )
    await browser.keys('sh hold.sh &')
    await browser.keys('Enter')
    const pidFile = join(session.repo, '.arp-main-terminal.pid')
    await browser.waitUntil(async () =>
      access(pidFile).then(
        () => true,
        () => false,
      ),
    )
    const pid = Number((await readFile(pidFile, 'utf8')).trim())
    assert.ok(Number.isInteger(pid) && pid > 0)

    await $('[data-tool="search"]').click()
    await $('[data-testid="search-query"]').waitForDisplayed()
    await $('[data-testid="search-query"]').setValue(session.marker)
    await $('[data-testid="search-start"]').click()
    await $('button=src/demo.php:2').waitForDisplayed()
    await $('button=src/demo.php:2').click()
    await $('[data-tool="git"]').click()
    await $('[data-testid="git-status"]').waitForEnabled()
    await $('[data-testid="git-status"]').click()
    await browser.waitUntil(async () =>
      (await $('section[aria-label="Git"]').getText()).includes(
        'src/change.php',
      ),
    )
    await $('button[aria-label="Diff selecionado"]').click()
    await $('[data-testid="git-diff"]').waitForDisplayed()

    await $('[data-tool="ai"]').click()
    await $('[data-testid="ai-preview"]').waitForEnabled()
    await $('[data-testid="ai-preview"]').click()
    await $('[data-testid="ai-context"]').waitForDisplayed()
    const context = await $('[data-testid="ai-context"]').getText()
    assert.ok(context.includes('staged change'))
    assert.ok(
      !context.includes('ARP_FAKE_ENV_VALUE_FOR_VALIDATION'),
      'fake env value must be excluded',
    )
    // The test profile has no AI tool configured: sending stays off and says why.
    const generate = $('[data-testid="ai-generate"]')
    assert.equal(await generate.isEnabled(), false)
    assert.ok(
      String(await generate.getAttribute('title')).includes(
        'Editar › Preferências de IA',
      ),
    )
    await $('[data-testid="ai-title"]').setValue(
      'Rascunho revisado manualmente',
    )
    await writeFile(
      join(session.repo, 'src/change.php'),
      '<?php\n// newer staged change\n',
    )
    await execute('/usr/bin/git', ['add', '--', 'src/change.php'], {
      cwd: session.repo,
      env: {
        PATH: '/usr/bin:/bin',
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_CONFIG_GLOBAL: '/dev/null',
      },
    })
    await $(
      'section[aria-label="Sugestão de commit"] p[role="alert"]',
    ).waitForDisplayed()
    assert.equal(
      await $('[data-testid="ai-title"]').getValue(),
      'Rascunho revisado manualmente',
    )
    await $('[data-tool="git"]').click()
    await gitTab('Alterações')
    await $('[data-testid="git-review-open"]').click()
    await $('[data-testid="git-review-diff"]').waitForExist()
    await $('[data-testid="git-message"]').setValue('poc: valida fluxo local')
    await $('[data-testid="git-commit"]').click()
    await browser.waitUntil(async () =>
      (await $('section[aria-label="Git"]').getText()).includes(
        'criado localmente',
      ),
    )

    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
    await browser.waitUntil(
      async () =>
        access(`/proc/${pid}`).then(
          () => false,
          () => true,
        ),
      { timeout: 5000 },
    )
  },
)
