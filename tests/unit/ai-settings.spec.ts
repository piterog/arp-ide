import { mount, flushPromises } from '@vue/test-utils'
import { beforeEach, expect, it, vi } from 'vitest'
import AiSettings from '../../src/modules/settings/AiSettings.vue'
const invoke = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', () => ({ invoke }))
beforeEach(() => {
  vi.clearAllMocks()
  invoke.mockImplementation(async (command: string) => {
    if (command === 'ai_tools_status')
      return {
        settings: { provider: 'none', model: '' },
        tools: [
          {
            provider: 'claude',
            available: true,
            version: '2.1.352 (Claude Code)',
            validated: true,
          },
          {
            provider: 'codex',
            available: false,
            version: null,
            validated: false,
          },
        ],
      }
  })
})
it('escolhe ferramenta e modelo leve e salva só ao confirmar', async () => {
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(dialog.text()).toContain('Codex (não encontrado)')
  expect(dialog.find('[data-testid="ai-model"]').exists()).toBe(false)
  await dialog.get('[data-testid="ai-provider"]').setValue('claude')
  expect(dialog.get('[data-testid="ai-tool-status"]').text()).toContain(
    '2.1.352 (Claude Code).',
  )
  expect(dialog.get('[data-testid="ai-tool-status"]').text()).toContain(
    'O contexto vai para a Anthropic.',
  )
  expect(dialog.get('[data-testid="ai-light-model"]').text()).toContain(
    'Modelos leves já dão conta do recado',
  )
  await dialog.get('[data-testid="ai-model"]').setValue(' haiku ')
  expect(invoke).toHaveBeenCalledTimes(1)
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  await flushPromises()
  expect(invoke).toHaveBeenLastCalledWith('ai_settings_write', {
    workspaceId: 'workspace',
    settings: { provider: 'claude', model: 'haiku' },
  })
  expect(dialog.emitted('close')).toHaveLength(1)
})
it('mostra a recusa do backend sem fechar', async () => {
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  invoke.mockRejectedValueOnce({
    code: 'INVALID_INPUT',
    message: 'O modelo aceita até 64 letras.',
    retryable: false,
  })
  await dialog.get('[data-testid="ai-provider"]').setValue('codex')
  expect(dialog.get('[data-testid="ai-tool-status"]').text()).toContain(
    'Não encontrado',
  )
  await dialog.get('[data-testid="ai-model"]').setValue('-x')
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  await flushPromises()
  expect(dialog.get('[role="alert"]').text()).toBe(
    'O modelo aceita até 64 letras.',
  )
  expect(dialog.emitted('close')).toBeUndefined()
})
it('cancelar não grava preferências nem inicia geração', async () => {
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  await dialog.get('[data-testid="ai-provider"]').setValue('claude')
  await dialog.get('[data-testid="ai-model"]').setValue('haiku')
  const cancel = dialog
    .findAll('button')
    .find((button) => button.text() === 'Cancelar')
  expect(cancel).toBeDefined()
  await cancel!.trigger('click')
  expect(dialog.emitted('close')).toHaveLength(1)
  expect(invoke.mock.calls.map(([command]) => command)).toEqual([
    'ai_tools_status',
  ])
})
it('escolher nenhuma ferramenta limpa modelo sem iniciar geração', async () => {
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  await dialog.get('[data-testid="ai-provider"]').setValue('claude')
  await dialog.get('[data-testid="ai-model"]').setValue('haiku')
  await dialog.get('[data-testid="ai-provider"]').setValue('none')
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  await flushPromises()
  expect(invoke).toHaveBeenLastCalledWith('ai_settings_write', {
    workspaceId: 'workspace',
    settings: { provider: 'none', model: '' },
  })
  expect(invoke.mock.calls.some(([command]) => command === 'ai_start')).toBe(
    false,
  )
})
it('falha ao ler status impede salvar e mostra o erro', async () => {
  invoke.mockRejectedValueOnce({
    code: 'INTERNAL',
    message: 'Não foi possível ler as preferências.',
    retryable: false,
  })
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(dialog.get('[role="alert"]').text()).toBe(
    'Não foi possível ler as preferências.',
  )
  expect(
    dialog.get('[data-testid="ai-save"]').attributes('disabled'),
  ).toBeDefined()
  expect(invoke.mock.calls.map(([command]) => command)).toEqual([
    'ai_tools_status',
  ])
})

it('distingue ferramenta encontrada e não validada', async () => {
  invoke.mockResolvedValueOnce({
    settings: { provider: 'claude', model: '' },
    tools: [
      {
        provider: 'claude',
        available: true,
        version: '2.1.357',
        validated: false,
      },
    ],
  })
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(dialog.text()).toContain('Claude Code (não validado)')
  expect(dialog.get('[data-testid="ai-tool-status"]').text()).toContain(
    'versão e a identidade',
  )
})

it.each(['claude', 'codex'] as const)(
  'salva %s e reabre a escolha sem iniciar geração',
  async (provider) => {
    let saved = { provider: 'none', model: '' }
    invoke.mockImplementation(
      async (command: string, payload?: { settings: typeof saved }) => {
        if (command === 'ai_tools_status')
          return {
            settings: { ...saved },
            tools: [
              {
                provider: 'claude',
                available: true,
                version: null,
                validated: false,
              },
              {
                provider: 'codex',
                available: true,
                version: null,
                validated: false,
              },
            ],
          }
        if (command === 'ai_settings_write' && payload)
          saved = { ...payload.settings }
      },
    )
    const first = mount(AiSettings, { props: { workspaceId: 'workspace' } })
    await flushPromises()
    await first.get('[data-testid="ai-provider"]').setValue(provider)
    await first.get('[data-testid="ai-model"]').setValue('model-test')
    await first.get('[data-testid="ai-save"]').trigger('click')
    await flushPromises()
    expect(first.emitted('close')).toHaveLength(1)
    first.unmount()
    const reopened = mount(AiSettings, { props: { workspaceId: 'workspace' } })
    await flushPromises()
    expect(
      (reopened.get('[data-testid="ai-provider"]').element as HTMLSelectElement)
        .value,
    ).toBe(provider)
    expect(
      (reopened.get('[data-testid="ai-model"]').element as HTMLInputElement)
        .value,
    ).toBe('model-test')
    expect(invoke.mock.calls.map(([command]) => command)).toEqual([
      'ai_tools_status',
      'ai_settings_write',
      'ai_tools_status',
    ])
    reopened.unmount()
  },
)

it('altera uma escolha existente e reabre a nova ferramenta', async () => {
  let saved = { provider: 'claude', model: 'previous-model' }
  invoke.mockImplementation(
    async (command: string, payload?: { settings: typeof saved }) => {
      if (command === 'ai_tools_status')
        return {
          settings: { ...saved },
          tools: [
            {
              provider: 'claude',
              available: true,
              version: null,
              validated: false,
            },
            {
              provider: 'codex',
              available: true,
              version: null,
              validated: false,
            },
          ],
        }
      if (command === 'ai_settings_write' && payload)
        saved = { ...payload.settings }
    },
  )
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(
    (dialog.get('[data-testid="ai-provider"]').element as HTMLSelectElement)
      .value,
  ).toBe('claude')
  await dialog.get('[data-testid="ai-provider"]').setValue('codex')
  await dialog.get('[data-testid="ai-model"]').setValue('new-model')
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  await flushPromises()
  dialog.unmount()

  const reopened = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(
    (reopened.get('[data-testid="ai-provider"]').element as HTMLSelectElement)
      .value,
  ).toBe('codex')
  expect(
    (reopened.get('[data-testid="ai-model"]').element as HTMLInputElement)
      .value,
  ).toBe('new-model')
  expect(invoke.mock.calls.map(([command]) => command)).toEqual([
    'ai_tools_status',
    'ai_settings_write',
    'ai_tools_status',
  ])
  reopened.unmount()
})

it('falha ao trocar ferramenta preserva a escolha anterior ao reabrir', async () => {
  const saved = { provider: 'claude', model: 'original' }
  invoke.mockImplementation(async (command: string) => {
    if (command === 'ai_tools_status')
      return {
        settings: { ...saved },
        tools: [
          {
            provider: 'claude',
            available: true,
            version: null,
            validated: false,
          },
          {
            provider: 'codex',
            available: true,
            version: null,
            validated: false,
          },
        ],
      }
    if (command === 'ai_settings_write')
      throw { code: 'INTERNAL', message: 'Falha ao salvar.', retryable: false }
  })
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  await dialog.get('[data-testid="ai-provider"]').setValue('codex')
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  await flushPromises()
  expect(dialog.get('[role="alert"]').text()).toBe('Falha ao salvar.')
  expect(dialog.emitted('close')).toBeUndefined()
  dialog.unmount()

  const reopened = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  expect(
    (reopened.get('[data-testid="ai-provider"]').element as HTMLSelectElement)
      .value,
  ).toBe('claude')
  expect(
    (reopened.get('[data-testid="ai-model"]').element as HTMLInputElement)
      .value,
  ).toBe('original')
  reopened.unmount()
})

it('desabilita salvar durante gravação e mantém a tela aberta em falha', async () => {
  let rejectWrite!: (reason: unknown) => void
  invoke.mockImplementationOnce(async () => ({
    settings: { provider: 'none', model: '' },
    tools: [],
  }))
  invoke.mockImplementationOnce(
    () =>
      new Promise((_, reject) => {
        rejectWrite = reject
      }),
  )
  const dialog = mount(AiSettings, { props: { workspaceId: 'workspace' } })
  await flushPromises()
  await dialog.get('[data-testid="ai-save"]').trigger('click')
  expect(
    dialog.get('[data-testid="ai-save"]').attributes('disabled'),
  ).toBeDefined()
  rejectWrite({
    code: 'INTERNAL',
    message: 'Falha ao salvar.',
    retryable: false,
  })
  await flushPromises()
  expect(dialog.get('[role="alert"]').text()).toBe('Falha ao salvar.')
  expect(dialog.emitted('close')).toBeUndefined()
  expect(
    dialog.get('[data-testid="ai-save"]').attributes('disabled'),
  ).toBeUndefined()
  expect(invoke.mock.calls.map(([command]) => command)).toEqual([
    'ai_tools_status',
    'ai_settings_write',
  ])
})
