import { enableAutoUnmount, flushPromises, mount } from '@vue/test-utils'
import { afterEach, beforeEach, expect, it, test, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import EditorPanel from '../../src/modules/editor/EditorPanel.vue'
import type { FileRevision } from '../../src/shared/contracts/poc'
import type { RecoverySnapshot } from '../../src/shared/contracts/poc'

enableAutoUnmount(afterEach)

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }))
const editorMock = vi.hoisted(() => {
  const state = { value: '', onChange: undefined as (() => void) | undefined }
  const session = {
    getValue: vi.fn(() => state.value),
    setValue: vi.fn((value: string) => {
      state.value = value
      state.onChange?.()
    }),
    setReadOnly: vi.fn(),
    setDiffEnabled: vi.fn(),
    markSaved: vi.fn(),
    focus: vi.fn(),
    revealLine: vi.fn(),
    onChange: vi.fn((handler: () => void) => {
      state.onChange = handler
      return { dispose: vi.fn() }
    }),
    dispose: vi.fn(),
  }
  return {
    state,
    session,
    createEditorSession: vi.fn((_host: unknown, options: { text: string }) => {
      state.value = options.text
      return session
    }),
  }
})
vi.mock('../../src/modules/editor/monaco', () => ({
  createEditorSession: editorMock.createEditorSession,
}))

const watchMock = vi.hoisted(() => ({
  changed: undefined as (() => void) | undefined,
  close: vi.fn(),
}))
vi.mock('../../src/modules/search/watch', () => ({
  watchFile: vi.fn((_workspace, _path, changed: () => void) => {
    watchMock.changed = changed
    return watchMock.close
  }),
}))

const invokeMock = vi.mocked(invoke)
const revision: FileRevision = {
  path: 'src/hello.php',
  digest: 'a'.repeat(64),
  encoding: 'utf8',
}
const conflictedRecovery: RecoverySnapshot = {
  path: revision.path,
  baseDigest: 'b'.repeat(64),
  textDigest: 'c'.repeat(64),
  encoding: 'utf8',
  eol: 'lf',
  text: 'recovered version\n',
  savedAt: 1,
  conflict: true,
}

beforeEach(() => {
  invokeMock.mockReset()
  editorMock.state.value = ''
  editorMock.state.onChange = undefined
  for (const method of Object.values(editorMock.session)) method.mockClear()
  editorMock.createEditorSession.mockClear()
})

it('mantém Unicode no buffer e permite foco e edição', async () => {
  const editor = mount(EditorPanel, {
    attachTo: document.body,
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: '<?php $greeting = "Olá, 世界 🌍";\n',
      readOnly: false,
    },
  })
  const buffer = editor.get('[data-testid="editor-buffer"]')

  const element = buffer.element as HTMLElement
  element.focus()
  editorMock.session.setValue('<?php $greeting = "Olá, 世界 🌍!";\n')

  expect(document.activeElement).toBe(buffer.element)
  expect(editorMock.session.getValue()).toContain('世界 🌍!')
  expect(editorMock.session.focus).toHaveBeenCalledOnce()
  editor.unmount()
})

it('salva texto com a revisão atual sem descartar o buffer', async () => {
  invokeMock.mockResolvedValueOnce({ ...revision, digest: 'b'.repeat(64) })
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'crLf',
      text: 'linha original\n',
      readOnly: false,
    },
  })
  editorMock.session.setValue('linha editada\n')
  await editor.vm.$nextTick()
  await editor.get('[data-testid="editor-save"]').trigger('click')
  await flushPromises()

  expect(invokeMock).toHaveBeenCalledWith('file_save', {
    workspaceId: '123e4567-e89b-42d3-a456-426614174000',
    revision,
    eol: 'crLf',
    text: 'linha editada\n',
  })
  expect(editorMock.session.getValue()).toBe('linha editada\n')
  expect(editorMock.session.markSaved).toHaveBeenCalledWith('linha editada\n')
})

it('preserva uma edição posterior enquanto um salvamento anterior termina', async () => {
  let resolveSave: ((revision: FileRevision) => void) | undefined
  invokeMock.mockImplementationOnce(
    () =>
      new Promise<FileRevision>((resolve) => {
        resolveSave = resolve
      }),
  )
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: 'base\n',
      readOnly: false,
    },
  })
  editorMock.session.setValue('snapshot salvo\n')
  await editor.vm.$nextTick()
  await editor.get('[data-testid="editor-save"]').trigger('click')
  editorMock.session.setValue('edição posterior\n')
  await editor.vm.$nextTick()
  resolveSave?.({ ...revision, digest: 'c'.repeat(64) })
  await flushPromises()

  expect(editorMock.session.getValue()).toBe('edição posterior\n')
  expect(editorMock.session.markSaved).toHaveBeenCalledWith('snapshot salvo\n')
  expect(
    editor.get('[data-testid="editor-save"]').attributes('disabled'),
  ).toBeUndefined()
})

it('mantém o buffer editado quando o backend reporta conflito', async () => {
  invokeMock.mockRejectedValueOnce({
    code: 'CONFLICT',
    message: 'O arquivo foi alterado externamente.',
    retryable: false,
  })
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: 'base\n',
      readOnly: false,
    },
  })
  editorMock.session.setValue('minha edição\n')
  await editor.vm.$nextTick()
  await editor.get('[data-testid="editor-save"]').trigger('click')
  await flushPromises()

  expect(editorMock.session.getValue()).toBe('minha edição\n')
  expect(editor.text()).toContain('O arquivo foi alterado externamente.')
  expect(editor.text()).not.toContain('Arquivo salvo')
})

it('torna somente leitura o buffer sinalizado pelo backend', () => {
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'mixed',
      text: 'linha 1\nlinha 2\n',
      readOnly: true,
    },
  })

  expect(editorMock.createEditorSession).toHaveBeenCalledWith(
    expect.any(HTMLElement),
    expect.objectContaining({ readOnly: true, path: revision.path }),
  )
  expect(editor.find('[data-testid="editor-save"]').exists()).toBe(false)
})

it('abre recuperação de outra revisão em somente leitura e bloqueia salvar', async () => {
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: 'versão atual em disco\n',
      readOnly: false,
      recovery: conflictedRecovery,
    },
  })

  await editor.get('[data-testid="recovery-restore"]').trigger('click')

  expect(editorMock.session.getValue()).toBe('recovered version\n')
  expect(editorMock.session.setReadOnly).toHaveBeenLastCalledWith(true)
  expect(
    editor.get('[data-testid="editor-save"]').attributes('disabled'),
  ).toBeDefined()
  expect(editor.text()).toContain('A gravação está bloqueada.')
  editor.unmount()
})

test.todo(
  'clipboard, IME e atalhos nativos são verificados na sessão gráfica T018',
)

it('sinaliza mudança externa e compara com disco sem substituir buffer ou revisão', async () => {
  vi.useFakeTimers()
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: 'base\n',
      readOnly: false,
    },
  })
  try {
    editorMock.session.setValue('minha edição\n')
    invokeMock.mockResolvedValueOnce({
      revision: { ...revision, digest: 'd'.repeat(64) },
      text: 'edição externa\n',
      eol: 'lf',
      readOnly: false,
    })
    watchMock.changed?.()
    await vi.advanceTimersByTimeAsync(150)
    await flushPromises()
    expect(editor.get('[data-testid="external-change"]').text()).toContain(
      'buffer foi preservado',
    )
    expect(editorMock.session.getValue()).toBe('minha edição\n')
    await editor
      .findAll('button')
      .find((button) => button.text() === 'Comparar com disco')!
      .trigger('click')
    expect(editorMock.session.markSaved).toHaveBeenLastCalledWith(
      'edição externa\n',
    )
    expect(editorMock.session.getValue()).toBe('minha edição\n')
    expect(editor.emitted('saved')).toBeUndefined()
  } finally {
    editor.unmount()
    vi.useRealTimers()
  }
})
it('persiste recuperação de um buffer esvaziado pelo usuário', async () => {
  vi.useFakeTimers()
  invokeMock.mockResolvedValue(undefined)
  const editor = mount(EditorPanel, {
    props: {
      workspaceId: '123e4567-e89b-42d3-a456-426614174000',
      revision,
      eol: 'lf',
      text: 'conteúdo anterior\n',
      readOnly: false,
    },
  })
  try {
    editorMock.session.setValue('')
    await editor.vm.$nextTick()
    await vi.advanceTimersByTimeAsync(1000)
    expect(invokeMock).toHaveBeenCalledWith(
      'file_recovery_write',
      expect.objectContaining({ text: '', revision }),
    )
  } finally {
    editor.unmount()
    vi.useRealTimers()
  }
})
