import { beforeEach, expect, it, vi } from 'vitest'
import { invoke } from '@tauri-apps/api/core'
import { resetLanguageSession } from '../../src/modules/language/session'
import {
  requestWithCancellation,
  connectLanguageDocument,
  asLocations,
  toLspPosition,
  toMonacoRange,
} from '../../src/modules/language/lsp'

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  Channel: class {
    onmessage?: (payload: unknown) => void
  },
}))
vi.mock('monaco-editor/editor/editor.api.js', () => ({
  languages: {
    registerCompletionItemProvider: vi.fn(),
    registerDefinitionProvider: vi.fn(),
    registerReferenceProvider: vi.fn(),
  },
  editor: { setModelMarkers: vi.fn() },
  Range: class {
    constructor(
      readonly startLineNumber: number,
      readonly startColumn: number,
      readonly endLineNumber: number,
      readonly endColumn: number,
    ) {}
  },
}))

const invokeMock = vi.mocked(invoke)

it('converte uma lista mista de Location e LocationLink', () => {
  const range = {
    start: { line: 1, character: 0 },
    end: { line: 1, character: 3 },
  }
  expect(
    asLocations([
      { uri: 'arp://one/a.php', range },
      { targetUri: 'arp://one/b.php', targetRange: range },
    ]),
  ).toEqual([
    { uri: 'arp://one/a.php', range },
    { uri: 'arp://one/b.php', range },
  ])
})

beforeEach(() => {
  invokeMock.mockReset()
  vi.stubGlobal('crypto', { randomUUID: () => 'language-request-test-id' })
})

it('encaminha diagnósticos apenas à sessão atual e descarta callbacks após reset', async () => {
  invokeMock.mockResolvedValue(undefined)
  const model = {
    uri: { toString: () => 'arp://workspace-a/src/demo.php' },
    getVersionId: () => 1,
    getValue: () => '<?php',
  } as never
  const onDiagnostics = vi.fn()
  const connection = await connectLanguageDocument({
    workspaceId: 'workspace-a',
    model,
    onDiagnostics,
  })
  const start = invokeMock.mock.calls.find(
    ([command]) => command === 'language_start',
  )
  const channel = (
    start?.[1] as { onNotification: { onmessage: (value: unknown) => void } }
  ).onNotification
  const payload = {
    workspaceId: 'workspace-a',
    method: 'textDocument/publishDiagnostics',
    params: {
      uri: 'arp://workspace-a/src/demo.php',
      version: 1,
      diagnostics: [],
    },
  }
  channel.onmessage({ ...payload, workspaceId: 'workspace-b' })
  expect(onDiagnostics).not.toHaveBeenCalled()
  channel.onmessage(payload)
  expect(onDiagnostics).toHaveBeenCalledTimes(1)
  resetLanguageSession('workspace-a')
  channel.onmessage(payload)
  expect(onDiagnostics).toHaveBeenCalledTimes(1)
  await connection.close()
})

it('converte posições Monaco 1-based em posições LSP UTF-16 0-based', () => {
  expect(toLspPosition({ lineNumber: 3, column: 5 } as never)).toEqual({
    line: 2,
    character: 4,
  })
  expect(
    toMonacoRange({
      start: { line: 0, character: 4 },
      end: { line: 0, character: 9 },
    }),
  ).toMatchObject({
    startLineNumber: 1,
    startColumn: 5,
    endLineNumber: 1,
    endColumn: 10,
  })
})

it('propaga cancelamento ao serviço e descarta a resposta tardia', async () => {
  let cancel: (() => void) | undefined
  const token = {
    isCancellationRequested: false,
    onCancellationRequested: (handler: () => void) => {
      cancel = handler
      return { dispose: vi.fn() }
    },
  } as never
  invokeMock.mockImplementation((command) => {
    if (command === 'language_cancel') return Promise.resolve(undefined)
    return new Promise(() => undefined)
  })

  const request = requestWithCancellation(
    'workspace-id',
    'textDocument/completion',
    { textDocument: { uri: 'arp://workspace-id/src/Example.php' } },
    token,
  )
  cancel?.()

  expect(await request).toBeTypeOf('symbol')
  expect(invokeMock).toHaveBeenCalledWith('language_request', {
    workspaceId: 'workspace-id',
    requestId: 'language-request-test-id',
    method: 'textDocument/completion',
    params: { textDocument: { uri: 'arp://workspace-id/src/Example.php' } },
  })
  expect(invokeMock).toHaveBeenCalledWith('language_cancel', {
    workspaceId: 'workspace-id',
    requestId: 'language-request-test-id',
  })
  vi.unstubAllGlobals()
})

it('isola diagnósticos por documento e não recicla uma versão ao reabrir a mesma URI', async () => {
  invokeMock.mockResolvedValue(undefined)
  const workspaceId = 'workspace-diagnostics'
  let version = 1
  const makeModel = (path: string) =>
    ({
      uri: { toString: () => `arp://${workspaceId}/${path}` },
      getVersionId: () => version,
      getValue: () => '<?php',
      isDisposed: () => false,
    }) as never
  const first = vi.fn()
  const second = vi.fn()
  const reopened = vi.fn()
  const a = await connectLanguageDocument({
    workspaceId,
    model: makeModel('a.php'),
    onDiagnostics: first,
  })
  const b = await connectLanguageDocument({
    workspaceId,
    model: makeModel('b.php'),
    onDiagnostics: second,
  })
  const [{ 1: args }] = invokeMock.mock.calls.filter(
    ([name]) => name === 'language_start',
  )
  const channel = (
    args as { onNotification: { onmessage: (value: unknown) => void } }
  ).onNotification
  const send = (path: string, wireVersion?: number) =>
    channel.onmessage({
      workspaceId,
      method: 'textDocument/publishDiagnostics',
      params: {
        uri: `arp://${workspaceId}/${path}`,
        version: wireVersion,
        diagnostics: [],
      },
    })
  send('a.php', 1)
  send('b.php', 1)
  expect(first).toHaveBeenCalledOnce()
  expect(second).not.toHaveBeenCalled()
  version++
  send('a.php', 1)
  send('a.php')
  expect(first).toHaveBeenCalledOnce()
  await a.close()
  version = 1
  const again = await connectLanguageDocument({
    workspaceId,
    model: makeModel('a.php'),
    onDiagnostics: reopened,
  })
  send('a.php', 1)
  expect(reopened).not.toHaveBeenCalled()
  send('a.php', 3)
  send('b.php', 2)
  expect(reopened).toHaveBeenCalledOnce()
  expect(second).toHaveBeenCalledOnce()
  await Promise.all([again.close(), b.close()])
  resetLanguageSession(workspaceId)
})
