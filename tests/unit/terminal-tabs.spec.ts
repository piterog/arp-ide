import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import TerminalPanel from '../../src/modules/terminal/TerminalPanel.vue'

describe('abas do terminal', () => {
  it('limita as abas e preserva as sessões ao alternar', async () => {
    const panel = mount(TerminalPanel, {
      props: { workspaceId: 'workspace', trusted: true, visible: false },
      global: {
        stubs: {
          TerminalSession: {
            template: '<div class="session" />',
            methods: { open: vi.fn(), close: () => Promise.resolve(true) },
          },
        },
      },
    })
    for (let index = 0; index < 4; index++) {
      await panel.get('[data-testid="terminal-add"]').trigger('click')
    }
    expect(panel.findAll('.session')).toHaveLength(4)
    expect(
      panel.get('[data-testid="terminal-add"]').attributes('disabled'),
    ).toBeDefined()
    await panel.findAll('[role="tab"]')[0]!.trigger('click')
    expect(panel.findAll('.session')).toHaveLength(4)
    expect(panel.findAll('[role="tab"]')[0]!.attributes('aria-selected')).toBe(
      'true',
    )
    await panel.get('[data-testid="terminal-remove"]').trigger('click')
    expect(panel.findAll('.session')).toHaveLength(3)
    expect(
      panel.get('[data-testid="terminal-add"]').attributes('disabled'),
    ).toBeUndefined()
    await panel.setProps({ trusted: false })
    expect(
      panel.get('[data-testid="terminal-add"]').attributes('disabled'),
    ).toBeDefined()
    panel.unmount()
  })
  it('mantém a aba quando o encerramento da sessão falha', async () => {
    const close = vi.fn().mockResolvedValue(false)
    const panel = mount(TerminalPanel, {
      props: { workspaceId: 'workspace', trusted: true, visible: false },
      global: {
        stubs: {
          TerminalSession: {
            template: '<div />',
            methods: { open: vi.fn(), close },
          },
        },
      },
    })
    await panel.get('[data-testid="terminal-add"]').trigger('click')
    await panel.get('[data-testid="terminal-remove"]').trigger('click')
    await vi.waitFor(() => expect(close).toHaveBeenCalled())
    expect(panel.findAll('[role="tab"]')).toHaveLength(1)
    panel.unmount()
  })
})

describe('controle de abas por ID (D2)', () => {
  function mountTabs() {
    const open = vi.fn()
    const close = vi.fn().mockResolvedValue(true)
    const panel = mount(TerminalPanel, {
      props: { workspaceId: 'workspace', trusted: true, visible: false },
      global: {
        stubs: {
          TerminalSession: {
            name: 'TerminalSession',
            template: '<div class="session" />',
            methods: { open, close },
          },
        },
      },
    })
    const tabs = () => panel.findAll('[role="tab"]')
    const add = () => panel.get('[data-testid="terminal-add"]').trigger('click')
    const remove = (index: number) =>
      panel.findAll('[data-testid="terminal-remove"]')[index]!.trigger('click')
    const alias = () => panel.get('input')
    return { panel, open, close, tabs, add, remove, alias }
  }

  it('inicia uma vez por gesto, fecha aba inativa e volta a zero abas', async () => {
    const { panel, open, close, tabs, add, remove } = mountTabs()
    expect(tabs()).toHaveLength(0)
    await add()
    await add()
    expect(open).toHaveBeenCalledTimes(2)
    const activeId = tabs()[1]!.attributes('id')
    await remove(0)
    expect(close).toHaveBeenCalledOnce()
    expect(tabs()).toHaveLength(1)
    expect(tabs()[0]!.attributes('id')).toBe(activeId)
    expect(tabs()[0]!.attributes('aria-selected')).toBe('true')
    await remove(0)
    expect(tabs()).toHaveLength(0)
    expect(open).toHaveBeenCalledTimes(2)
    expect(
      panel.get('[data-testid="terminal-add"]').attributes('disabled'),
    ).toBeUndefined()
    panel.unmount()
  })

  it('edita por duplo clique e F2, cancela e volta ao último diretório', async () => {
    const { panel, tabs, add, alias } = mountTabs()
    await add()
    const session = panel.getComponent({ name: 'TerminalSession' })
    session.vm.$emit('folder', 'projeto')
    await tabs()[0]!.trigger('dblclick')
    await alias().setValue('  testes  ')
    await alias().trigger('keydown', { key: 'Enter' })
    session.vm.$emit('folder', 'src')
    await tabs()[0]!.trigger('keydown', { key: 'F2' })
    expect((alias().element as HTMLInputElement).value).toBe('testes')
    await alias().setValue('outro')
    await alias().trigger('keydown', { key: 'Escape' })
    expect(tabs()[0]!.text()).toBe('testes')
    await tabs()[0]!.trigger('dblclick')
    await alias().setValue('cancelado')
    await alias().trigger('blur')
    expect(tabs()[0]!.text()).toBe('testes')
    await tabs()[0]!.trigger('keydown', { key: 'F2' })
    await alias().setValue(' ')
    await alias().trigger('keydown', { key: 'Enter' })
    expect(tabs()[0]!.text()).toBe('src')
    panel.unmount()
  })

  it('rejeita controles e excesso de caracteres e admite 64 caracteres Unicode', async () => {
    const { panel, tabs, add, alias } = mountTabs()
    await add()
    await tabs()[0]!.trigger('dblclick')
    for (const invalid of ['a\u202eb', 'a\u0007b', 'a'.repeat(65)]) {
      await alias().setValue(invalid)
      await alias().trigger('keydown', { key: 'Enter' })
      expect(alias().attributes('aria-invalid')).toBe('true')
    }
    await alias().setValue('🌿'.repeat(64))
    await alias().trigger('keydown', { key: 'Enter' })
    expect(tabs()[0]!.text()).toBe('🌿'.repeat(64))
    panel.unmount()
  })
})

describe('abertura automática', () => {
  it('abre um terminal ao mostrar o painel confiável, sem reabrir ao fechar a última aba', async () => {
    const open = vi.fn()
    const panel = mount(TerminalPanel, {
      props: { workspaceId: 'workspace', trusted: false, visible: true },
      global: {
        stubs: {
          TerminalSession: {
            template: '<div class="session" />',
            methods: { open, close: () => Promise.resolve(true) },
          },
        },
      },
    })
    const tabs = () => panel.findAll('[role="tab"]')
    expect(tabs()).toHaveLength(0)
    await panel.setProps({ trusted: true })
    await vi.waitFor(() => expect(open).toHaveBeenCalledOnce())
    expect(tabs()).toHaveLength(1)
    const tab = panel.get('.terminal-tab')
    expect(tab.find('[role="tab"]').exists()).toBe(true)
    expect(tab.find('[data-testid="terminal-remove"]').exists()).toBe(true)
    await panel.get('[data-testid="terminal-remove"]').trigger('click')
    await vi.waitFor(() => expect(tabs()).toHaveLength(0))
    expect(open).toHaveBeenCalledOnce()
    await panel.setProps({ visible: false })
    await panel.setProps({ visible: true })
    await vi.waitFor(() => expect(open).toHaveBeenCalledTimes(2))
    expect(tabs()).toHaveLength(1)
    panel.unmount()
  })
})
