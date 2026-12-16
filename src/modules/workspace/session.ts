import { ref, shallowRef } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type {
  RecentFile,
  RestoredSession,
  SessionLayout,
} from '../../shared/contracts/workbench'
import { validatedSettings, type EditorSettings } from '../settings/editor'

export function sessionMetadata(
  paths: readonly string[],
  active: string | null,
  dimensions: SessionLayout['dimensions'],
  position: (path: string) => { line: number; column: number } | undefined,
): SessionLayout {
  const selected = paths.slice(0, 32)
  if (active && !selected.includes(active) && paths.includes(active))
    selected[31] = active
  return {
    version: 1,
    tabs: selected.map((path) => ({
      path,
      ...(position(path) ?? { line: 1, column: 1 }),
    })),
    active: active && selected.includes(active) ? active : null,
    dimensions,
  }
}

// Keep writes ordered. Forget must be the last write for the current opening.
export function privateSession(
  workspaceId: string,
  snapshot: () => SessionLayout | undefined,
) {
  const sessionError = ref('')
  const settingsError = ref('')
  const forgotten = ref(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  let enabled = false
  let lastSaved = ''
  let pending = Promise.resolve()
  async function load() {
    const [session, preferences] = await Promise.allSettled([
      invoke<RestoredSession | null>('workspace_session_read', { workspaceId }),
      invoke<EditorSettings | null>('editor_settings_read', { workspaceId }),
    ])
    enabled = session.status === 'fulfilled'
    if (!enabled)
      sessionError.value =
        'Não foi possível ler a sessão. O registro anterior será preservado.'
    if (preferences.status === 'rejected')
      settingsError.value = 'Falha ao ler as preferências. Usando padrões.'
    return {
      session: session.status === 'fulfilled' ? session.value : null,
      settings: validatedSettings(
        preferences.status === 'fulfilled'
          ? (preferences.value ?? undefined)
          : undefined,
      ),
    }
  }
  function saveSettings(settings: EditorSettings) {
    const next = validatedSettings(settings)
    pending = pending.then(async () => {
      try {
        await invoke('editor_settings_write', { workspaceId, settings: next })
        settingsError.value = ''
      } catch {
        settingsError.value =
          'Preferências aplicadas apenas nesta janela. Falha ao salvar.'
      }
    })
  }
  function schedule() {
    if (!enabled) return
    clearTimeout(timer)
    timer = setTimeout(flush, 350)
  }
  function flush() {
    clearTimeout(timer)
    if (!enabled) return pending
    const layout = snapshot()
    if (!layout) return pending
    const stamp = JSON.stringify(layout)
    pending = pending.then(async () => {
      if (!enabled || stamp === lastSaved) return
      try {
        await invoke('workspace_session_write', { workspaceId, layout })
        lastSaved = stamp
        sessionError.value = ''
      } catch {
        sessionError.value =
          'Falha ao guardar as abas e as posições dos painéis.'
      }
    })
    return pending
  }
  function forget() {
    clearTimeout(timer)
    enabled = false
    pending = pending.then(async () => {
      try {
        await invoke('workspace_session_forget', { workspaceId })
        forgotten.value = true
        sessionError.value = ''
      } catch {
        sessionError.value =
          'Não foi possível apagar a sessão anterior. Tente novamente.'
      }
    })
    return pending
  }
  function dispose() {
    clearTimeout(timer)
    enabled = false
  }
  return {
    load,
    saveSettings,
    flush,
    schedule,
    forget,
    dispose,
    forgotten,
    sessionError,
    settingsError,
  }
}

// Owned by one EditorWorkspace. Closing the project releases the entire list.
export function recentFiles() {
  const entries = shallowRef<RecentFile[]>([])

  function visit(path: string) {
    entries.value = [
      { path },
      ...entries.value.filter((entry) => entry.path !== path),
    ].slice(0, 32)
  }

  function rememberPosition(
    path: string,
    position?: { line: number; column: number },
  ) {
    if (!position) return
    entries.value = entries.value.map((entry) =>
      entry.path === path ? { path, ...position } : entry,
    )
  }

  function clear() {
    entries.value = []
  }

  return { entries, visit, rememberPosition, clear }
}
