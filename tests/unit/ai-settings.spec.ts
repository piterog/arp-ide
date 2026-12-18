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
          },
          { provider: 'codex', available: false, version: null },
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
    '2.1.352 (Claude Code). O contexto vai para a Anthropic.',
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
