import { mount, flushPromises } from '@vue/test-utils'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import TerminalPanel from '../../src/modules/terminal/TerminalSession.vue'
import type { TerminalFrame } from '../../src/shared/contracts/poc'

const mock = vi.hoisted(() => ({
  invoke: vi.fn(),
  write: vi.fn(),
  dispose: vi.fn(),
  fit: vi.fn(),
  focus: vi.fn(),
  input: undefined as ((data: string) => void) | undefined,
}))
vi.mock('@tauri-apps/api/core', () => ({
  invoke: mock.invoke,
  Channel: class {
    onmessage?: (frame: TerminalFrame) => void
  },
}))
vi.mock('@xterm/xterm', () => ({
  Terminal: class {
    rows = 24
    cols = 80
    open() {}
    loadAddon() {}
    focus = mock.focus
    write = mock.write
    dispose = mock.dispose
    onData(fn: (data: string) => void) {
      mock.input = fn
    }
  },
}))
vi.mock('@xterm/addon-fit', () => ({
  FitAddon: class {
    fit = mock.fit
  },
}))
const workspaceId = '123e4567-e89b-42d3-a456-426614174000'
const terminalId = '123e4567-e89b-42d3-a456-426614174001'
let panel: ReturnType<typeof mount> | undefined
const closeSession = () =>
  (panel!.vm as unknown as { close: () => Promise<boolean> }).close()
beforeEach(() => {
  vi.clearAllMocks()
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe() {}
      disconnect() {}
    },
  )
})
afterEach(async () => {
  panel?.unmount()
  panel = undefined
  await flushPromises()
  vi.unstubAllGlobals()
})

describe('terminal autorizado', () => {
  it('exige confiança e ação explícita para abrir o shell', async () => {
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: false } })
    expect(
      panel.get('[data-testid="terminal-open"]').attributes('disabled'),
    ).toBeDefined()
    await panel.get('button').trigger('click')
    expect(mock.invoke).not.toHaveBeenCalled()
  })
  it('aguarda renderização antes do próximo pull e encerra a sessão', async () => {
    let renderDone: (() => void) | undefined
    let pulls = 0
    mock.write.mockImplementation((_bytes, done) => {
      renderDone = done
    })
    mock.invoke.mockImplementation(async (command, args) => {
      if (command === 'terminal_open')
        return { id: terminalId, rows: 24, columns: 80 }
      if (command === 'terminal_output') {
        pulls++
        if (pulls === 1) {
          args.onEvent.onmessage({
            id: terminalId,
            sequence: 0,
            event: { type: 'data', data: [65] },
          })
          return true
        }
        return new Promise(() => {})
      }
    })
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: true } })
    await panel.get('[data-testid="terminal-open"]').trigger('click')
    await flushPromises()
    expect(pulls).toBe(1)
    expect(mock.write).toHaveBeenCalledWith(
      new Uint8Array([65]),
      expect.any(Function),
    )
    renderDone?.()
    await flushPromises()
    expect(pulls).toBe(2)
    mock.input?.('é\r')
    await flushPromises()
    expect(mock.invoke).toHaveBeenCalledWith('terminal_input', {
      workspaceId,
      terminalId,
      bytes: Array.from(new TextEncoder().encode('é\r')),
    })
    // The tab's × calls the exposed close; the panel no longer has its own button.
    await closeSession()
    await flushPromises()
    expect(mock.invoke).toHaveBeenCalledWith('terminal_close', {
      workspaceId,
      terminalId,
    })
    expect(mock.dispose).toHaveBeenCalled()
  })
  it('descarta o fluxo ao revogar confiança e mostra erro de abertura', async () => {
    mock.invoke.mockRejectedValue({
      code: 'UNTRUSTED',
      message: 'Confiança revogada.',
      retryable: false,
    })
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: true } })
    await panel.get('button').trigger('click')
    await flushPromises()
    expect(panel.text()).toContain('Confiança revogada.')
    await panel.setProps({ trusted: false })
    expect(panel.get('button').attributes('disabled')).toBeDefined()
  })
  it('bloqueia reabertura até o encerramento anterior terminar', async () => {
    let finishClose: (() => void) | undefined
    mock.invoke.mockImplementation(async (command) => {
      if (command === 'terminal_open')
        return { id: terminalId, rows: 24, columns: 80 }
      if (command === 'terminal_output') return new Promise(() => {})
      if (command === 'terminal_close')
        return new Promise<void>((resolve) => {
          finishClose = resolve
        })
    })
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: true } })
    await panel.get('[data-testid="terminal-open"]').trigger('click')
    await flushPromises()
    void closeSession()
    await flushPromises()
    expect(
      panel.get('[data-testid="terminal-open"]').attributes('disabled'),
    ).toBeDefined()
    finishClose?.()
    await flushPromises()
    expect(
      panel.get('[data-testid="terminal-open"]').attributes('disabled'),
    ).toBeUndefined()
  })
  it('preserva saída ao recolher, ajusta o PTY ao reexibir e foca sem reiniciar', async () => {
    let resize: (() => void) | undefined
    let width = 0
    let observerHost: HTMLElement | undefined
    vi.stubGlobal(
      'ResizeObserver',
      class {
        constructor(callback: () => void) {
          resize = callback
        }
        observe(host: HTMLElement) {
          observerHost = host
          Object.defineProperty(host, 'clientWidth', { get: () => width })
          Object.defineProperty(host, 'clientHeight', { get: () => 220 })
        }
        disconnect() {}
      },
    )
    mock.invoke.mockImplementation(async (command) => {
      if (command === 'terminal_open')
        return { id: terminalId, rows: 20, columns: 65 }
      if (command === 'terminal_output') return new Promise(() => {})
    })
    const session = mount(TerminalPanel, {
      props: { workspaceId, trusted: true, visible: true },
    })
    panel = session
    await session.get('[data-testid="terminal-open"]').trigger('click')
    await flushPromises()
    await session.setProps({ visible: false })
    width = 600
    resize?.()
    expect(mock.fit).not.toHaveBeenCalled()
    expect(mock.dispose).not.toHaveBeenCalled()

    await session.setProps({ visible: true })
    await flushPromises()
    expect(mock.fit).toHaveBeenCalledOnce()
    expect(mock.invoke).toHaveBeenCalledWith('terminal_resize', {
      workspaceId,
      terminalId,
      rows: 24,
      columns: 80,
    })
    session.vm.focus()
    expect(mock.focus).toHaveBeenCalledTimes(2)
    expect(observerHost).toBe(
      session.get('[data-testid="terminal-host"]').element,
    )
    expect(
      mock.invoke.mock.calls.filter(([command]) => command === 'terminal_open'),
    ).toHaveLength(1)

    await session.setProps({ trusted: false })
    await flushPromises()
    expect(mock.invoke).toHaveBeenCalledWith('terminal_close', {
      workspaceId,
      terminalId,
    })
    expect(mock.dispose).toHaveBeenCalledOnce()
  })
})

describe('shell da conta e metadados (D2)', () => {
  it('só confirma a alternativa em ação separada sem enviar executável ou argumentos', async () => {
    mock.invoke
      .mockRejectedValueOnce({
        code: 'TOOL_MISSING',
        message: 'Shell da conta indisponível.',
        retryable: true,
      })
      .mockImplementation(async (command) => {
        if (command === 'terminal_open')
          return {
            id: terminalId,
            rows: 24,
            columns: 80,
            shell: { name: 'sh', origin: 'fallback' },
            folder: 'projeto',
          }
        if (command === 'terminal_output') return new Promise(() => {})
      })
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: true } })
    await panel.get('[data-testid="terminal-open"]').trigger('click')
    await flushPromises()
    expect(mock.invoke).toHaveBeenCalledOnce()
    await panel.get('[data-testid="terminal-fallback"]').trigger('click')
    await flushPromises()
    expect(mock.invoke).toHaveBeenNthCalledWith(2, 'terminal_open', {
      workspaceId,
      rows: 24,
      columns: 80,
      confirmFallback: true,
    })
    expect(panel.text()).toContain('sh')
    expect(panel.text()).toContain('alternativa')
  })

  it('preserva o diretório em falha de observação e descarta quadros após revogação', async () => {
    let send: ((frame: unknown) => void) | undefined
    mock.invoke.mockImplementation(async (command, args) => {
      if (command === 'terminal_open')
        return {
          id: terminalId,
          rows: 24,
          columns: 80,
          shell: { name: 'fish', origin: 'account' },
          folder: 'projeto',
        }
      if (command === 'terminal_output') {
        send = args.onEvent.onmessage
        return true
      }
    })
    panel = mount(TerminalPanel, { props: { workspaceId, trusted: true } })
    await panel.get('[data-testid="terminal-open"]').trigger('click')
    await flushPromises()
    expect(panel.text()).toContain('fish')
    expect(panel.text()).toContain('conta')
    send?.({
      id: terminalId,
      sequence: 0,
      event: { type: 'folder' },
      folder: 'src',
    })
    await flushPromises()
    send?.({
      id: terminalId,
      sequence: 1,
      event: { type: 'folder' },
      folder: null,
    })
    await flushPromises()
    expect(panel.text()).toContain('indisponível')
    await panel.setProps({ trusted: false })
    send?.({
      id: terminalId,
      sequence: 2,
      event: { type: 'folder' },
      folder: 'obsoleto',
    })
    await flushPromises()
    expect(panel.emitted('folder')).toEqual([['projeto'], ['src']])
  })
})
