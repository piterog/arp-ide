import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import App from '../../src/App.vue'
import EditorWorkspace from '../../src/modules/editor/EditorWorkspace.vue'

enableAutoUnmount(afterEach)
vi.mock('../../src/modules/search/stream', () => ({
  consumeSearch: vi.fn(),
  closeSearch: vi.fn(),
  searchMessage: String,
}))

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
vi.mock('@tauri-apps/api/window', () => ({
  getCurrentWindow: () => ({ label: 'main' }),
}))

vi.mock('../../src/modules/editor/EditorPanel.vue', () => ({
  __esModule: true,
  default: { template: '<div />', methods: { focus() {}, scheduleCheck() {} } },
}))
vi.mock('../../src/modules/terminal/TerminalPanel.vue', () => ({
  __esModule: true,
  default: { template: '<div />' },
}))

vi.mock('../../src/modules/git/GitPanel.vue', () => ({
  __esModule: true,
  default: { template: '<div />' },
}))
vi.mock('../../src/modules/search/SearchPanel.vue', () => ({
  __esModule: true,
  default: { template: '<div />' },
}))
vi.mock('../../src/modules/ai/CommitPanel.vue', () => ({
  __esModule: true,
  default: { template: '<div />' },
}))
const invokeMock = vi.mocked(invoke)

beforeEach(() => {
  invokeMock
    .mockReset()
    .mockResolvedValueOnce(null)
    .mockImplementation(async (command) => {
      if (command === 'workspace_list_children')
        return { entries: [], truncated: false }
      return null
    })
})

describe('shell de workspace', () => {
  it('carrega a seleção do terminal sem seletor, caminho ou confiança automática', async () => {
    invokeMock
      .mockReset()
      .mockResolvedValueOnce({
        id: 'cli',
        phpTarget: '7.0',
        laravelMajor: null,
        trust: 'untrusted',
      })
      .mockImplementation(async (command) =>
        command === 'workspace_list_children'
          ? { entries: [], truncated: false }
          : null,
      )
    const app = mount(App)
    await flushPromises()
    expect(invokeMock).toHaveBeenNthCalledWith(1, 'workspace_open', {
      startup: true,
      phpTarget: '7.0',
      laravelMajor: null,
    })
    expect(invokeMock).toHaveBeenCalledWith('workspace_session_read', {
      workspaceId: 'cli',
    })
    expect(app.get('[data-testid="workspace-trust"]').text()).toBe(
      'Confiar no projeto',
    )
    await app.get('[data-testid="workspace-close"]').trigger('click')
    await flushPromises()
    expect(app.find('[data-testid="workspace-open"]').exists()).toBe(true)
    expect(
      invokeMock.mock.calls.filter(([name]) => name === 'workspace_open'),
    ).toHaveLength(1)
  })

  it('envia somente o alvo escolhido ao seletor Rust e não mostra a raiz', async () => {
    invokeMock.mockResolvedValueOnce({
      id: '123e4567-e89b-42d3-a456-426614174000',
      phpTarget: '7.1',
      laravelMajor: null,
      trust: 'untrusted',
    })
    const app = mount(App)
    await flushPromises()

    await app.get('#target').setValue(1)
    await app.get('[data-testid="workspace-open"]').trigger('click')
    await flushPromises()

    expect(invokeMock).toHaveBeenCalledWith('workspace_open', {
      phpTarget: '7.1',
      laravelMajor: null,
    })
    expect(app.text()).toContain('Workspace aberto nesta janela.')
    expect(app.text()).not.toContain('/home/')
  })

  it('permite ao painel principal criar uma janela isolada', async () => {
    invokeMock.mockResolvedValueOnce('workspace-demo')
    const app = mount(App)
    await flushPromises()

    await app.get('[data-testid="new-window"]').trigger('click')

    expect(invokeMock).toHaveBeenCalledWith('workspace_window_new')
    expect(app.text()).toContain('Nova janela de workspace aberta.')
  })

  it('abre somente um caminho relativo pelo comando de arquivo tipado', async () => {
    invokeMock
      .mockResolvedValueOnce({
        id: '123e4567-e89b-42d3-a456-426614174000',
        phpTarget: '7.0',
        laravelMajor: null,
        trust: 'untrusted',
      })
      .mockImplementation(async (command) =>
        command === 'file_read'
          ? {
              revision: {
                path: 'src/hello.php',
                digest: 'a'.repeat(64),
                encoding: 'utf8',
              },
              text: '<?php echo "Olá";\n',
              eol: 'lf',
              readOnly: false,
            }
          : command === 'workspace_list_children'
            ? { entries: [], truncated: false }
            : null,
      )
    const app = mount(App)
    await flushPromises()

    await app.get('[data-testid="workspace-open"]').trigger('click')
    await flushPromises()
    await app.get('#relative-file-path').setValue('src/hello.php')
    await app.get('form').trigger('submit')
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('file_read', {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      path: 'src/hello.php',
    })
    expect(app.get('[aria-current="page"]').text()).toBe('hello.php')
    expect(app.text()).not.toContain('/home/')
  })

  it('mantém a janela protegida enquanto uma aba está alterada', async () => {
    invokeMock.mockResolvedValueOnce({
      id: 'demo',
      phpTarget: '7.0',
      laravelMajor: null,
      trust: 'untrusted',
    })
    const app = mount(App)
    await flushPromises()
    await app.get('[data-testid="workspace-open"]').trigger('click')
    await flushPromises()
    const editor = app.getComponent(EditorWorkspace)
    editor.vm.$emit('dirtyChanged', true)
    await flushPromises()
    await app.get('[data-testid="workspace-close"]').trigger('click')
    expect(invokeMock).toHaveBeenCalledWith('workspace_mark_dirty', {
      workspaceId: 'demo',
      dirty: true,
    })
    expect(invokeMock).not.toHaveBeenCalledWith(
      'workspace_close',
      expect.anything(),
    )
    expect(app.text()).toContain('Salve as abas')
    editor.vm.$emit('dirtyChanged', false)
    await app.get('[data-testid="workspace-close"]').trigger('click')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_close', { id: 'demo' })
  })

  it('altera confiança explicitamente e fecha o workspace por ID', async () => {
    invokeMock
      .mockResolvedValueOnce({
        id: '123e4567-e89b-42d3-a456-426614174000',
        phpTarget: '7.0',
        laravelMajor: null,
        trust: 'untrusted',
      })
      .mockImplementation(async (command) =>
        command === 'workspace_set_trust'
          ? {
              id: '123e4567-e89b-42d3-a456-426614174000',
              phpTarget: '7.0',
              laravelMajor: null,
              trust: 'trusted',
            }
          : command === 'workspace_list_children'
            ? { entries: [], truncated: false }
            : null,
      )
    const app = mount(App)
    await flushPromises()

    await app.get('[data-testid="workspace-open"]').trigger('click')
    await flushPromises()
    await app.get('[data-testid="workspace-trust"]').trigger('click')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_set_trust', {
      id: '123e4567-e89b-42d3-a456-426614174000',
      trust: 'trusted',
    })
    await app.get('[data-testid="workspace-close"]').trigger('click')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_close', {
      id: '123e4567-e89b-42d3-a456-426614174000',
    })
    expect(app.find('[data-testid="workspace-open"]').exists()).toBe(true)
  })
})
