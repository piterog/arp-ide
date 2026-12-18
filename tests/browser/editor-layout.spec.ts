import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'

for (const policy of ['restricted', 'candidate'] as const) {
  it(`compara colagem Unicode e posicionamento com CSS ${policy}`, async function () {
    this.timeout(30000)
    await browser.url(`/tests/browser/editor.html?styles=${policy}`)
    await $('[data-testid="workspace-open"]').click()
    await $('[data-testid="trust-later"]').click()
    await $('[data-testid="workspace-trust"]').waitForDisplayed()
    await $('[role="menubar"]').waitForDisplayed()
    assert.equal(await $('#relative-file-path').isExisting(), false)
    await $('[aria-label="Arquivo"]').click()
    await $('[data-command="files.openPath"]').click()
    await $('dialog.quick-open #relative-file-path').waitForDisplayed()
    await $('dialog.quick-open #relative-file-path').setValue('shortcuts.txt')
    await $('dialog.quick-open button[type="submit"]').click()
    await browser.waitUntil(async () =>
      (await $('[data-testid="editor-buffer"]').getText()).includes(
        'ARP_KEYBOARD_FIXTURE',
      ),
    )
    await browser.execute(() => {
      const input = document.querySelector<HTMLTextAreaElement>(
        '.monaco-editor textarea',
      )
      if (!input) throw new Error('Monaco input unavailable')
      input.focus()
    })
    await browser.keys(['\uE009', '\uE010', '\uE000'])
    await browser.execute(() => {
      const input = document.querySelector<HTMLTextAreaElement>(
        '.monaco-editor textarea',
      )
      if (!input) throw new Error('Monaco input unavailable')
      const clipboard = new DataTransfer()
      clipboard.setData('text/plain', '\n\n\n\n\n世界 🙂\nFINAL')
      input.dispatchEvent(
        new ClipboardEvent('paste', {
          clipboardData: clipboard,
          bubbles: true,
          cancelable: true,
        }),
      )
    })
    await browser.waitUntil(() =>
      browser.execute(() =>
        Boolean(
          document.querySelector('.view-lines')?.textContent?.includes('世界'),
        ),
      ),
    )
    await $('[data-testid="editor-save"]').click()
    await browser.execute(() => {
      const probe = document.createElement('script')
      probe.textContent = 'window.inlineScriptExecuted = true'
      document.head.appendChild(probe)
    })
    await browser.pause(150)
    const observed = await browser.execute(() => {
      const host = window as unknown as {
        shortcutProbe: { savedText: string; cspCounts: Record<string, number> }
        inlineScriptExecuted?: boolean
      }
      return {
        savedText: host.shortcutProbe.savedText,
        cspCounts: host.shortcutProbe.cspCounts,
        inlineScriptExecuted: host.inlineScriptExecuted === true,
        lines: Array.from(
          document.querySelectorAll<HTMLElement>('.view-lines .view-line'),
        ).map((line) => ({
          text: line.textContent ?? '',
          top: line.getBoundingClientRect().top,
          computedTop: getComputedStyle(line).top,
          style: line.getAttribute('style'),
        })),
      }
    })
    const evidence = process.env.ARP_BROWSER_EVIDENCE
    if (evidence) {
      await $('[data-testid="editor-buffer"]').saveScreenshot(
        join(evidence, `editor-layout-${policy}.png`),
      )
      await writeFile(
        join(evidence, `editor-layout-${policy}.json`),
        JSON.stringify(observed, null, 2) + '\n',
      )
    }
    console.log(JSON.stringify({ policy, ...observed }))
    const first = observed.lines.find((line) =>
      line.text.includes('ARP_KEYBOARD_FIXTURE'),
    )
    const unicode = observed.lines.find((line) => line.text.includes('世界'))
    assert.ok(
      first && unicode,
      'both model lines must be represented in the view',
    )
    assert.ok(
      observed.savedText.includes('世界 🙂\nFINAL'),
      'model text must remain intact despite layout failures',
    )
    assert.equal(
      observed.inlineScriptExecuted,
      false,
      'inline scripts remain blocked in both policies',
    )
    const styleViolations = Object.entries(observed.cspCounts)
      .filter(([directive]) => directive.startsWith('style-src'))
      .reduce((sum, [, count]) => sum + count, 0)
    if (policy === 'restricted') {
      assert.ok(
        styleViolations > 0,
        'reproduce style violations from the restrictive policy',
      )
      // Monaco may repair positions through CSSOM on a subsequent render.
      // Record both the original overlap and the repaired line geometry.
      const separation = unicode.top - first.top
      assert.ok(
        separation === 0 || separation > 50,
        `unexpected line geometry in the restrictive control: ${separation}px`,
      )
    } else {
      assert.equal(
        styleViolations,
        0,
        'candidate must render without style violations',
      )
      assert.ok(
        unicode.top > first.top + 50,
        'pasted Unicode must appear on its own later line',
      )
    }
  })
}
