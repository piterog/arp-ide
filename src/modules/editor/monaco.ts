import * as monaco from 'monaco-editor/editor/editor.api.js'
import 'monaco-editor/editor/contrib/gotoSymbol/browser/goToCommands.js'
import 'monaco-editor/editor/contrib/gotoSymbol/browser/link/goToDefinitionAtPosition.js'
import 'monaco-editor/editor/contrib/hover/browser/hoverContribution.js'
import 'monaco-editor/editor/contrib/suggest/browser/suggestController.js'
import 'monaco-editor/languages/definitions/css/register.js'
import 'monaco-editor/languages/definitions/html/register.js'
import 'monaco-editor/languages/definitions/javascript/register.js'
import 'monaco-editor/languages/definitions/php/register.js'
import 'monaco-editor/languages/definitions/sql/register.js'
import 'monaco-editor/languages/definitions/typescript/register.js'
import 'monaco-editor/languages/features/css/register.js'
import 'monaco-editor/languages/features/html/register.js'
import 'monaco-editor/languages/features/json/register.js'
import { locationTarget, locationsRequest } from '../language/lsp'
import type { OpenTarget } from '../../shared/contracts/workbench'
import { validatedSettings, type EditorSettings } from '../settings/editor'
import { configureMonacoWorkers } from './workers'

export type EditAction = 'copy' | 'cut' | 'paste'

export interface EditorSelection {
  unavailable(action: EditAction): string | undefined
  run(action: EditAction): Promise<string | undefined>
}

export interface EditorSession {
  captureSelection(
    origin: HTMLElement,
    held: () => boolean,
  ): EditorSelection | undefined
  getModel(): monaco.editor.ITextModel
  getVersionId(): number
  cancelNavigation(): void
  locations(
    kind: 'definition' | 'references',
  ): Promise<OpenTarget[] | undefined>
  clearDiagnostics(): void
  getValue(): string
  setValue(value: string): void
  setReadOnly(value: boolean): void
  setDiffEnabled(value: boolean): void
  markSaved(value: string): void
  focus(): void
  revealLine(line: number, column?: number): void
  setActive(active: boolean): void
  updateSettings(settings?: EditorSettings): void
  view(): monaco.editor.ICodeEditorViewState | null
  restore(view: monaco.editor.ICodeEditorViewState): void
  onChange(handler: () => void): monaco.IDisposable
  dispose(): void
}

export function createReadOnlyComparison(
  container: HTMLElement,
  originalText: string,
  modifiedText: string,
): { dispose(): void } {
  configureMonacoWorkers()
  const original = monaco.editor.createModel(originalText, 'plaintext')
  const modified = monaco.editor.createModel(modifiedText, 'plaintext')
  const editor = monaco.editor.createDiffEditor(container, {
    theme: 'vs-dark',
    automaticLayout: true,
    readOnly: true,
    originalEditable: false,
    renderSideBySide: true,
    useInlineViewWhenSpaceIsLimited: false,
    accessibilitySupport: 'on',
    minimap: { enabled: false },
  })
  editor.setModel({ original, modified })
  return {
    dispose() {
      editor.dispose()
      original.dispose()
      modified.dispose()
    },
  }
}

export function createEditorSession(
  container: HTMLElement,
  options: {
    workspaceId: string
    path: string
    text: string
    language: string
    readOnly: boolean
    active?: boolean
    settings?: EditorSettings
    cursorChanged?: () => void
    navigate?: (target: OpenTarget) => void
  },
): EditorSession {
  configureMonacoWorkers()
  const model = monaco.editor.createModel(
    options.text,
    options.language,
    monaco.Uri.from({
      scheme: 'arp',
      authority: options.workspaceId,
      path: '/' + options.path,
    }),
  )
  model.setEOL(monaco.editor.EndOfLineSequence.LF)
  let original: monaco.editor.ITextModel | undefined
  let originalText = options.text
  let view: monaco.editor.ICodeEditorViewState | null = null
  let editor: monaco.editor.IStandaloneCodeEditor | undefined
  let diff: monaco.editor.IStandaloneDiffEditor | undefined
  let diffEnabled = false

  function current() {
    return diff?.getModifiedEditor() ?? editor
  }
  function captureSelection(origin: HTMLElement, held: () => boolean) {
    const target = current()
    const selection = target?.getSelections()
    if (!target || !target.getDomNode()?.contains(origin) || !selection?.length)
      return
    const ranges = selection
    const version = model.getVersionId()
    const changed = 'A seleção mudou. Volte ao editor e tente novamente.'
    const hasText = ranges.some((range) => !range.isEmpty())

    function valid() {
      const currentRanges = target?.getSelections()
      return (
        held() &&
        current() === target &&
        model.getVersionId() === version &&
        currentRanges?.length === ranges.length &&
        ranges.every((range, index) =>
          range.equalsSelection(currentRanges[index]),
        )
      )
    }
    function unavailable(action: EditAction) {
      if (!valid()) return changed
      if (action !== 'copy' && options.readOnly)
        return 'Arquivo somente leitura.'
      if (action !== 'paste' && !hasText) return 'Selecione texto no editor.'
    }
    return {
      unavailable,
      async run(action: EditAction) {
        const reason = unavailable(action)
        if (reason) return reason
        target.focus()
        const clipboard = globalThis.navigator.clipboard
        let lostFocus = false
        const blur = () => {
          lostFocus = true
        }
        const listener = target.onDidBlurEditorText(blur)
        globalThis.window.addEventListener('blur', blur, { once: true })
        let text = ''
        try {
          if (action === 'paste') text = await clipboard.readText()
          else {
            await clipboard.writeText(
              ranges
                .map((range) => model.getValueInRange(range))
                .join(model.getEOL()),
            )
          }
        } catch {
          const key = action === 'copy' ? 'C' : action === 'cut' ? 'X' : 'V'
          return `Área de transferência indisponível. Use Ctrl+${key} no editor.`
        } finally {
          listener.dispose()
          globalThis.window.removeEventListener('blur', blur)
        }
        if (action === 'copy' || (action === 'paste' && !text)) return
        if (lostFocus || !valid() || !target.hasTextFocus() || options.readOnly)
          return changed
        target.pushUndoStop()
        target.executeEdits(
          'arp-menu',
          ranges.map((range) => ({ range, text })),
        )
        target.pushUndoStop()
      },
    }
  }

  let navigation: monaco.CancellationTokenSource | undefined
  let opener: monaco.IDisposable | undefined
  function cancelNavigation() {
    navigation?.dispose(true)
    navigation = undefined
  }
  function detach() {
    cancelNavigation()
    opener?.dispose()
    opener = undefined
    view = current()?.saveViewState() ?? view
    diff?.dispose()
    editor?.dispose()
    original?.dispose()
    diff = undefined
    editor = undefined
    original = undefined
  }
  function updateSettings(settings?: EditorSettings) {
    options.settings = validatedSettings(settings)
    const { tabSize, insertSpaces, fontFamily, fontSize } = options.settings
    model.updateOptions({ tabSize, insertSpaces })
    ;(diff ?? editor)?.updateOptions({ fontFamily, fontSize })
  }
  function attach() {
    const common: monaco.editor.IStandaloneEditorConstructionOptions = {
      theme: 'vs-dark',
      automaticLayout: true,
      readOnly: options.readOnly,
      fontSize: options.settings?.fontSize ?? 14,
      fontFamily: options.settings?.fontFamily ?? 'monospace',
      minimap: { enabled: false },
      scrollBeyondLastLine: false,
      accessibilitySupport: 'on',
    }
    if (diffEnabled) {
      original = monaco.editor.createModel(originalText, options.language)
      diff = monaco.editor.createDiffEditor(container, {
        ...common,
        renderSideBySide: true,
      })
      diff.setModel({ original, modified: model })
    } else editor = monaco.editor.create(container, { ...common, model })
    if (view) current()?.restoreViewState(view)
    if (options.cursorChanged)
      current()?.onDidChangeCursorPosition(options.cursorChanged)
    if (options.language === 'php') {
      opener = monaco.editor.registerEditorOpener({
        openCodeEditor(source, uri, selection) {
          if (
            source !== current() ||
            uri.scheme !== 'arp' ||
            uri.authority !== options.workspaceId
          )
            return false
          options.navigate?.(
            locationTarget(options.workspaceId, uri, selection),
          )
          return true
        },
      })
    }
  }
  updateSettings(options.settings)
  if (options.active !== false) attach()

  return {
    getModel: () => model,
    captureSelection,
    cancelNavigation,
    clearDiagnostics: () =>
      monaco.editor.setModelMarkers(model, 'phpactor', []),
    async locations(kind) {
      cancelNavigation()
      const position = current()?.getPosition()
      if (!position) return
      const request = new monaco.CancellationTokenSource()
      navigation = request
      try {
        const result = await locationsRequest(
          model,
          position,
          request.token,
          `textDocument/${kind}`,
        )
        if (navigation !== request || !result) return
        return result.map(({ uri, range }) =>
          locationTarget(options.workspaceId, uri, range),
        )
      } finally {
        if (navigation === request) navigation = undefined
        request.dispose()
      }
    },
    getVersionId: () => model.getVersionId(),
    getValue: () => model.getValue(),
    setValue: (value) => model.setValue(value),
    setReadOnly: (readOnly) => {
      options.readOnly = readOnly
      ;(diff ?? editor)?.updateOptions({ readOnly })
    },
    setDiffEnabled(enabled) {
      if (diffEnabled === enabled) return
      diffEnabled = enabled
      if (current()) {
        detach()
        attach()
      }
    },
    updateSettings,
    setActive(active) {
      if (active && !current()) attach()
      if (!active && current()) detach()
    },
    view: () => current()?.saveViewState() ?? view,
    restore(state) {
      view = state
      current()?.restoreViewState(state)
    },
    markSaved(value) {
      originalText = value
      original?.setValue(value)
    },
    focus: () => current()?.focus(),
    revealLine: (line, column = 1) => {
      const position = model.validatePosition({ lineNumber: line, column })
      current()?.setPosition(position)
      current()?.revealPositionInCenter(position)
    },
    onChange: (handler) => model.onDidChangeContent(handler),
    dispose: () => {
      detach()
      model.dispose()
    },
  }
}
