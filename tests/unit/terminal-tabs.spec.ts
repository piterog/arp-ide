import { mount } from '@vue/test-utils'
import { describe, expect, it, vi } from 'vitest'
import TerminalPanel from '../../src/modules/terminal/TerminalPanel.vue'

describe('abas do terminal', () => {
  it('limita as abas e preserva as sessões ao alternar', async () => {
    const panel = mount(TerminalPanel, {
      props: { workspaceId: 'workspace', trusted: true },
      global: {
        stubs: {
          TerminalSession: {
            template: '<div class="session" />',
            methods: { close: () => Promise.resolve(true) },
          },
        },
      },
    })
    for (let index = 0; index < 3; index++) {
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
      props: { workspaceId: 'workspace', trusted: true },
      global: {
        stubs: { TerminalSession: { template: '<div />', methods: { close } } },
      },
    })
    await panel.get('[data-testid="terminal-add"]').trigger('click')
    await panel.get('[data-testid="terminal-remove"]').trigger('click')
    await vi.waitFor(() => expect(close).toHaveBeenCalled())
    expect(panel.findAll('[role="tab"]')).toHaveLength(2)
    panel.unmount()
  })
})
