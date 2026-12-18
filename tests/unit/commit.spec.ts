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
let aiTools: unknown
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
  aiTools = {
    settings: { provider: 'claude', model: 'haiku' },
    tools: [
      { provider: 'claude', available: true, version: '2.1.0 (Claude Code)' },
      { provider: 'codex', available: false, version: null },
    ],
  }
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'ai_tools_status') return aiTools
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
                  usage: '120 tokens de entrada, 30 de saída',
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
  await flushPromises()
  expect(mock.invoke.mock.calls.map(([command]) => command)).toEqual([
    'ai_tools_status',
  ])
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.text()).toContain('+dados')
  expect(panel.get('[data-testid="ai-destination"]').text()).toBe(
    'Destino: Claude Code, modelo haiku, contexto enviado à Anthropic.',
  )
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeUndefined()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  expect(
    (panel.get('[data-testid="ai-title"]').element as HTMLInputElement).value,
  ).toBe('Atualiza 1 arquivo')
  expect(panel.text()).toContain('Consumo: 120 tokens de entrada, 30 de saída')
  expect(
    mock.invoke.mock.calls.find(
      ([command, args]) =>
        command === 'ai_start' && args.request.type === 'generate',
    )?.[1].request,
  ).toEqual({
    type: 'generate',
    contextId: 'context',
    provider: 'claude',
    model: 'haiku',
  })
  await panel
    .get('[data-testid="ai-title"]')
    .setValue('Mensagem revisada pelo usuário')
  await panel.get('[data-testid="ai-body"]').setValue('Detalhe.')
  await panel.get('[data-testid="ai-use"]').trigger('click')
  expect(panel.emitted('use')).toEqual([
    ['Mensagem revisada pelo usuário\n\nDetalhe.'],
  ])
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
it('explica a falta de ferramenta configurada ou instalada', async () => {
  aiTools = {
    settings: { provider: 'none', model: '' },
    tools: [{ provider: 'claude', available: true, version: null }],
  }
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  const button = panel.get('[data-testid="ai-generate"]')
  expect(button.attributes('disabled')).toBeDefined()
  expect(button.attributes('title')).toContain('Editar › Preferências de IA')
  aiTools = {
    settings: { provider: 'codex', model: '' },
    tools: [{ provider: 'codex', available: false, version: null }],
  }
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.get('[data-testid="ai-generate"]').attributes('title')).toBe(
    'Codex não foi encontrado nesta conta. Instale e faça login pelo terminal.',
  )
})
