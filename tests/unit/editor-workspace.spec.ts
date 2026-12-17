import { flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import EditorWorkspace from '../../src/modules/editor/EditorWorkspace.vue'
import { editor, Range } from 'monaco-editor/editor/editor.api.js'
import { resetLanguageSession } from '../../src/modules/language/session'
import { documents } from '../../src/modules/editor/documents'

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(), Channel: class {} }))
vi.mock('../../src/modules/search/stream', () => ({
  consumeSearch: (_workspace: string, _id: string, signal: AbortSignal) =>
    new Promise((resolve) => signal.addEventListener('abort', resolve)),
  closeSearch: vi.fn(),
  searchMessage: String,
}))
vi.mock('../../src/modules/editor/workers', () => ({
  configureMonacoWorkers: vi.fn(),
}))
const surface = vi.hoisted(() => ({
  onDidChangeCursorPosition: vi.fn(),
  focus: vi.fn(),
  setPosition: vi.fn(),
  getPosition: () => ({ lineNumber: 2, column: 1 }),
  revealPositionInCenter: vi.fn(),
  saveViewState: vi.fn(() => ({
    scrollTop: 83,
    cursorState: [{ position: { lineNumber: 2, column: 1 } }],
  })),
  restoreViewState: vi.fn(),
  dispose: vi.fn(),
  updateOptions: vi.fn(),
}))
vi.mock('monaco-editor/editor/editor.api.js', async (importOriginal) => {
  const original =
    await importOriginal<typeof import('monaco-editor/editor/editor.api.js')>()
  return { ...original, editor: { ...original.editor, create: () => surface } }
})

const workspace = {
  id: 'demo',
  label: 'demo',
  trust: 'untrusted',
  analysis: {
    state: 'defined',
    target: { phpTarget: '7.4', laravelMajor: null },
    source: 'manual',
    generation: 0,
  },
} as const
const target = (path: string) => ({
  workspaceId: 'demo',
  origin: 'manual' as const,
  path,
})
const file = (path: string) => ({
  revision: { path, digest: 'a'.repeat(64), encoding: 'utf8Bom' },
  text: '<?php\n' + path,
  eol: 'crLf',
  readOnly: false,
})
const call = vi.mocked(invoke)
beforeEach(() => {
  vi.stubGlobal('matchMedia', () => ({
    matches: false,
    addEventListener: vi.fn(),
    removeEventListener: vi.fn(),
  }))
  call.mockReset().mockImplementation(async (command, args) => {
    if (command === 'file_read') return file((args as { path: string }).path)
    if (command === 'search_watch') return 'watch'
    if (command === 'file_save') return (args as { revision: unknown }).revision
  })
})
afterEach(() => {
  vi.unstubAllGlobals()
  resetLanguageSession('demo')
  vi.useRealTimers()
})

it('mantém modelo, desfazer, vista e proteção de A após salvar B', async () => {
  const view = mount(EditorWorkspace, {
    props: { workspace, suspended: false },
  })
  try {
    await view.vm.open(target('a.txt'))
    const [a] = editor.getModels()
    a.pushEditOperations(
      [],
      [{ range: new Range(1, 1, 1, 1), text: 'Olá' }],
      () => null,
    )
    a.pushStackElement()
    await view.vm.open({
      ...target('b.txt'),
      line: 2,
      column: 2,
      origin: 'search',
    })
    expect(surface.setPosition).toHaveBeenCalledWith(
      expect.objectContaining({ lineNumber: 2, column: 2 }),
    )
    const b = editor.getModels().find((model) => model !== a)!
    b.setValue('alteração B')
    await view.vm.saveActive()
    expect(call).toHaveBeenCalledWith('file_save', {
      workspaceId: 'demo',
      revision: file('b.txt').revision,
      eol: 'crLf',
      text: 'alteração B',
    })
    expect(view.emitted('dirtyChanged')).toEqual([[true]])
    await view.vm.open(target('a.txt'))
    expect(surface.restoreViewState).toHaveBeenCalledWith(
      expect.objectContaining({ scrollTop: 83 }),
    )
    expect(view.vm.getPosition('b.txt')).toEqual({ line: 2, column: 1 })
    expect(editor.getModels()).toHaveLength(2)
    expect(a.getValue()).toContain('Olá')
    await view.get('[aria-label="Fechar a.txt"]').trigger('click')
    await flushPromises()
    expect(view.text()).toContain('Salvar e fechar')
    expect(call).toHaveBeenCalledWith('search_watch', {
      workspaceId: 'demo',
      paths: ['a.txt', 'b.txt'],
    })
    await a.undo()
    expect(a.getValue()).toBe(file('a.txt').text)
    expect(view.emitted('dirtyChanged')).toEqual([[true], [false]])
  } finally {
    view.unmount()
  }
  expect(editor.getModels()).toHaveLength(0)
})

it('lembra a posição de uma aba limpa só no editor de origem e permite esquecer', async () => {
  const view = mount(EditorWorkspace, {
    props: { workspace, suspended: false },
  })
  const other = mount(EditorWorkspace, {
    props: { workspace: { ...workspace, id: 'other' }, suspended: false },
  })
  try {
    await view.vm.open(target('a.txt'))
    await view.vm.open(target('b.txt'))
    await view.get('[aria-label="Fechar a.txt"]').trigger('click')
    expect(view.vm.recent).toEqual([
      { path: 'b.txt' },
      { path: 'a.txt', line: 2, column: 1 },
    ])
    expect(other.vm.recent).toEqual([])
    view.vm.clearRecent()
    expect(view.vm.recent).toEqual([])
    expect(view.get('[aria-current="page"]').text()).toBe('b.txt')
  } finally {
    view.unmount()
    other.unmount()
  }
})

it('retoma primeiro a aba ativa e só lê as outras ao selecioná-las', async () => {
  const view = mount(EditorWorkspace, {
    props: { workspace, suspended: false },
  })
  try {
    await view.vm.restoreTabs({
      version: 1,
      active: 'b.php',
      dimensions: { project: 260, bottom: 200, right: 260 },
      tabs: [
        { path: 'a.php', line: 2, column: 3 },
        { path: 'b.php', line: 2, column: 2 },
        { path: 'c.php', line: 1, column: 1 },
      ],
    })
    const reads = () => call.mock.calls.filter(([name]) => name === 'file_read')
    expect(reads()).toHaveLength(1)
    expect(view.get('[aria-current="page"]').text()).toBe('b.php')
    expect(view.vm.getPosition('a.php')).toEqual({ line: 2, column: 3 })
    await view.get('[aria-label="Fechar c.php"]').trigger('click')
    expect(reads()).toHaveLength(1)
    await view.get('[aria-label="a.php"]').trigger('click')
    await flushPromises()
    expect(reads()).toHaveLength(2)
    expect(surface.setPosition).toHaveBeenLastCalledWith(
      expect.objectContaining({ lineNumber: 2, column: 3 }),
    )
  } finally {
    view.unmount()
  }
})

it('agrupa aberturas e recusa caminhos relativos inválidos', async () => {
  const warn = vi.fn()
  const store = documents('demo', warn)
  const first = store.read('a')
  expect(store.read('a')).toBe(first)
  expect(store.read('../fora')).toBeUndefined()
  expect(warn).toHaveBeenCalledOnce()
  await first
  expect(store.tabs.size).toBe(1)
  expect(
    call.mock.calls.filter(([command]) => command === 'file_read'),
  ).toHaveLength(1)
})

it('uma leitura atrasada não rouba o foco e o workspace errado não é lido', async () => {
  let resolve!: (value: unknown) => void
  call.mockImplementationOnce(
    () =>
      new Promise((done) => {
        resolve = done
      }),
  )
  const view = mount(EditorWorkspace, {
    props: { workspace, suspended: false },
  })
  try {
    const delayed = view.vm.open(target('a.txt'))
    await flushPromises()
    await view.vm.open(target('b.txt'))
    resolve(file('a.txt'))
    await delayed
    await view.vm.open({ ...target('outside.txt'), workspaceId: 'outro' })
    expect(view.get('[aria-current="page"]').text()).toBe('b.txt')
    expect(call).not.toHaveBeenCalledWith(
      'file_read',
      expect.objectContaining({ path: 'outside.txt' }),
    )
  } finally {
    view.unmount()
  }
})

it('navega pela definição, lista referências e restaura o ponto de partida em uma sessão PHP', async () => {
  const view = mount(EditorWorkspace, {
    props: { workspace: { ...workspace, trust: 'trusted' }, suspended: false },
  })
  const range = {
    start: { line: 1, character: 1 },
    end: { line: 1, character: 2 },
  }
  let uri = 'arp://demo/b.php'
  call.mockImplementation(async (command, args) => {
    if (command === 'file_read') return file((args as { path: string }).path)
    if (command === 'search_watch') return 'watch'
    if (command === 'language_request') return [{ uri, range }]
  })
  try {
    await view.vm.open(target('a.php'))
    await flushPromises()
    const [a] = editor.getModels()
    a.setValue('<?php\neditado')
    await view.vm.definition()
    await flushPromises()
    expect(view.get('[aria-current="page"]').text()).toBe('b.php')
    expect(
      call.mock.calls.filter(([name]) => name === 'language_start'),
    ).toHaveLength(1)
    expect(call).toHaveBeenCalledWith(
      'language_change',
      expect.objectContaining({ method: 'textDocument/didChange' }),
    )
    expect(surface.setPosition).toHaveBeenCalledWith(
      expect.objectContaining({ lineNumber: 2, column: 2 }),
    )
    uri = 'arp://demo/a.php'
    await view.vm.references()
    expect(call).toHaveBeenCalledWith(
      'language_request',
      expect.objectContaining({
        method: 'textDocument/references',
        params: expect.objectContaining({
          context: { includeDeclaration: false },
        }),
      }),
    )
    await view.get('.results button:nth-child(2)').trigger('click')
    await flushPromises()
    expect(view.get('[aria-current="page"]').text()).toBe('a.php')
    await view.vm.back()
    expect(view.get('[aria-current="page"]').text()).toBe('b.php')
    await view.vm.back()
    expect(view.get('[aria-current="page"]').text()).toBe('a.php')
    expect(a.getValue()).toContain('editado')
    expect(view.emitted('dirtyChanged')).toEqual([[true]])
    uri = 'arp://outro/fora.php'
    await view.vm.definition()
    expect(call).not.toHaveBeenCalledWith(
      'file_read',
      expect.objectContaining({ path: 'fora.php' }),
    )
    expect(view.text()).toContain('Análise PHP indisponível')
  } finally {
    view.unmount()
  }
})

it('inicia análise só após escolha e reanexa o texto editado na nova geração', async () => {
  const ws = { ...workspace, trust: 'trusted' as const }
  const view = mount(EditorWorkspace, {
    props: {
      workspace: {
        ...ws,
        analysis: { state: 'pending', reason: 'missing', generation: 0 },
      },
      suspended: false,
    },
  })
  try {
    await view.vm.open(target('a.php'))
    await flushPromises()
    expect(call.mock.calls.map(([name]) => name)).not.toContain(
      'language_start',
    )
    const model = editor.getModels()[0]
    model.setValue('<?php // buffer em memória')
    for (const generation of [1, 2]) {
      resetLanguageSession(ws.id)
      await view.setProps({
        workspace: { ...ws, analysis: { ...ws.analysis, generation } },
      })
      await flushPromises()
      expect(
        call.mock.calls.filter(([name]) => name === 'language_start'),
      ).toHaveLength(generation)
      expect(call).toHaveBeenLastCalledWith(
        'language_change',
        expect.objectContaining({
          method: 'textDocument/didOpen',
          params: expect.objectContaining({
            textDocument: expect.objectContaining({ text: model.getValue() }),
          }),
        }),
      )
      expect(editor.getModels()[0]).toBe(model)
    }
    expect(view.emitted('dirtyChanged')).toEqual([[true]])
  } finally {
    view.unmount()
  }
})
