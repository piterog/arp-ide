import { choosePendingTarget } from './analysis'
import { answerTrust, chooseMenu, openPath } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { readFile } from 'node:fs/promises'
import { join } from 'node:path'

const sessionPath = process.env.ARP_LANGUAGE_SESSION
const nativeTest = sessionPath ? it : it.skip

nativeTest(
  'conecta análise PHP e recebe diagnóstico pelo canal da janela',
  async function () {
    this.timeout(240000)
    assert.ok(sessionPath)
    const session = JSON.parse(await readFile(sessionPath, 'utf8')) as {
      base: string
      repo: string
      marker: string
    }
    assert.ok(session.base.startsWith('/tmp/arp-poc-validation-'))
    assert.equal(session.repo, join(session.base, 'repo'))
    assert.ok(
      (await readFile(join(session.repo, 'src/demo.php'), 'utf8')).includes(
        session.marker,
      ),
    )
    assert.equal(
      await readFile(join(session.repo, 'src/broken.php'), 'utf8'),
      '<?php\nfunction broken( {\n',
    )
    const composer = process.env.ARP_COMPOSER_DEMO === '1'
    if (composer) {
      assert.equal(
        await readFile(join(session.repo, 'examples/first.php'), 'utf8'),
        await readFile('fixtures/php/php-8.2/examples/first.php', 'utf8'),
      )
    }
    await $('[data-testid="workspace-open"]').click()
    console.log(`Selecione a demonstração: ${session.repo}`)
    await browser.waitUntil(
      async () => await $('[data-testid="workspace-trust"]').isExisting(),
      { timeout: 180000 },
    )
    await answerTrust(false)
    if (composer) assert.match(await $('.project-info').getText(), /PHP 8\.2/)
    else await choosePendingTarget()
    await openPath('src/demo.php')
    await browser.waitUntil(
      async () =>
        (await $('[data-testid="editor-buffer"]').getText()).includes(
          session.marker,
        ),
      { timeout: 15000 },
    )
    await $('[data-testid="workspace-trust"]').click()
    await browser.waitUntil(
      async () =>
        (
          await browser.execute(
            () =>
              document.querySelector('section[aria-label="Editor de arquivo"]')
                ?.textContent ?? '',
          )
        ).includes('Análise PHP conectada.'),
      { timeout: 30000 },
    )
    await $('[data-testid="editor-buffer"]').click()
    await browser.keys(['\uE009', '\uE011', '\uE000'])
    for (let i = 0; i < 3; i++) await browser.keys('\uE015')
    for (let i = 0; i < 8; i++) await browser.keys('\uE014')
    const cursorTop = () =>
      browser.execute(
        () =>
          document.querySelector<HTMLElement>('.monaco-editor .cursor')?.style
            .top ?? '',
      )
    const before = await cursorTop()
    await browser.keys('\uE03C')
    try {
      await browser.waitUntil(
        async () => {
          const after = await cursorTop()
          return (
            Boolean(after) &&
            after !== before &&
            Number.parseFloat(after) < Number.parseFloat(before)
          )
        },
        {
          timeout: 30000,
          timeoutMsg:
            'Navegação para definição não moveu o cursor à declaração.',
        },
      )
    } catch (error) {
      console.log(
        'Navegação: posição inicial/final',
        before,
        await cursorTop(),
        JSON.stringify(
          await browser.execute(() => ({
            cursor: Array.from(
              document.querySelectorAll('.monaco-editor .cursor'),
            ).map((x) => (x as HTMLElement).style.cssText),
            lines: Array.from(
              document.querySelectorAll('.view-lines .view-line'),
            ).map((x) => x.textContent),
            messages: Array.from(
              document.querySelectorAll('[role="status"], [role="alert"]'),
            ).map((x) => x.textContent),
          })),
        ),
      )
      throw error
    }
    await $('button[aria-label="Fechar src/demo.php"]').click()
    if (composer) {
      await chooseMenu('Arquivo', 'files.quickOpen')
      await $('dialog.quick-open input').waitForDisplayed()
      await $('dialog.quick-open input').setValue('Greeting.php')
      await $('dialog.quick-open [role="option"]').waitForDisplayed()
      assert.equal(
        await $('dialog.quick-open [role="option"]').getText(),
        'src/Greeting.php',
      )
      await $('dialog.quick-open input').setValue('examples/first.php')
      await browser.waitUntil(
        async () =>
          (await $('dialog.quick-open [role="option"]').getText()) ===
          'examples/first.php',
      )
      await browser.keys('\uE007')
      await browser.waitUntil(
        async () =>
          (await $('.editor-panel').getText()).includes(
            'Análise PHP conectada.',
          ),
        { timeout: 30000 },
      )
      await $('[data-testid="editor-buffer"]').click()
      await browser.keys(['\uE009', '\uE011', '\uE000'])
      for (let i = 0; i < 4; i++) await browser.keys('\uE015')
      for (let i = 0; i < 3; i++) await browser.keys('\uE014')
      await $('button=Definição').click()
      const destination = $(
        'button[aria-label="src/Greeting.php"][aria-current]',
      )
      await browser.waitUntil(
        async () =>
          (await destination.isExisting()) ||
          (
            await $('.project-info [role="status"]').getAttribute('title')
          )?.includes('Nenhum destino'),
        { timeout: 30000 },
      )
      if (!(await destination.isExisting())) {
        await browser.saveScreenshot(join(session.base, 'definition-empty.png'))
        console.log(
          'Primeira consulta sem destino. Repetindo após início da indexação.',
        )
        await browser.pause(1000)
        await $('button=Definição').click()
      }
      await destination.waitForDisplayed({ timeout: 10000 })
      await $('button=← Voltar').click()
      await $(
        'button[aria-label="examples/first.php"][aria-current]',
      ).waitForDisplayed()
      await $('button=Referências').click()
      await browser.waitUntil(
        async () =>
          (await $('[aria-label="Destinos PHP"]').getText()).includes(
            'examples/first.php',
          ),
        { timeout: 30000 },
      )
      await $('button[aria-label="Fechar src/Greeting.php"]').click()
      await $('button[aria-label="Fechar examples/first.php"]').click()
    }
    await openPath('src/broken.php')
    try {
      await browser.waitUntil(
        async () =>
          (await browser.execute(() =>
            document
              .querySelector('[data-testid="editor-path"]')
              ?.textContent?.trim(),
          )) === 'src/broken.php',
      )
    } catch (error) {
      console.log(
        'Diagnóstico de abertura:',
        JSON.stringify(
          await browser.execute(() => ({
            path: document.querySelector('[data-testid="editor-path"]')
              ?.textContent,
            input: (
              document.querySelector(
                '#relative-file-path',
              ) as HTMLInputElement | null
            )?.value,
            statuses: Array.from(
              document.querySelectorAll('p[role="status"]'),
            ).map((element) => element.textContent),
          })),
        ),
      )
      throw error
    }
    await browser.waitUntil(
      async () =>
        (
          await browser.execute(
            () =>
              document.querySelector('section[aria-label="Editor de arquivo"]')
                ?.textContent ?? '',
          )
        ).includes('Análise PHP conectada.'),
      { timeout: 30000 },
    )
    await browser.waitUntil(
      async () => {
        const diagnostic = $('[data-testid="php-diagnostics"]')
        return (
          (await diagnostic.isExisting()) &&
          /^[1-9]\d* diagnóstico/.test(
            (
              await browser.execute(
                () =>
                  document.querySelector('[data-testid="php-diagnostics"]')
                    ?.textContent ?? '',
              )
            ).trim(),
          )
        )
      },
      { timeout: 60000, timeoutMsg: 'Diagnóstico PHP não chegou pelo canal.' },
    )
    // A manual target restarts analysis in place and keeps the open buffer.
    await browser.execute(() => {
      const flag = window as unknown as { arpDiagnosticsCleared?: boolean }
      flag.arpDiagnosticsCleared = false
      new MutationObserver((_, observer) => {
        if (document.querySelector('[data-testid="php-diagnostics"]')) return
        flag.arpDiagnosticsCleared = true
        observer.disconnect()
      }).observe(document.body, { childList: true, subtree: true })
    })
    await $('[data-testid="analysis-choose"]').click()
    await $('[data-testid="analysis-target"]').selectByVisibleText('PHP 8.3')
    await $('[data-testid="analysis-apply"]').click()
    await $('[data-testid="analysis-apply"]').waitForExist({ reverse: true })
    assert.ok((await $('.project-info').getText()).includes('PHP 8.3 (manual)'))
    assert.equal(
      await browser.execute(() =>
        document
          .querySelector('[data-testid="editor-path"]')
          ?.textContent?.trim(),
      ),
      'src/broken.php',
    )
    await browser.waitUntil(
      async () =>
        (await browser.execute(
          () =>
            (window as unknown as { arpDiagnosticsCleared?: boolean })
              .arpDiagnosticsCleared === true,
        )) &&
        /^[1-9]\d* diagnóstico/.test(
          (
            await browser.execute(
              () =>
                document.querySelector('[data-testid="php-diagnostics"]')
                  ?.textContent ?? '',
            )
          ).trim(),
        ),
      {
        timeout: 60000,
        timeoutMsg: 'A análise não reiniciou após trocar a versão.',
      },
    )
    await chooseMenu('Arquivo', 'project.close')
    await $('[data-testid="workspace-open"]').waitForDisplayed()
  },
)
