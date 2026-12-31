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
  default: {
    template: '<div />',
    methods: {
      focus() {},
      scheduleCheck() {},
      view() {
        return undefined
      },
    },
  },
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

async function fileCommand(app: ReturnType<typeof mount>, command: string) {
  await app.get('[role="menubar"] [aria-label="Arquivo"]').trigger('click')
  await app.get(`[data-command="${command}"]`).trigger('click')
}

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
        label: 'demo',
        analysis: {
          state: 'defined',
          target: { phpTarget: '7.0', laravelMajor: null },
          source: 'manual',
          generation: 0,
        },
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
    })
    expect(invokeMock).toHaveBeenCalledWith('workspace_session_read', {
      workspaceId: 'cli',
    })
    expect(app.get('[data-testid="trust-dialog"] h2').text()).toBe(
      'Confiar em demo?',
    )
    await app.get('[data-testid="trust-later"]').trigger('click')
    expect(app.find('[data-testid="trust-dialog"]').exists()).toBe(false)
    expect(app.get('[data-testid="workspace-trust"]').text()).toBe(
      'Confiar no projeto',
    )
    await fileCommand(app, 'project.close')
    await flushPromises()
    expect(app.find('[data-testid="workspace-open"]').exists()).toBe(true)
    expect(
      invokeMock.mock.calls.filter(([name]) => name === 'workspace_open'),
    ).toHaveLength(1)
    expect(
      invokeMock.mock.calls.some(([name]) => name === 'workspace_set_trust'),
    ).toBe(false)
  })

  it('abre o seletor Rust sem alvo prévio e não mostra a raiz', async () => {
    invokeMock.mockResolvedValueOnce({
      id: '123e4567-e89b-42d3-a456-426614174000',
      label: 'demo',
      analysis: {
        state: 'defined',
        target: { phpTarget: '7.1', laravelMajor: null },
        source: 'manual',
        generation: 0,
      },
      trust: 'untrusted',
    })
    const app = mount(App)
    await flushPromises()

    expect(app.find('#target').exists()).toBe(false)
    await fileCommand(app, 'project.open')
    await flushPromises()

    expect(invokeMock).toHaveBeenCalledWith('workspace_open', {})
    expect(app.text()).toContain('Workspace aberto nesta janela.')
    expect(app.text()).not.toContain('/home/')
  })

  it('permite ao painel principal criar uma janela isolada', async () => {
    invokeMock.mockResolvedValueOnce('workspace-demo')
    const app = mount(App)
    await flushPromises()

    await fileCommand(app, 'window.new')

    expect(invokeMock).toHaveBeenCalledWith('workspace_window_new')
    expect(app.text()).toContain('Nova janela de workspace aberta.')
  })

  it('abre somente um caminho relativo pelo comando de arquivo tipado', async () => {
    invokeMock
      .mockResolvedValueOnce({
        id: '123e4567-e89b-42d3-a456-426614174000',
        label: 'demo',
        analysis: {
          state: 'defined',
          target: { phpTarget: '7.0', laravelMajor: null },
          source: 'manual',
          generation: 0,
        },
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
    expect(app.find('#relative-file-path').exists()).toBe(false)
    await fileCommand(app, 'files.openPath')
    await vi.dynamicImportSettled()
    await flushPromises()
    const path = app.get('#relative-file-path')
    await path.setValue('../outside.php')
    await app.get('dialog.quick-open form').trigger('submit')
    expect(app.get('dialog.quick-open [role="alert"]').text()).toContain(
      'relativo',
    )
    expect(invokeMock).not.toHaveBeenCalledWith('file_read', expect.anything())
    await path.setValue('src/hello.php')
    await app.get('dialog.quick-open form').trigger('submit')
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
      label: 'demo',
      analysis: {
        state: 'defined',
        target: { phpTarget: '7.0', laravelMajor: null },
        source: 'manual',
        generation: 0,
      },
      trust: 'untrusted',
    })
    const app = mount(App)
    await flushPromises()
    await app.get('[data-testid="workspace-open"]').trigger('click')
    await flushPromises()
    const editor = app.getComponent(EditorWorkspace)
    editor.vm.$emit('dirtyChanged', true)
    await flushPromises()
    await fileCommand(app, 'project.close')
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
    await fileCommand(app, 'project.close')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_close', { id: 'demo' })
  })

  it('altera confiança explicitamente e fecha o workspace por ID', async () => {
    invokeMock
      .mockResolvedValueOnce({
        id: '123e4567-e89b-42d3-a456-426614174000',
        label: 'demo',
        analysis: {
          state: 'defined',
          target: { phpTarget: '7.0', laravelMajor: null },
          source: 'manual',
          generation: 0,
        },
        trust: 'untrusted',
      })
      .mockImplementation(async (command) =>
        command === 'workspace_set_trust'
          ? {
              id: '123e4567-e89b-42d3-a456-426614174000',
              label: 'demo',
              analysis: {
                state: 'defined',
                target: { phpTarget: '7.0', laravelMajor: null },
                source: 'manual',
                generation: 0,
              },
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
    await app.get('[data-testid="trust-accept"]').trigger('click')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_set_trust', {
      id: '123e4567-e89b-42d3-a456-426614174000',
      trust: 'trusted',
    })
    expect(app.find('[data-testid="trust-dialog"]').exists()).toBe(false)
    expect(app.get('[data-testid="workspace-trust"]').text()).toBe(
      'Revogar confiança',
    )
    await fileCommand(app, 'project.close')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_close', {
      id: '123e4567-e89b-42d3-a456-426614174000',
    })
    expect(app.find('[data-testid="workspace-open"]').exists()).toBe(true)
  })
})

describe('abertura sem alvo prévio e análise adiada', () => {
  const pending = {
    id: '123e4567-e89b-42d3-a456-426614174000',
    label: 'repo',
    analysis: { state: 'pending', reason: 'missing', generation: 0 },
    trust: 'untrusted',
  }

  it('separa as pastas homônimas pelo identificador da abertura', async () => {
    const labels = new Set<string>()
    for (const id of [pending.id, '87654321-13cb-4321-a111-000000000999']) {
      invokeMock
        .mockReset()
        .mockResolvedValueOnce({ ...pending, id })
        .mockImplementation(async (name) =>
          name === 'workspace_list_children'
            ? { entries: [], truncated: false }
            : null,
        )
      const app = mount(App)
      await flushPromises()
      expect(invokeMock).toHaveBeenNthCalledWith(1, 'workspace_open', {
        startup: true,
      })
      const label = app.get('[data-testid="workspace-label"]').text()
      expect(label).toContain('repo')
      expect(label).toContain(id.slice(-6))
      labels.add(label)
      app.unmount()
    }
    expect(labels.size).toBe(2)
  })

  it('adia, restaura arquivo e troca o alvo sem iniciar LSP nem mudar confiança', async () => {
    const path = 'src/demo.php'
    const target = { phpTarget: '8.2', laravelMajor: null }
    invokeMock.mockImplementation(async (command) => {
      switch (command) {
        case 'workspace_open':
          return pending
        case 'workspace_list_children':
          return { entries: [], truncated: false }
        case 'workspace_session_read':
          return {
            skipped: 0,
            layout: {
              version: 1,
              tabs: [{ path, line: 1, column: 1 }],
              active: path,
              dimensions: { project: 248, right: 320, bottom: 260 },
            },
          }
        case 'file_read':
          return {
            revision: { path, digest: 'a'.repeat(64), encoding: 'utf8' },
            text: '<?php',
            eol: 'lf',
            readOnly: false,
          }
        case 'workspace_set_target':
          return {
            ...pending,
            analysis: {
              state: 'defined',
              generation: 1,
              source: 'manual',
              target,
            },
          }
        default:
          return null
      }
    })
    const app = mount(App)
    await flushPromises()
    expect(app.find('#target').exists()).toBe(false)
    await app.get('[data-testid="workspace-open"]').trigger('click')
    await vi.dynamicImportSettled()
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_open', {})
    expect(invokeMock).toHaveBeenCalledWith('file_read', {
      workspaceId: pending.id,
      path,
    })
    await app.get('[data-testid="analysis-later"]').trigger('click')
    expect(app.find('[data-testid="analysis-later"]').exists()).toBe(false)
    await app.get('[data-testid="analysis-choose"]').trigger('click')
    const select = app.get<HTMLSelectElement>('[data-testid="analysis-target"]')
    const php = Array.from(select.element.options).find(
      (option) => option.text.trim() === 'PHP 8.2',
    )
    expect(php).toBeDefined()
    await select.setValue(php!.value)
    await app.get('[data-testid="analysis-apply"]').trigger('click')
    await flushPromises()
    expect(invokeMock).toHaveBeenCalledWith('workspace_set_target', {
      workspaceId: pending.id,
      generation: 0,
      target,
    })
    expect(app.text()).toContain('PHP 8.2')
    expect(app.text()).toContain('demo.php')
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      'language_start',
    )
    expect(invokeMock.mock.calls.map(([name]) => name)).not.toContain(
      'workspace_set_trust',
    )
  })
})
