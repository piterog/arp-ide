type CommandContext = 'workbench' | 'editor' | 'input' | 'terminal'

interface Shortcut {
  key: string
  ctrl?: boolean
  alt?: boolean
  shift?: boolean
  contexts: readonly CommandContext[]
}

const workbenchAndEditor = ['workbench', 'editor'] as const

const catalog = {
  'project.open': 'Abrir projeto…',
  'files.quickOpen': 'Abrir arquivo…',
  'files.openPath': 'Abrir por caminho relativo…',
  'files.recent': 'Arquivos recentes…',
  'files.clearRecent': 'Limpar arquivos recentes',
  'editor.save': 'Salvar',
  'editor.close': 'Fechar aba',
  'project.close': 'Fechar projeto',
  'window.new': 'Nova janela',
  'edit.copy': 'Copiar',
  'edit.cut': 'Recortar',
  'edit.paste': 'Colar',
  'settings.open': 'Preferências do editor…',
  'settings.ai': 'Preferências de IA…',
  'git.toggle': 'Git',
  'terminal.toggle': 'Terminal',
  'git.openCommit': 'Revisar commit',
  'about.open': 'Sobre o ArP',
  'editor.back': 'Voltar',
  'search.workspace': 'Buscar no projeto',
  'php.definition': 'Ir para definição',
  'php.references': 'Buscar referências',
  'ai.toggle': 'Assistente',
} as const

export type CommandId = keyof typeof catalog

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
    key: 't',
    ctrl: true,
    shift: true,
    contexts: ['workbench', 'editor', 'terminal'],
  },
  'git.toggle': {
    key: 'g',
    ctrl: true,
    shift: true,
    contexts: workbenchAndEditor,
  },
  'git.openCommit': { key: 'k', ctrl: true, contexts: ['workbench'] },
  'ai.toggle': {
    key: 'i',
    ctrl: true,
    alt: true,
    contexts: workbenchAndEditor,
  },
} satisfies Partial<Record<CommandId, Shortcut>>

export interface CommandRegistration {
  run: () => void | Promise<void>
  enabled?: () => boolean
  unavailable?: () => string | undefined
}

function keyCombination(shortcut: Shortcut) {
  return [
    shortcut.ctrl ? 'Ctrl' : '',
    shortcut.alt ? 'Alt' : '',
    shortcut.shift ? 'Shift' : '',
    shortcut.key.toUpperCase(),
  ]
    .filter(Boolean)
    .join('+')
}

export function ignoreShortcut(event: KeyboardEvent) {
  return (
    event.defaultPrevented ||
    event.isComposing ||
    event.repeat ||
    event.metaKey ||
    event.getModifierState('AltGraph')
  )
}

function commandContext(target: EventTarget | null): CommandContext {
  if (!(target instanceof globalThis.Element)) return 'workbench'
  // A closed menubar trigger keeps workbench shortcuts; an open menu owns its keys.
  if (target.closest('dialog, [role="dialog"], [role="menu"]')) return 'input'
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
    event.key.toLowerCase() === shortcut.key.toLowerCase() &&
    event.ctrlKey === Boolean(shortcut.ctrl) &&
    event.altKey === Boolean(shortcut.alt) &&
    event.shiftKey === Boolean(shortcut.shift) &&
    shortcut.contexts.includes(context)
  )
}

export function createCommandRegistry(
  commands: Partial<Record<CommandId, CommandRegistration>>,
  bindings: Partial<Record<CommandId, Shortcut>> = shortcuts,
) {
  const registered = Object.entries(bindings) as [CommandId, Shortcut][]
  const byContext = new Map<string, CommandId>()
  for (const [id, shortcut] of registered) {
    for (const context of shortcut.contexts) {
      const key = `${context}:${keyCombination(shortcut)}`
      const previous = byContext.get(key)
      if (previous)
        throw new Error(
          `Atalho duplicado para ${previous} e ${id} em ${context}.`,
        )
      byContext.set(key, id)
    }
  }

  function describe(id: CommandId) {
    const command = commands[id]
    const binding = bindings[id]
    const reason =
      command?.unavailable?.() ??
      (command && (command.enabled?.() ?? true)
        ? undefined
        : 'Comando indisponível neste contexto.')
    return {
      label: catalog[id],
      shortcut: binding ? keyCombination(binding) : undefined,
      reason,
    }
  }

  function canExecute(id: CommandId) {
    return !describe(id).reason
  }

  function execute(id: CommandId) {
    if (!canExecute(id)) return false
    void commands[id]?.run()
    return true
  }

  function handleKeydown(event: KeyboardEvent) {
    if (ignoreShortcut(event)) return false
    const context = commandContext(event.target)
    const match = registered.find(([, shortcut]) =>
      matchesShortcut(event, shortcut, context),
    )
    if (!match || !canExecute(match[0])) return false
    event.preventDefault()
    return execute(match[0])
  }

  return { describe, canExecute, execute, handleKeydown }
}

export type CommandRegistry = ReturnType<typeof createCommandRegistry>

export function canFocusMenu(target: EventTarget | null) {
  const context = commandContext(target)
  return context === 'workbench' || context === 'editor'
}
