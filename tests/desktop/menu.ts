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
