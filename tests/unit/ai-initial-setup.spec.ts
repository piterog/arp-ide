import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import AiInitialSetup from '../../src/modules/settings/AiInitialSetup.vue'

it('permite adiar ou escolher nenhuma sem fornecer dados de projeto', async () => {
  const panel = mount(AiInitialSetup, { props: { tools: [] } })
  await panel.get('[data-testid="ai-setup-later"]').trigger('click')
  expect(panel.emitted('later')).toHaveLength(1)
  await panel.get('[data-testid="ai-setup-none"]').trigger('click')
  expect(panel.emitted('save')).toEqual([[{ provider: 'none', model: '' }]])
})

it.each(['claude', 'codex'] as const)(
  'prepara a escolha de %s e mostra que presença não comprova login',
  async (provider) => {
    const panel = mount(AiInitialSetup, {
      props: {
        tools: [
          {
            provider,
            available: true,
            version: null,
            validated: false,
            blockedReason: 'notValidated',
          },
        ],
      },
    })
    await panel.get('[data-testid="ai-setup-configure"]').trigger('click')
    await panel.get('[data-testid="ai-setup-provider"]').setValue(provider)
    await panel.get('[data-testid="ai-setup-model"]').setValue(' example ')
    expect(panel.text()).toContain('não confirma que você fez login')
    await panel.get('[data-testid="ai-setup-save"]').trigger('click')
    expect(panel.emitted('save')).toEqual([[{ provider, model: 'example' }]])
  },
)

it('mostra falha de armazenamento e impede ações enquanto salva', () => {
  const panel = mount(AiInitialSetup, {
    props: { tools: [], saving: true, error: 'Falha ao salvar.' },
  })
  expect(panel.get('[role="alert"]').text()).toBe('Falha ao salvar.')
  expect(
    panel.get('[data-testid="ai-setup-none"]').attributes('disabled'),
  ).toBeDefined()
  expect(
    panel.get('[data-testid="ai-setup-later"]').attributes('disabled'),
  ).toBeDefined()
})

it('adiar durante a configuração não salva a escolha nem conclui a etapa', async () => {
  const panel = mount(AiInitialSetup, { props: { tools: [] } })
  await panel.get('[data-testid="ai-setup-configure"]').trigger('click')
  await panel.get('[data-testid="ai-setup-provider"]').setValue('codex')
  await panel.get('[data-testid="ai-setup-model"]').setValue('fixture')
  await panel.get('[data-testid="ai-setup-later"]').trigger('click')

  expect(panel.emitted('later')).toEqual([[]])
  expect(panel.emitted('save')).toBeUndefined()
})

it('mostra ferramenta ausente sem afirmar autenticação ou impedir a escolha', async () => {
  const panel = mount(AiInitialSetup, {
    props: {
      tools: [
        {
          provider: 'codex',
          available: false,
          version: null,
          validated: false,
          blockedReason: 'missing',
        },
      ],
    },
  })
  expect(panel.text()).toContain('não encontrada')
  expect(panel.text()).toContain('não confirma que você fez login')
  await panel.get('[data-testid="ai-setup-configure"]').trigger('click')
  await panel.get('[data-testid="ai-setup-provider"]').setValue('codex')
  await panel.get('[data-testid="ai-setup-save"]').trigger('click')
  expect(panel.emitted('save')).toEqual([[{ provider: 'codex', model: '' }]])
})

it('desabilita seleção e salvamento enquanto uma gravação está em andamento', async () => {
  const panel = mount(AiInitialSetup, { props: { tools: [] } })
  await panel.get('[data-testid="ai-setup-configure"]').trigger('click')
  await panel.setProps({ saving: true })
  for (const id of ['provider', 'model', 'save', 'none', 'later']) {
    expect(
      panel.get(`[data-testid="ai-setup-${id}"]`).attributes('disabled'),
    ).toBeDefined()
  }
  await panel.get('[data-testid="ai-setup-save"]').trigger('click')
  expect(panel.emitted('save')).toBeUndefined()
})
