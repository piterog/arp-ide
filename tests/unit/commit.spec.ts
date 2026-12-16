import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import CommitPanel from '../../src/modules/ai/CommitPanel.vue'
const mock = vi.hoisted(() => ({
  invoke: vi.fn(),
  changed: undefined as (() => void) | undefined,
}))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mock.invoke,
  Channel: class {
    onmessage?: (event: unknown) => void
  },
}))
vi.mock('../../src/modules/search/watch', () => ({
  watchGitIndex: vi.fn((_workspace, changed: () => void) => {
    mock.changed = changed
    return vi.fn()
  }),
}))
let panel: ReturnType<typeof mount> | undefined
const preview = {
  id: 'context',
  diffDigest: 'a'.repeat(64),
  files: ['a.php'],
  text: '+dados',
  prompt: '',
  promptTrusted: false,
  state: 'preview',
}
beforeEach(() => {
  vi.clearAllMocks()
  mock.changed = undefined
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'ai_start') {
      args.onResult.onmessage({
        operationId: 'operation',
        reply:
          args.request.type === 'preview'
            ? { type: 'preview', data: preview }
            : {
                type: 'suggestion',
                data: {
                  contextId: 'context',
                  diffDigest: preview.diffDigest,
                  title: 'Atualiza 1 arquivo',
                  body: '- a.php',
                  summary: 'Uma alteração',
                },
              },
      })
      return { id: 'operation' }
    }
  })
})
afterEach(async () => {
  panel?.unmount()
  await flushPromises()
})
it('exige preview antes de gerar e nunca faz commit automaticamente', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  expect(mock.invoke).not.toHaveBeenCalled()
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.text()).toContain('+dados')
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeUndefined()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  expect(
    (panel.get('[data-testid="ai-title"]').element as HTMLInputElement).value,
  ).toBe('Atualiza 1 arquivo')
  await panel
    .get('[data-testid="ai-title"]')
    .setValue('Mensagem revisada pelo usuário')
  expect(
    mock.invoke.mock.calls.every(
      ([command]) => !String(command).startsWith('git_'),
    ),
  ).toBe(true)
})
it('invalida por mudança externa sem apagar rascunho editado', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-title"]').setValue('Edição manual')
  mock.changed?.()
  await flushPromises()
  expect(panel.text()).toContain('O diff mudou')
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    (panel.get('[data-testid="ai-title"]').element as HTMLInputElement).value,
  ).toBe('Edição manual')
})
it('mostra falha de contexto e não aceita novas permissões vindas do diff', async () => {
  mock.invoke.mockRejectedValue({
    code: 'CONFLICT',
    message: 'O diff mudou; revise o contexto.',
    retryable: false,
  })
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.text()).toContain('O diff mudou; revise o contexto.')
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
  await panel.setProps({ trusted: false })
  expect(
    panel.get('[data-testid="ai-preview"]').attributes('disabled'),
  ).toBeDefined()
})
