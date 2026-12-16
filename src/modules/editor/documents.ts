import { invoke } from '@tauri-apps/api/core'
import { shallowReactive } from 'vue'
import {
  isAppError,
  type FileReadResult,
  type RecoverySnapshot,
} from '../../shared/contracts/poc'
import type { TabState } from '../../shared/contracts/workbench'
import { closeSearch, consumeSearch, searchMessage } from '../search/stream'

export interface Document extends TabState {
  readonly initial: FileReadResult
  recovery?: RecoverySnapshot
}

export function validPath(path: string) {
  return (
    !path.includes('\0') &&
    path.split('/').every((part) => part && part !== '.' && part !== '..')
  )
}

// Each instance belongs to exactly one workspace window, so paths are unique within it.
export function documents(
  workspaceId: string,
  warn: (message: string) => void,
) {
  const tabs = shallowReactive(new Map<string, Document>())
  const loading = new Map<string, Promise<Document | undefined>>()
  let disposed = false

  async function load(path: string, current: () => boolean) {
    const initial = await invoke<FileReadResult>('file_read', {
      workspaceId,
      path,
    })
    if (disposed || !current()) return
    if (initial.revision.path !== path) throw new Error('Caminho inesperado')
    let recovery: RecoverySnapshot | undefined
    if (!initial.readOnly) {
      try {
        recovery =
          (await invoke<RecoverySnapshot | null>('file_recovery_read', {
            workspaceId,
            revision: initial.revision,
          })) ?? undefined
      } catch (error) {
        if (!disposed)
          warn(
            isAppError(error)
              ? error.message
              : 'Não foi possível consultar a recuperação local.',
          )
      }
    }
    if (disposed || !current()) return
    const tab = shallowReactive<Document>({
      path,
      initial,
      dirty: false,
      recovery,
    })
    tabs.set(path, tab)
    return tab
  }

  function read(path: string) {
    const existing = tabs.get(path)
    if (existing) return Promise.resolve(existing)
    const pending = loading.get(path)
    if (pending) return pending
    if (!validPath(path) || disposed) {
      warn('Caminho relativo inválido.')
      return
    }
    if (tabs.size + loading.size >= 128 || loading.size >= 8) {
      warn('Limite de arquivos atingido. Aguarde as leituras ou feche uma aba.')
      return
    }
    const current = (): boolean => loading.get(path) === request
    const request = load(path, current).finally(() => {
      if (current()) loading.delete(path)
    })
    loading.set(path, request)
    return request
  }

  return {
    tabs,
    read,
    close(path: string) {
      loading.delete(path)
      tabs.delete(path)
    },
    dispose() {
      disposed = true
    },
  }
}

// Serialize teardown and startup to keep one watcher even during a burst of opens.
export function watchDocuments(
  workspaceId: string,
  changed: (path: string) => void,
  failed: (message: string) => void,
) {
  let controller: AbortController | undefined
  let stream = Promise.resolve()
  function replace(paths: string[]) {
    controller?.abort()
    const next = new globalThis.AbortController()
    controller = next
    stream = stream
      .then(async () => {
        if (next.signal.aborted || !paths.length) return
        let id: string | undefined
        try {
          id = await invoke<string>('search_watch', { workspaceId, paths })
          await consumeSearch(workspaceId, id, next.signal, (payload) => {
            if (
              payload.type === 'externalChange' &&
              paths.includes(payload.path)
            )
              changed(payload.path)
            if (payload.type === 'finished' && payload.status === 'failed')
              failed(searchMessage(payload.error))
          })
        } catch (error) {
          if (!next.signal.aborted) failed(searchMessage(error))
        } finally {
          if (id) await closeSearch(workspaceId, id)
        }
      })
      .catch((error) => failed(searchMessage(error)))
  }
  return { replace, dispose: () => controller?.abort() }
}
