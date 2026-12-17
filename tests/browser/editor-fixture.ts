import { mockIPC, mockWindows } from '@tauri-apps/api/mocks'

const host = window as unknown as {
  shortcutProbe: {
    events: string[]
    savedText: string
    commands: string[]
    cspCounts: Record<string, number>
  }
}
// This ordinary browser fixture has no native privileges. Production keeps its bridge.
const revision = {
  path: 'shortcuts.txt',
  digest: 'a'.repeat(64),
  encoding: 'utf8',
}
host.shortcutProbe = { events: [], savedText: '', commands: [], cspCounts: {} }
document.addEventListener('securitypolicyviolation', (event) => {
  const counts = host.shortcutProbe.cspCounts
  counts[event.effectiveDirective] = (counts[event.effectiveDirective] ?? 0) + 1
})
mockWindows('main')
mockIPC((command, args) => {
  host.shortcutProbe.commands.push(command)
  switch (command) {
    case 'workspace_session_read':
    case 'workspace_session_write':
    case 'editor_settings_read':
      return null
    case 'workspace_list_children':
      return { entries: [], truncated: false }
    case 'workspace_open':
      if (args && typeof args === 'object' && 'startup' in args && args.startup)
        return null
      return {
        id: '123e4567-e89b-42d3-a456-426614174000',
        label: 'repo',
        analysis: {
          state: 'defined',
          generation: 0,
          source: 'platform',
          target: { phpTarget: '8.4', laravelMajor: null },
        },
        phpTarget: '8.4',
        laravelMajor: null,
        trust: 'untrusted',
      }
    case 'file_read':
      return {
        revision,
        text: 'ARP_KEYBOARD_FIXTURE\n',
        eol: 'lf',
        readOnly:
          new URL(window.location.href).searchParams.get('readOnly') === '1',
      }
    case 'workspace_mark_dirty':
    case 'file_recovery_read':
    case 'file_recovery_write':
    case 'workspace_close':
      return null
    case 'file_recovery_clear':
      return true
    case 'file_save':
      if (
        !args ||
        typeof args !== 'object' ||
        !('text' in args) ||
        typeof args.text !== 'string'
      )
        throw new Error('Missing save text')
      host.shortcutProbe.savedText = args.text
      return { ...revision, digest: 'b'.repeat(64) }
    case 'search_watch':
      throw {
        code: 'CANCELLED',
        message: 'Watch desativado na fixture de teclado.',
        retryable: false,
      }
    default:
      throw new Error(`IPC inesperado na fixture: ${command}`)
  }
})
await import('../../src/main.ts')
