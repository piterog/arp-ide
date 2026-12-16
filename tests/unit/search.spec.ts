import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import SearchPanel from '../../src/modules/search/SearchPanel.vue'
import type { SearchEvent } from '../../src/shared/contracts/poc'
const mock = vi.hoisted(() => ({
  invoke: vi.fn(),
  frames: [] as SearchEvent[],
}))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mock.invoke,
  Channel: class {
    onmessage?: (event: SearchEvent) => void
  },
}))
const id = '123e4567-e89b-42d3-a456-426614174000'
let panel: ReturnType<typeof mount> | undefined
beforeEach(() => {
  vi.clearAllMocks()
  mock.frames = []
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'search_start') return id
    if (command === 'search_output') {
      const frame = mock.frames.shift()
      if (frame) {
        args.onEvent.onmessage(frame)
        return true
      }
      return new Promise(() => {})
    }
  })
})
afterEach(async () => {
  panel?.unmount()
  await flushPromises()
})
it('exibe resultados como texto e permite navegar sem executar conteúdo', async () => {
  const result = {
    path: 'src/a.php',
    line: 7,
    text: '<script>data</script>',
    ranges: [{ start: 0, end: 6 }],
  }
  mock.frames = [
    { id, sequence: 0, payload: { type: 'match', result } },
    {
      id,
      sequence: 1,
      payload: {
        type: 'finished',
        status: 'succeeded',
        count: 1,
        error: null,
        diagnostic: null,
      },
    },
  ]
  panel = mount(SearchPanel, { props: { workspaceId: id } })
  expect(mock.invoke).not.toHaveBeenCalled()
  await panel.get('input').setValue('data')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(panel.text()).toContain('1 ocorrência(s).')
  expect(panel.find('script').exists()).toBe(false)
  await panel
    .findAll('button')
    .find((button) => button.text() === 'src/a.php:7')!
    .trigger('click')
  expect(panel.emitted('open')).toEqual([[result]])
  expect(mock.invoke).toHaveBeenCalledWith('search_close', {
    workspaceId: id,
    searchId: id,
  })
})
it('mantém resultados parciais e expõe limite como falha', async () => {
  mock.frames = [
    {
      id,
      sequence: 0,
      payload: {
        type: 'match',
        result: {
          path: 'a.php',
          line: 1,
          text: 'parcial',
          ranges: [{ start: 0, end: 1 }],
        },
      },
    },
    {
      id,
      sequence: 1,
      payload: {
        type: 'finished',
        status: 'failed',
        count: 1,
        error: 'LIMIT_EXCEEDED',
        diagnostic: null,
      },
    },
  ]
  panel = mount(SearchPanel, { props: { workspaceId: id } })
  await panel.get('input').setValue('parcial')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(panel.text()).toContain('O limite da busca foi atingido')
  expect(panel.text()).toContain('parcial')
  expect(panel.text()).not.toContain('1 ocorrência(s).')
})
it('recusa resultados de outra sessão', async () => {
  mock.frames = [
    {
      id: 'outra-sessao',
      sequence: 0,
      payload: {
        type: 'finished',
        status: 'succeeded',
        count: 0,
        error: null,
        diagnostic: null,
      },
    },
  ]
  panel = mount(SearchPanel, { props: { workspaceId: id } })
  await panel.get('input').setValue('texto')
  await panel.get('form').trigger('submit')
  await flushPromises()
  expect(panel.text()).toContain('outra sessão ou fora de ordem')
  expect(panel.text()).not.toContain('0 ocorrência(s).')
})
