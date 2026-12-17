import * as monaco from 'monaco-editor/editor/editor.api.js'
import { Channel, invoke } from '@tauri-apps/api/core'
import { isAppError, type WorkspaceId } from '../../shared/contracts/poc'
import {
  languageSessions,
  resetLanguageSession,
  type LanguageSession,
} from './session'

interface LspPosition {
  readonly line: number
  readonly character: number
}

interface LspRange {
  readonly start: LspPosition
  readonly end: LspPosition
}

interface LspLocation {
  readonly uri: string
  readonly range: LspRange
}

interface LspCompletionItem {
  readonly label: string
  readonly kind?: number
  readonly detail?: string
  readonly documentation?:
    string | { readonly kind: 'markdown' | 'plaintext'; readonly value: string }
  readonly insertText?: string
  readonly insertTextFormat?: number
  readonly sortText?: string
  readonly filterText?: string
  readonly textEdit?: {
    readonly range: LspRange
    readonly newText: string
  }
}

interface LspDiagnostic {
  readonly range: LspRange
  readonly message: string
  readonly severity?: number
  readonly source?: string
  readonly code?: string | number
}

interface LanguageNotification {
  readonly workspaceId: WorkspaceId
  readonly method: string
  readonly params: {
    readonly uri: string
    readonly version?: number | null
    readonly diagnostics?: readonly LspDiagnostic[]
  }
}

export interface LanguageDocument {
  readonly workspaceId: WorkspaceId
  readonly model: monaco.editor.ITextModel
  readonly onDiagnostics?: (count: number) => void
  readonly onError?: (message: string) => void
}

export interface LanguageConnection {
  change(): Promise<void>
  save(text?: string): Promise<void>
  close(): Promise<void>
}

let providersRegistered = false
const cancelled = Symbol('language-request-cancelled')
const connections = new WeakMap<
  monaco.editor.ITextModel,
  {
    current: () => boolean
    sync: () => Promise<void>
    error?: (message: string) => void
  }
>()
export { resetLanguageSession }

export function toLspPosition(position: monaco.Position): LspPosition {
  return { line: position.lineNumber - 1, character: position.column - 1 }
}

export function toMonacoRange(range: LspRange): monaco.Range {
  return new monaco.Range(
    range.start.line + 1,
    range.start.character + 1,
    range.end.line + 1,
    range.end.character + 1,
  )
}

function languageWorkspace(uri: monaco.Uri): WorkspaceId | undefined {
  return uri.scheme === 'arp' && uri.authority ? uri.authority : undefined
}

function completionItems(value: unknown): readonly LspCompletionItem[] {
  if (Array.isArray(value)) return value as LspCompletionItem[]
  if (
    value &&
    typeof value === 'object' &&
    Array.isArray((value as { items?: unknown }).items)
  ) {
    return (value as { items: LspCompletionItem[] }).items
  }
  return []
}

function completionKind(
  kind: number | undefined,
): monaco.languages.CompletionItemKind {
  const kinds: Record<number, monaco.languages.CompletionItemKind> = {
    1: monaco.languages.CompletionItemKind.Text,
    2: monaco.languages.CompletionItemKind.Method,
    3: monaco.languages.CompletionItemKind.Function,
    4: monaco.languages.CompletionItemKind.Constructor,
    5: monaco.languages.CompletionItemKind.Field,
    6: monaco.languages.CompletionItemKind.Variable,
    7: monaco.languages.CompletionItemKind.Class,
    8: monaco.languages.CompletionItemKind.Interface,
    9: monaco.languages.CompletionItemKind.Module,
    10: monaco.languages.CompletionItemKind.Property,
    13: monaco.languages.CompletionItemKind.Enum,
    14: monaco.languages.CompletionItemKind.Keyword,
    15: monaco.languages.CompletionItemKind.Snippet,
    17: monaco.languages.CompletionItemKind.Reference,
    21: monaco.languages.CompletionItemKind.Constant,
    22: monaco.languages.CompletionItemKind.Struct,
    25: monaco.languages.CompletionItemKind.Operator,
    26: monaco.languages.CompletionItemKind.TypeParameter,
  }
  return kinds[kind ?? 1] ?? monaco.languages.CompletionItemKind.Text
}

export function asLocations(value: unknown): readonly LspLocation[] {
  if (!value) return []
  if (Array.isArray(value)) return value.flatMap(asLocations)
  if (typeof value === 'object' && 'uri' in value) return [value as LspLocation]
  if (typeof value === 'object' && 'targetUri' in value) {
    const link = value as {
      targetUri: string
      targetSelectionRange?: LspRange
      targetRange: LspRange
    }
    return [
      {
        uri: link.targetUri,
        range: link.targetSelectionRange ?? link.targetRange,
      },
    ]
  }
  return []
}

function registerProviders(): void {
  if (providersRegistered) return
  providersRegistered = true

  monaco.languages.registerCompletionItemProvider('php', {
    triggerCharacters: ['$', '>', '\\', ':'],
    provideCompletionItems: async (model, position, context, token) => {
      const workspaceId = languageWorkspace(model.uri)
      const connection = connections.get(model)
      if (
        !workspaceId ||
        !connection?.current() ||
        token.isCancellationRequested
      )
        return { suggestions: [] }
      const documentVersion = model.getVersionId()
      const word = model.getWordUntilPosition(position)
      const replaceRange = new monaco.Range(
        position.lineNumber,
        word.startColumn,
        position.lineNumber,
        word.endColumn,
      )
      try {
        await connection.sync()
        if (
          !connection.current() ||
          token.isCancellationRequested ||
          model.getVersionId() !== documentVersion
        )
          return { suggestions: [] }
        const result = await requestWithCancellation(
          workspaceId,
          'textDocument/completion',
          {
            textDocument: { uri: model.uri.toString() },
            position: toLspPosition(position),
            context: {
              triggerKind:
                context.triggerKind ===
                monaco.languages.CompletionTriggerKind.TriggerCharacter
                  ? 2
                  : context.triggerKind ===
                      monaco.languages.CompletionTriggerKind
                        .TriggerForIncompleteCompletions
                    ? 3
                    : 1,
              ...(context.triggerCharacter
                ? { triggerCharacter: context.triggerCharacter }
                : {}),
            },
          },
          token,
        )
        if (result === cancelled) return { suggestions: [] }
        if (
          !connection.current() ||
          token.isCancellationRequested ||
          model.getVersionId() !== documentVersion
        ) {
          return { suggestions: [] }
        }
        return {
          suggestions: completionItems(result).map((item) => ({
            label: item.label,
            kind: completionKind(item.kind),
            detail: item.detail,
            documentation: item.documentation,
            insertText: item.textEdit?.newText ?? item.insertText ?? item.label,
            sortText: item.sortText,
            filterText: item.filterText,
            range: item.textEdit
              ? toMonacoRange(item.textEdit.range)
              : replaceRange,
            insertTextRules:
              item.insertTextFormat === 2
                ? monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet
                : undefined,
          })),
        }
      } catch (error) {
        if (connection.current()) reportLanguageError(model, error)
        return { suggestions: [] }
      }
    },
  })

  monaco.languages.registerDefinitionProvider('php', {
    provideDefinition: (model, position, token) =>
      locationsRequest(model, position, token, 'textDocument/definition'),
  })
  monaco.languages.registerReferenceProvider('php', {
    provideReferences: (model, position, context, token) =>
      locationsRequest(
        model,
        position,
        token,
        'textDocument/references',
        context.includeDeclaration,
      ),
  })
}

export function locationTarget(
  workspaceId: string,
  uri: monaco.Uri,
  position?: monaco.IRange | monaco.IPosition,
) {
  if (
    languageWorkspace(uri) !== workspaceId ||
    !uri.path.startsWith('/') ||
    uri.query ||
    uri.fragment
  )
    throw new Error('Destino PHP inválido.')
  const path = uri.path.slice(1)
  if (
    path.includes('\0') ||
    path.split('/').some((part) => !part || part === '.' || part === '..')
  )
    throw new Error('Caminho PHP inválido.')
  const line =
    position &&
    ('startLineNumber' in position
      ? position.startLineNumber
      : position.lineNumber)
  const column =
    position &&
    ('startColumn' in position ? position.startColumn : position.column)
  if (
    [line, column].some(
      (x) => x !== undefined && (!Number.isSafeInteger(x) || x < 1),
    )
  )
    throw new Error('Posição PHP inválida.')
  return { workspaceId, path, origin: 'php' as const, line, column }
}

export async function locationsRequest(
  model: monaco.editor.ITextModel,
  position: monaco.Position,
  token: monaco.CancellationToken,
  method: 'textDocument/definition' | 'textDocument/references',
  includeDeclaration = false,
): Promise<monaco.languages.Location[] | null> {
  const workspaceId = languageWorkspace(model.uri)
  const connection = connections.get(model)
  if (!workspaceId || !connection?.current() || token.isCancellationRequested)
    return null
  const documentVersion = model.getVersionId()
  try {
    await connection.sync()
    if (
      !connection.current() ||
      token.isCancellationRequested ||
      model.getVersionId() !== documentVersion
    )
      return null
    const result = await requestWithCancellation(
      workspaceId,
      method,
      {
        textDocument: { uri: model.uri.toString() },
        position: toLspPosition(position),
        ...(method === 'textDocument/references'
          ? { context: { includeDeclaration } }
          : {}),
      },
      token,
    )
    if (result === cancelled || !connection.current()) return null
    if (
      token.isCancellationRequested ||
      model.getVersionId() !== documentVersion
    )
      return null
    return asLocations(result).map((location) => {
      const uri = monaco.Uri.parse(location.uri)
      const range = toMonacoRange(location.range)
      locationTarget(workspaceId, uri, range)
      return { uri, range }
    })
  } catch (error) {
    if (connection.current()) reportLanguageError(model, error)
    return null
  }
}

export function requestWithCancellation(
  workspaceId: WorkspaceId,
  method: string,
  params: Record<string, unknown>,
  token: monaco.CancellationToken,
): Promise<unknown | typeof cancelled> {
  const requestId = crypto.randomUUID()
  const pending = invoke<unknown>('language_request', {
    workspaceId,
    requestId,
    method,
    params,
  })
  let cancellation: monaco.IDisposable | undefined
  const cancelledResult = new Promise<typeof cancelled>((resolve) => {
    cancellation = token.onCancellationRequested(() => {
      void invoke<void>('language_cancel', { workspaceId, requestId }).catch(
        () => undefined,
      )
      resolve(cancelled)
    })
  })
  return Promise.race([pending, cancelledResult]).finally(() =>
    cancellation?.dispose(),
  )
}

function ensureStarted(workspaceId: WorkspaceId): LanguageSession {
  const existing = languageSessions.get(workspaceId)
  if (existing) return existing
  const channel = new Channel<LanguageNotification>()
  const session: LanguageSession = {
    subscribers: new Map(),
    version: 0,
    startup: invoke<void>('language_start', {
      workspaceId,
      onNotification: channel,
    }),
  }
  languageSessions.set(workspaceId, session)
  channel.onmessage = (payload) => {
    if (
      languageSessions.get(workspaceId) !== session ||
      payload.workspaceId !== workspaceId ||
      payload.method !== 'textDocument/publishDiagnostics'
    )
      return
    session.subscribers.get(payload.params.uri)?.(payload)
  }
  session.startup.catch(() => {
    if (languageSessions.get(workspaceId) === session)
      resetLanguageSession(workspaceId)
  })
  return session
}

export async function connectLanguageDocument(
  document: LanguageDocument,
): Promise<LanguageConnection> {
  registerProviders()
  const { workspaceId, model, onDiagnostics, onError } = document
  const uri = model.uri.toString()
  if (!uri.startsWith(`arp://${workspaceId}/`))
    throw new Error('Documento de outro projeto.')
  const session = ensureStarted(workspaceId)
  let modelVersion = -1
  let publishedVersion = -1
  const current = () =>
    languageSessions.get(workspaceId) === session &&
    session.subscribers.get(uri) === receive &&
    !model.isDisposed?.()
  const receive = (value: unknown) => {
    const { params } = value as LanguageNotification
    if (
      !current() ||
      modelVersion !== model.getVersionId() ||
      (typeof params.version === 'number' &&
        params.version !== publishedVersion)
    )
      return
    const diagnostics = params.diagnostics ?? []
    monaco.editor.setModelMarkers(
      model,
      'phpactor',
      diagnostics.map((diagnostic) => ({
        ...toMonacoRange(diagnostic.range),
        message: diagnostic.message,
        severity: diagnosticSeverity(diagnostic.severity),
        source: diagnostic.source,
        code:
          diagnostic.code === undefined ? undefined : String(diagnostic.code),
      })),
    )
    onDiagnostics?.(diagnostics.length)
  }
  const unlisten = () => {
    if (session.subscribers.get(uri) === receive)
      session.subscribers.delete(uri)
    if (connections.get(model)?.current === current) connections.delete(model)
  }
  const notify = (method: string, params: unknown) =>
    invoke<void>('language_change', { workspaceId, method, params })
  async function publish(open: boolean) {
    if (!current() || modelVersion === model.getVersionId()) return
    modelVersion = model.getVersionId()
    // Never reuse a diagnostics version on reopening a URI in the same session.
    publishedVersion = ++session.version
    const textDocument = { uri, version: publishedVersion }
    const text = model.getValue()
    try {
      if (open)
        await notify('textDocument/didOpen', {
          textDocument: { ...textDocument, languageId: 'php', text },
        })
      else
        await notify('textDocument/didChange', {
          textDocument,
          contentChanges: [{ text }],
        })
    } catch (error) {
      modelVersion = -1
      throw error
    }
  }
  session.subscribers.set(uri, receive)
  try {
    await session.startup
    if (!current())
      throw new Error('Documento encerrado durante a inicialização.')
    await publish(true)
  } catch (error) {
    unlisten()
    throw error
  }
  let pending: Promise<void> | undefined
  const change = (): Promise<void> => {
    if (pending) return pending.then(change)
    if (!current() || model.getVersionId() === modelVersion)
      return Promise.resolve()
    pending = publish(false).finally(() => {
      pending = undefined
    })
    return pending
  }
  connections.set(model, { current, sync: change, error: onError })
  return {
    change,
    save: async (text?: string) => {
      await change()
      if (current())
        await notify('textDocument/didSave', {
          textDocument: { uri },
          text: text ?? model.getValue(),
        })
    },
    close: async () => {
      const owner = session.subscribers.get(uri) === receive
      unlisten()
      if (!model.isDisposed?.() && !connections.has(model))
        monaco.editor.setModelMarkers(model, 'phpactor', [])
      if (owner && languageSessions.get(workspaceId) === session)
        await notify('textDocument/didClose', { textDocument: { uri } })
    },
  }
}

function reportLanguageError(
  model: monaco.editor.ITextModel,
  error: unknown,
): void {
  const connection = connections.get(model)
  if (connection?.current())
    connection.error?.(
      isAppError(error)
        ? error.message
        : 'A solicitação de análise PHP falhou.',
    )
}

function diagnosticSeverity(
  severity: number | undefined,
): monaco.MarkerSeverity {
  switch (severity) {
    case 1:
      return monaco.MarkerSeverity.Error
    case 2:
      return monaco.MarkerSeverity.Warning
    case 3:
      return monaco.MarkerSeverity.Info
    case 4:
      return monaco.MarkerSeverity.Hint
    default:
      return monaco.MarkerSeverity.Warning
  }
}
