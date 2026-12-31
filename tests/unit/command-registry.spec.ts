import { expect, it, vi } from 'vitest'
import { createCommandRegistry } from '../../src/shared/commands/registry'

it('usa a mesma disponibilidade para botão e atalho', () => {
  const search = vi.fn()
  let workspaceOpen = false
  const registry = createCommandRegistry({
    'search.workspace': { enabled: () => workspaceOpen, run: search },
  })
  const event = () =>
    new KeyboardEvent('keydown', {
      key: 'F',
      ctrlKey: true,
      shiftKey: true,
      cancelable: true,
    })

  expect(registry.execute('search.workspace')).toBe(false)
  expect(registry.handleKeydown(event())).toBe(false)

  workspaceOpen = true
  expect(registry.execute('search.workspace')).toBe(true)
  const shortcut = event()
  expect(registry.handleKeydown(shortcut)).toBe(true)
  expect(shortcut.defaultPrevented).toBe(true)
  expect(search).toHaveBeenCalledTimes(2)
})

it('preserva atalhos de campos, Monaco e xterm e evita duplicar um evento consumido', () => {
  const commit = vi.fn()
  const save = vi.fn()
  const quickOpen = vi.fn()
  const recent = vi.fn()
  const terminal = vi.fn()
  const registry = createCommandRegistry({
    'git.openCommit': { run: commit },
    'editor.save': { run: save },
    'files.quickOpen': { run: quickOpen },
    'files.recent': { run: recent },
    'terminal.toggle': { run: terminal },
  })
  const field = document.createElement('input')
  const editor = document.createElement('div')
  const xterm = document.createElement('div')
  editor.className = 'monaco-editor'
  xterm.className = 'xterm'
  for (const target of [field, editor, xterm]) {
    target.addEventListener('keydown', registry.handleKeydown)
  }
  editor.addEventListener(
    'keydown',
    (event) => {
      if (event.key === 's') event.preventDefault()
    },
    { capture: true },
  )

  function key(target: HTMLElement, options: KeyboardEventInit) {
    const event = new KeyboardEvent('keydown', { cancelable: true, ...options })
    target.dispatchEvent(event)
    return event.defaultPrevented
  }

  expect(key(field, { key: 's', ctrlKey: true })).toBe(false)
  expect(key(field, { key: 'e', ctrlKey: true })).toBe(false)
  expect(key(xterm, { key: 'p', ctrlKey: true })).toBe(false)
  expect(key(xterm, { key: 'e', ctrlKey: true })).toBe(false)
  expect(key(xterm, { key: 'T', ctrlKey: true, shiftKey: true })).toBe(true)
  expect(key(xterm, { key: 'F12', altKey: true })).toBe(false)
  expect(key(editor, { key: 'k', ctrlKey: true })).toBe(false)
  expect(key(editor, { key: 'p', ctrlKey: true })).toBe(true)
  expect(key(editor, { key: 'e', ctrlKey: true })).toBe(true)
  expect(key(editor, { key: 'p', ctrlKey: true, repeat: true })).toBe(false)
  expect(key(editor, { key: 's', ctrlKey: true })).toBe(true)
  expect(save).not.toHaveBeenCalled()
  expect(commit).not.toHaveBeenCalled()
  expect(terminal).toHaveBeenCalledTimes(1)
  expect(quickOpen).toHaveBeenCalledTimes(1)
  expect(recent).toHaveBeenCalledTimes(1)
})

it('publica atalhos e explica indisponibilidade dos comandos de menu', () => {
  const toggle = vi.fn()
  let project = false
  const registry = createCommandRegistry({
    'git.toggle': {
      run: toggle,
      unavailable: () => (project ? undefined : 'Abra um projeto.'),
    },
    'project.open': { run: vi.fn() },
  })
  const key = () =>
    new KeyboardEvent('keydown', {
      key: 'G',
      ctrlKey: true,
      shiftKey: true,
      cancelable: true,
    })
  expect(registry.describe('git.toggle')).toMatchObject({
    shortcut: 'Ctrl+Shift+G',
    reason: 'Abra um projeto.',
  })
  expect(registry.describe('project.open').shortcut).toBeUndefined()
  expect(registry.handleKeydown(key())).toBe(false)
  project = true
  expect(registry.handleKeydown(key())).toBe(true)
  expect(toggle).toHaveBeenCalledOnce()
})

it('rejeita teclas duplicadas em contextos sobrepostos', () => {
  const duplicate = { key: 'g', ctrl: true, contexts: ['editor'] } as const
  expect(() =>
    createCommandRegistry(
      {},
      {
        'git.toggle': duplicate,
        'php.definition': { ...duplicate, key: 'G' },
      },
    ),
  ).toThrow(/git.toggle/)
  expect(() =>
    createCommandRegistry(
      {},
      {
        'git.toggle': duplicate,
        'php.definition': { ...duplicate, contexts: ['workbench'] },
      },
    ),
  ).not.toThrow()
})

it('mantém atalhos no menu fechado e cede as teclas ao menu aberto', () => {
  const open = vi.fn()
  const registry = createCommandRegistry({ 'files.quickOpen': { run: open } })
  const bar = document.createElement('div')
  bar.setAttribute('role', 'menubar')
  const trigger = document.createElement('button')
  const menu = document.createElement('div')
  menu.setAttribute('role', 'menu')
  const item = document.createElement('button')
  menu.append(item)
  bar.append(trigger, menu)
  document.body.append(bar)
  const press = (target: HTMLElement) => {
    const event = new KeyboardEvent('keydown', {
      key: 'p',
      ctrlKey: true,
      cancelable: true,
      bubbles: true,
    })
    target.addEventListener('keydown', registry.handleKeydown, { once: true })
    target.dispatchEvent(event)
    return event.defaultPrevented
  }
  expect(press(item)).toBe(false)
  expect(open).not.toHaveBeenCalled()
  expect(press(trigger)).toBe(true)
  expect(open).toHaveBeenCalledOnce()
  bar.remove()
})

it('preserva digitação em diálogo, composição e AltGraph', () => {
  const git = vi.fn()
  const registry = createCommandRegistry({ 'git.toggle': { run: git } })
  const dialog = document.createElement('dialog')
  const button = document.createElement('button')
  dialog.append(button)
  dialog.addEventListener('keydown', registry.handleKeydown)
  const event = (options?: KeyboardEventInit) =>
    new KeyboardEvent('keydown', {
      key: 'G',
      ctrlKey: true,
      shiftKey: true,
      cancelable: true,
      bubbles: true,
      ...options,
    })
  const inside = event()
  button.dispatchEvent(inside)
  expect(inside.defaultPrevented).toBe(false)
  expect(registry.handleKeydown(event({ isComposing: true }))).toBe(false)
  const altGraph = event()
  vi.spyOn(altGraph, 'getModifierState').mockImplementation(
    (key) => key === 'AltGraph',
  )
  expect(registry.handleKeydown(altGraph)).toBe(false)
  expect(git).not.toHaveBeenCalled()
})

it('não intercepta Command nem combinações de Command e Control no registro atual', () => {
  const save = vi.fn()
  const registry = createCommandRegistry({ 'editor.save': { run: save } })
  for (const ctrlKey of [false, true]) {
    const event = new KeyboardEvent('keydown', {
      key: 's',
      metaKey: true,
      ctrlKey,
      cancelable: true,
    })
    expect(registry.handleKeydown(event)).toBe(false)
    expect(event.defaultPrevented).toBe(false)
  }
  expect(save).not.toHaveBeenCalled()
})
