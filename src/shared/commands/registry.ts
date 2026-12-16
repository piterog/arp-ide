type CommandContext = 'workbench' | 'editor' | 'input' | 'terminal'

interface Shortcut {
  key: string
  ctrl?: boolean
  alt?: boolean
  shift?: boolean
  contexts: readonly CommandContext[]
}

const workbenchAndEditor = ['workbench', 'editor'] as const

const shortcuts = {
  'editor.save': { key: 's', ctrl: true, contexts: workbenchAndEditor },
  'editor.back': { key: 'arrowleft', alt: true, contexts: workbenchAndEditor },
  'files.quickOpen': { key: 'p', ctrl: true, contexts: workbenchAndEditor },
  'files.recent': { key: 'e', ctrl: true, contexts: workbenchAndEditor },
  'search.workspace': {
    key: 'f',
    ctrl: true,
    shift: true,
    contexts: workbenchAndEditor,
  },
  'php.definition': { key: 'b', ctrl: true, contexts: ['editor'] },
  'php.references': { key: 'f7', alt: true, contexts: ['editor'] },
  'terminal.toggle': {
    key: 'f12',
    alt: true,
    contexts: ['workbench', 'editor', 'terminal'],
  },
  'git.openCommit': { key: 'k', ctrl: true, contexts: ['workbench'] },
  'ai.toggle': {
    key: 'i',
    ctrl: true,
    alt: true,
    contexts: workbenchAndEditor,
  },
} satisfies Record<string, Shortcut>

export type CommandId = keyof typeof shortcuts

export interface CommandRegistration {
  run: () => void | Promise<void>
  enabled?: () => boolean
}

const commandIds = Object.keys(shortcuts) as CommandId[]

function commandContext(target: EventTarget | null): CommandContext {
  if (!(target instanceof Element)) return 'workbench'
  if (
    target.closest('.xterm, .terminal-host, [data-command-context="terminal"]')
  ) {
    return 'terminal'
  }
  if (
    target.closest(
      '.monaco-editor, .monaco-host, [data-command-context="editor"]',
    )
  ) {
    return 'editor'
  }
  if (
    target.closest(
      'input, select, textarea, [contenteditable]:not([contenteditable="false"]), [data-command-context="input"]',
    )
  ) {
    return 'input'
  }
  return 'workbench'
}

function matchesShortcut(
  event: KeyboardEvent,
  shortcut: Shortcut,
  context: CommandContext,
) {
  return (
    event.key.toLowerCase() === shortcut.key &&
    event.ctrlKey === Boolean(shortcut.ctrl) &&
    event.altKey === Boolean(shortcut.alt) &&
    event.shiftKey === Boolean(shortcut.shift) &&
    shortcut.contexts.includes(context)
  )
}

export function createCommandRegistry(
  commands: Partial<Record<CommandId, CommandRegistration>>,
) {
  function canExecute(id: CommandId) {
    const command = commands[id]
    return command !== undefined && (command.enabled?.() ?? true)
  }

  function execute(id: CommandId) {
    if (!canExecute(id)) return false
    void commands[id]?.run()
    return true
  }

  function handleKeydown(event: KeyboardEvent) {
    if (
      event.defaultPrevented ||
      event.isComposing ||
      event.repeat ||
      event.metaKey ||
      event.getModifierState('AltGraph')
    ) {
      return false
    }

    const context = commandContext(event.target)
    const id = commandIds.find((id) =>
      matchesShortcut(event, shortcuts[id], context),
    )
    if (!id || !canExecute(id)) return false
    event.preventDefault()
    void commands[id]?.run()
    return true
  }

  return { canExecute, execute, handleKeydown }
}
