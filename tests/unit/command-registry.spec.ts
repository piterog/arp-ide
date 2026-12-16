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
  expect(key(xterm, { key: 'F12', altKey: true })).toBe(true)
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
