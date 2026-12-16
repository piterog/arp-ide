import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import FileComparison from '../../src/modules/editor/FileComparison.vue'
import { createReadOnlyComparison } from '../../src/modules/editor/monaco'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('../../src/modules/editor/monaco', () => ({
  createReadOnlyComparison: vi.fn(() => ({ dispose: vi.fn() })),
}))

it('compara dois arquivos autorizados e libera modelos ao fechar', async () => {
  vi.mocked(invoke).mockImplementation(async (_command, args) => {
    const path = (args as { path: string }).path
    return { revision: { path }, text: `conteúdo ${path}` }
  })
  const component = mount(FileComparison, {
    props: { workspaceId: 'one', initialPath: 'a.php' },
  })
  await component.get('[data-testid="compare-second"]').setValue('b.php')
  await component.get('form').trigger('submit')
  await flushPromises()
  expect(invoke).toHaveBeenCalledWith('file_read', {
    workspaceId: 'one',
    path: 'a.php',
  })
  expect(invoke).toHaveBeenCalledWith('file_read', {
    workspaceId: 'one',
    path: 'b.php',
  })
  expect(createReadOnlyComparison).toHaveBeenCalledWith(
    expect.any(HTMLElement),
    'conteúdo a.php',
    'conteúdo b.php',
  )
  expect(component.text()).toContain('somente leitura')
  const comparison = vi
    .mocked(createReadOnlyComparison)
    .mock.results.at(-1)?.value
  component.unmount()
  expect(comparison?.dispose).toHaveBeenCalled()
})

it('mostra erro e ignora resposta recebida após limpar', async () => {
  const pending: Array<(value: unknown) => void> = []
  vi.mocked(invoke).mockImplementation(
    () =>
      new Promise((done) => {
        pending.push(done)
      }),
  )
  const component = mount(FileComparison, {
    props: { workspaceId: 'one', initialPath: 'a.php' },
  })
  await component.get('[data-testid="compare-second"]').setValue('../fora')
  await component.get('form').trigger('submit')
  await component.get('button[type="button"]').trigger('click')
  for (const resolve of pending) {
    resolve({ revision: { path: '../fora' }, text: 'tardio' })
  }
  await flushPromises()
  expect(component.find('[data-testid="file-comparison"]').exists()).toBe(false)
  vi.mocked(invoke).mockRejectedValue({
    code: 'UNAUTHORIZED',
    message: 'Acesso negado.',
    retryable: false,
  })
  await component.get('form').trigger('submit')
  await flushPromises()
  expect(component.get('[role="alert"]').text()).toContain('Acesso negado.')
  component.unmount()
})

it('preserva espaços que fazem parte dos nomes dos arquivos', async () => {
  vi.mocked(invoke).mockImplementation(async (_command, args) => {
    const path = (args as { path: string }).path
    return { revision: { path }, text: path }
  })
  const component = mount(FileComparison, {
    props: { workspaceId: 'one', initialPath: ' arquivo.php ' },
  })
  await component.get('[data-testid="compare-second"]').setValue(' b.php ')
  await component.get('form').trigger('submit')
  await flushPromises()
  expect(invoke).toHaveBeenCalledWith('file_read', {
    workspaceId: 'one',
    path: ' arquivo.php ',
  })
  expect(invoke).toHaveBeenCalledWith('file_read', {
    workspaceId: 'one',
    path: ' b.php ',
  })
  component.unmount()
})
