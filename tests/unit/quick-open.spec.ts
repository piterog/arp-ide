import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, expect, it, vi } from 'vitest'
import QuickOpen from '../../src/modules/search/QuickOpen.vue'

afterEach(() => {
  vi.useRealTimers()
})

it('exibe caminhos completos, filtra abas e permite escolher ou cancelar pelo teclado', async () => {
  const app = mount(QuickOpen, {
    attachTo: document.body,
    props: {
      workspaceId: 'demo',
      tabs: [
        { path: 'src/module/Test.php', dirty: false },
        { path: 'tests/module/Test.php', dirty: true },
        { path: 'README.md', dirty: false },
      ],
    },
  })

  const input = app.get('input')
  expect(document.activeElement).toBe(input.element)
  await input.setValue('TEST.PHP')
  expect(app.findAll('[role="option"]').map((item) => item.text())).toEqual([
    'tests/module/Test.phpAlterado',
    'src/module/Test.php',
  ])

  await input.trigger('keydown', { key: 'ArrowDown' })
  await input.trigger('keydown', { key: 'Enter' })
  expect(app.emitted('open')).toEqual([
    [
      {
        workspaceId: 'demo',
        path: 'src/module/Test.php',
        origin: 'quick',
        focus: true,
      },
    ],
  ])
  await input.trigger('keydown', { key: 'Escape' })
  expect(app.emitted('close')).toEqual([[]])
  app.unmount()
})

it('descarta a resposta desatualizada, evita duplicatas e cancela a busca ao desmontar', async () => {
  vi.useFakeTimers()
  const requests = new Map<
    string,
    {
      signal: AbortSignal
      resolve: (result: { paths: string[]; truncated: boolean }) => void
    }
  >()
  const app = mount(QuickOpen, {
    props: {
      workspaceId: 'demo',
      tabs: [{ path: 'src/Recent.php', dirty: true }],
      find: (query, signal) =>
        new Promise((resolve) => requests.set(query, { signal, resolve })),
    },
  })
  const input = app.get('input')
  await input.setValue('old')
  await vi.advanceTimersByTimeAsync(120)
  expect(requests.get('old')?.signal.aborted).toBe(false)

  await input.setValue('rec')
  expect(requests.get('old')?.signal.aborted).toBe(true)
  await vi.advanceTimersByTimeAsync(120)
  requests
    .get('rec')
    ?.resolve({ paths: ['src/Recent.php', 'src/Record.php'], truncated: true })
  await flushPromises()
  requests.get('old')?.resolve({ paths: ['src/Older.php'], truncated: false })
  await flushPromises()
  expect(app.findAll('[role="option"]').map((item) => item.text())).toEqual([
    'src/Recent.phpAlterado',
    'src/Record.php',
  ])
  expect(app.get('[role="status"]').text()).toBe(
    'Há mais resultados. Refine a busca.',
  )

  await input.setValue('third')
  await vi.advanceTimersByTimeAsync(120)
  app.unmount()
  expect(requests.get('third')?.signal.aborted).toBe(true)
})

it('exibe apenas os arquivos recentes e restaura posição apenas para os fechados', async () => {
  vi.useFakeTimers()
  const find = vi.fn(async () => ({ paths: [], truncated: false }))
  const app = mount(QuickOpen, {
    props: {
      workspaceId: 'demo',
      tabs: [
        { path: 'src/Outro.php', dirty: false },
        { path: 'src/Aberto.php', dirty: true },
      ],
      recent: [
        { path: 'src/Fechado.php', line: 8, column: 4 },
        { path: 'src/Aberto.php', line: 3, column: 12 },
      ],
      find,
    },
  })

  const input = app.get('input')
  expect(app.get('h2').text()).toBe('Arquivos recentes')
  expect(input.attributes('aria-label')).toBe('Filtrar arquivos recentes')
  const labels = () => app.findAll('[role="option"]').map((item) => item.text())
  expect(labels()).toEqual(['src/Fechado.phpFechado', 'src/Aberto.phpAlterado'])
  await input.setValue('ABERTO')
  await vi.advanceTimersByTimeAsync(200)
  expect(labels()).toEqual(['src/Aberto.phpAlterado'])
  expect(find).not.toHaveBeenCalled()

  await input.trigger('keydown', { key: 'Enter' })
  await input.setValue('')
  await app.get('[role="option"]').trigger('click')
  expect(app.emitted('open')).toEqual([
    [
      {
        workspaceId: 'demo',
        path: 'src/Aberto.php',
        origin: 'session',
        focus: true,
      },
    ],
    [
      {
        workspaceId: 'demo',
        path: 'src/Fechado.php',
        origin: 'session',
        focus: true,
        line: 8,
        column: 4,
      },
    ],
  ])

  await app.setProps({ recent: [] })
  expect(labels()).toEqual([])
  expect(app.get('[role="status"]').text()).toBe('Nenhum arquivo recente.')
  app.unmount()
})
