import { $, browser } from '@wdio/globals'

export async function chooseMenu(label: 'Arquivo' | 'Editar', command: string) {
  await $(`[role="menubar"] button[aria-label="${label}"]`).click()
  try {
    await $(`[data-command="${command}"]`).click()
  } catch (error) {
    // Rare WebKit race: record which control holds focus when the item is missing.
    console.log(
      'Diagnóstico do menu:',
      label,
      command,
      JSON.stringify(
        await browser.execute(() => ({
          active: document.activeElement?.outerHTML.slice(0, 160),
          menu:
            document.querySelector('[role="menu"]')?.outerHTML.slice(0, 160) ??
            null,
          overlays: Array.from(document.querySelectorAll('dialog[open]')).map(
            (d) => d.className,
          ),
        })),
      ),
    )
    throw error
  }
}

export async function openPath(path: string) {
  await chooseMenu('Arquivo', 'files.openPath')
  const input = $('dialog.quick-open #relative-file-path')
  await input.waitForDisplayed()
  await input.setValue(path)
  await $('dialog.quick-open button[type="submit"]').click()
}

/** Answers the trust question that every project opening asks. */
export async function answerTrust(trust: boolean) {
  const answer = $(`[data-testid="${trust ? 'trust-accept' : 'trust-later'}"]`)
  await answer.waitForDisplayed({ timeout: 30000 })
  await answer.click()
  await $('[data-testid="trust-dialog"]').waitForExist({ reverse: true })
}

/** ADR 023: a folder trusted before reopens trusted, without the modal. */
export async function expectRememberedTrust() {
  const trust = $('[data-testid="workspace-trust"]')
  await browser.waitUntil(
    async () => (await trust.getText()) === 'Revogar confiança',
    { timeout: 30000, timeoutMsg: 'a confiança lembrada não foi aplicada' },
  )
  if (await $('[data-testid="trust-dialog"]').isExisting())
    throw new Error('o modal de confiança apareceu em pasta já confiável')
}

/** Narrow Git panels show one column at a time; pick it when the tabs are shown. */
export async function gitTab(label: 'Alterações' | 'Histórico' | 'Branches') {
  const tab = $('.git-tabs').$(`button=${label}`)
  if (await tab.isDisplayed()) await tab.click()
}

/** The bare local remote of the PoC sits in a collapsed section of the Git panel. */
export async function openLocalRemote() {
  await gitTab('Alterações')
  const section = $('.git-local-remote')
  if (!(await section.getAttribute('open'))) await section.$('summary').click()
}
