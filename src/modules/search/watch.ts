import { invoke } from '@tauri-apps/api/core'
import { closeSearch, consumeSearch, searchMessage } from './stream'
function watchSource(
  workspaceId: string,
  command: 'search_watch' | 'ai_watch',
  args: Record<string, unknown>,
  changed: (path: string) => void,
  failed: (message: string) => void,
): () => void {
  const controller = new globalThis.AbortController()
  let id: string | undefined
  void (async () => {
    try {
      id = await invoke<string>(command, { workspaceId, ...args })
      if (!controller.signal.aborted)
        await consumeSearch(workspaceId, id, controller.signal, (payload) => {
          if (payload.type === 'externalChange') changed(payload.path)
          if (payload.type === 'finished' && payload.status === 'failed')
            failed(searchMessage(payload.error))
        })
    } catch (error) {
      if (!controller.signal.aborted) failed(searchMessage(error))
    } finally {
      if (id) {
        try {
          await closeSearch(workspaceId, id)
        } catch (error) {
          failed(searchMessage(error))
        }
      }
    }
  })()
  return () => {
    controller.abort()
    if (id)
      void closeSearch(workspaceId, id).catch((error: unknown) =>
        failed(searchMessage(error)),
      )
  }
}
export function watchFile(
  workspaceId: string,
  path: string,
  changed: () => void,
  failed: (message: string) => void,
): () => void {
  return watchSource(
    workspaceId,
    'search_watch',
    { paths: [path] },
    (changedPath) => {
      if (changedPath === path) changed()
    },
    failed,
  )
}
export function watchGitIndex(
  workspaceId: string,
  changed: () => void,
  failed: (message: string) => void,
): () => void {
  return watchSource(workspaceId, 'ai_watch', {}, () => changed(), failed)
}
