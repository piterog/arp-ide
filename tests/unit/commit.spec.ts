import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import CommitPanel from '../../src/modules/ai/CommitPanel.vue'
import type {
  GenerationReview,
  ToolBlockedReason,
} from '../../src/shared/contracts/poc'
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
  generation: null as GenerationReview | null,
  blockedReason: null as ToolBlockedReason | null,
}
beforeEach(() => {
  vi.clearAllMocks()
  mock.changed = undefined
  preview.generation = {
    permitId: 'permit',
    provider: 'claude',
    model: 'haiku',
    destination: 'Anthropic',
    version: '1.2.3',
    policyRevision: 'fixture-policy',
    expiresInMs: 60000,
  }
  preview.blockedReason = null
  aiTools = {
    settings: { provider: 'claude', model: 'haiku' },
    tools: [
      {
        provider: 'claude',
        available: true,
        version: '2.1.0 (Claude Code)',
        validated: true,
      },
      { provider: 'codex', available: false, version: null, validated: false },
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
    permitId: 'permit',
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
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeDefined()
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    (panel.get('[data-testid="ai-title"]').element as HTMLInputElement).value,
  ).toBe('Edição manual')
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeUndefined()
})
it('mantém utilizável um rascunho inteiramente manual após mudança do índice', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-title"]').setValue('Mensagem manual')
  mock.changed?.()
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeUndefined()
  await panel.get('[data-testid="ai-use"]').trigger('click')
  expect(panel.emitted('use')).toEqual([['Mensagem manual']])
})
it('preserva rascunho e bloqueia uso quando regras mudam durante geração', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-title"]').setValue('Edição manual')
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  mock.invoke.mockImplementation(async (command, args) => {
    if (command === 'ai_start' && args.request.type === 'generate') {
      args.onResult.onmessage({
        operationId: 'operation',
        reply: {
          type: 'error',
          data: {
            code: 'CONFLICT',
            message:
              'O diff ou as regras mudaram; prepare e revise um novo contexto.',
            retryable: false,
          },
        },
      })
      return { id: 'operation' }
    }
  })
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  expect(panel.text()).toContain('O diff ou as regras mudaram')
  expect(
    (panel.get('[data-testid="ai-title"]').element as HTMLInputElement).value,
  ).toBe('Edição manual')
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeDefined()
})
it('bloqueia uso da sugestão ao revogar confiança sem apagar o texto', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-title"]').setValue('Edição manual')
  await panel.setProps({ trusted: false })
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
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
  preview.generation = null
  aiTools = {
    settings: { provider: 'none', model: '' },
    tools: [
      { provider: 'claude', available: true, version: null, validated: true },
    ],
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
    tools: [
      { provider: 'codex', available: false, version: null, validated: false },
    ],
  }
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.get('[data-testid="ai-generate"]').attributes('title')).toBe(
    'Codex não foi encontrado nesta conta. Instale e faça login pelo terminal.',
  )
})

it('permite prévia e edição manual, mas bloqueia geração com ferramenta não validada', async () => {
  preview.generation = null
  aiTools = {
    settings: { provider: 'claude', model: '' },
    tools: [
      {
        provider: 'claude',
        available: true,
        version: '2.1.357',
        validated: false,
      },
    ],
  }
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('title'),
  ).toContain('identidade')
  await panel.get('[data-testid="ai-title"]').setValue('Mensagem manual')
  expect(
    panel.get('[data-testid="ai-use"]').attributes('disabled'),
  ).toBeUndefined()
  expect(
    mock.invoke.mock.calls.filter(
      ([command, args]) =>
        command === 'ai_start' && args.request.type === 'generate',
    ),
  ).toHaveLength(0)
})

it('não usa status validado como autorização quando a prévia não tem permit', async () => {
  preview.generation = null
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
})

it('usa metadados da preparação e aceita review mesmo com status ainda não preparado', async () => {
  aiTools = {
    settings: { provider: 'claude', model: 'haiku' },
    tools: [
      {
        provider: 'claude',
        available: true,
        version: null,
        validated: false,
        blockedReason: 'notPrepared',
      },
    ],
  }
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  expect(panel.get('[data-testid="ai-generation-review"]').text()).toContain(
    '1.2.3',
  )
  expect(panel.get('[data-testid="ai-generation-review"]').text()).toContain(
    'Anthropic',
  )
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeUndefined()
})

it('consome a autorização na tentativa e exige nova preparação para repetir', async () => {
  panel = mount(CommitPanel, {
    props: { workspaceId: 'workspace', trusted: true },
  })
  await panel.get('[data-testid="ai-preview"]').trigger('click')
  await flushPromises()
  await panel.get('[data-testid="ai-generate"]').trigger('click')
  await flushPromises()
  expect(
    panel.get('[data-testid="ai-generate"]').attributes('disabled'),
  ).toBeDefined()
})
