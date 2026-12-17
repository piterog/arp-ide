import { $ } from '@wdio/globals'

export async function choosePendingTarget() {
  if (await $('[data-testid="analysis-later"]').isExisting())
    await selectPhp82()
}

export async function selectPhp82() {
  await $('[data-testid="analysis-choose"]').click()
  await $('[data-testid="analysis-target"]').selectByVisibleText('PHP 8.2')
  await $('[data-testid="analysis-apply"]').click()
  await $('[data-testid="analysis-apply"]').waitForExist({ reverse: true })
}
