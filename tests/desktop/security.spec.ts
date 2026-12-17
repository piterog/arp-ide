import { chooseMenu } from './menu'
import { $, browser } from '@wdio/globals'
import assert from 'node:assert/strict'
import { writeFile } from 'node:fs/promises'

type ProbeResult = { result?: unknown; error?: unknown }

async function invokeCredentialProbe(): Promise<ProbeResult> {
  try {
    return await browser.execute(async () => {
      const bridge = (
        window as Window & {
          __TAURI_INTERNALS__?: {
            invoke?: (command: string) => Promise<unknown>
          }
        }
      ).__TAURI_INTERNALS__
      if (!bridge?.invoke) {
        return { error: 'Tauri IPC bridge unavailable' }
      }
      try {
        return { result: await bridge.invoke('credentials_probe') }
      } catch (error) {
        return { error: String(error) }
      }
    })
  } catch (error) {
    // tauri-driver may reject commands outside the active window ACL before JS receives the error.
    return { error: String(error) }
  }
}

it('expõe somente o status do cofre na janela principal', async () => {
  await $('main h1').waitForDisplayed()
  const response = await invokeCredentialProbe()
  assert.deepEqual(response, { result: { status: 'available' } })
  assert.equal(JSON.stringify(response).includes('fake-secret'), false)
  assert.equal(JSON.stringify(response).includes('reference'), false)
})

it('permite estilos dinâmicos de posição e tema, mantendo scripts inline bloqueados', async () => {
  await $('main h1').waitForDisplayed()
  const observed = await browser.execute(async () => {
    const violations: Record<string, number> = {}
    const record = (event: SecurityPolicyViolationEvent) => {
      violations[event.effectiveDirective] =
        (violations[event.effectiveDirective] ?? 0) + 1
    }
    document.addEventListener('securitypolicyviolation', record)
    const container = document.createElement('div')
    container.style.position = 'fixed'
    container.style.top = '0px'
    container.innerHTML =
      '<div class="arp-csp-native-probe" style="position:absolute;top:0px">original</div><div style="position:absolute;top:114px">世界 🙂</div>'
    const theme = document.createElement('style')
    theme.textContent = '.arp-csp-native-probe { color: rgb(17, 34, 51); }'
    const script = document.createElement('script')
    script.textContent = 'window.arpNativeInlineExecuted = true'
    document.head.append(theme, script)
    document.body.append(container)
    await new Promise<void>((resolve) =>
      requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
    )
    const first = container.children[0] as HTMLElement
    const pasted = container.children[1] as HTMLElement
    const outcome = {
      offsetPx:
        pasted.getBoundingClientRect().top - first.getBoundingClientRect().top,
      themeColor: getComputedStyle(first).color,
      inlineScriptExecuted:
        (window as unknown as { arpNativeInlineExecuted?: boolean })
          .arpNativeInlineExecuted === true,
      violations,
    }
    container.remove()
    theme.remove()
    script.remove()
    document.removeEventListener('securitypolicyviolation', record)
    return outcome
  })
  await writeFile(
    'docs/poc/evidence/native-style-policy.json',
    JSON.stringify(observed, null, 2) + '\n',
  )
  assert.equal(observed.offsetPx, 114)
  assert.equal(observed.themeColor, 'rgb(17, 34, 51)')
  assert.equal(observed.inlineScriptExecuted, false)
  assert.ok(
    Object.entries(observed.violations).every(
      ([directive, count]) => !directive.startsWith('style-src') || count === 0,
    ),
  )
})

it('recusa o probe de credenciais em janela workspace', async () => {
  const mainWindow = (await browser.getWindowHandles())[0]
  assert.ok(mainWindow)
  await chooseMenu('Arquivo', 'window.new')
  await browser.waitUntil(
    async () => (await browser.getWindowHandles()).length === 2,
    {
      timeout: 5000,
      timeoutMsg: 'A janela de workspace não abriu.',
    },
  )
  const workspaceWindow = (await browser.getWindowHandles()).find(
    (handle) => handle !== mainWindow,
  )
  assert.ok(workspaceWindow)
  await browser.switchToWindow(workspaceWindow)
  await $('main h1').waitForDisplayed()

  const response = await invokeCredentialProbe()
  assert.equal(response.result, undefined)
  assert.match(String(response.error), /not allowed by ACL|unauthorized/i)

  await browser.closeWindow()
  await browser.switchToWindow(mainWindow)
  await $('main h1').waitForDisplayed()
})
