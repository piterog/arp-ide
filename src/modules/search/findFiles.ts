import { invoke } from '@tauri-apps/api/core'
import { closeSearch, consumeSearch, searchMessage } from './stream'

const queryByteLimit = 256

export async function findWorkspaceFiles(
  workspaceId: string,
  query: string,
  signal: AbortSignal,
): Promise<{ paths: string[]; truncated: boolean }> {
  signal.throwIfAborted()
  if (
    !query.trim() ||
    query.includes('\0') ||
    new TextEncoder().encode(query).length > queryByteLimit
  ) {
    throw new Error('Digite um nome ou caminho de até 256 bytes.')
  }

  const id = await invoke<string>('workspace_find_files', {
    workspaceId,
    query,
  })
  let closing: Promise<void> | undefined
  const close = () => (closing ??= closeSearch(workspaceId, id))
  const cancel = () => {
    void close().catch((error: unknown) =>
      globalThis.console.error(searchMessage(error)),
    )
  }
  signal.addEventListener('abort', cancel, { once: true })

  try {
    signal.throwIfAborted()
    const paths: string[] = []
    let truncated = false
    await consumeSearch(workspaceId, id, signal, (payload) => {
      if (payload.type === 'fileNames') {
        paths.push(...payload.paths)
        truncated ||= payload.truncated
      } else if (payload.type !== 'finished') {
        throw new Error('A busca por nome recebeu um resultado inválido.')
      } else if (payload.status !== 'succeeded') {
        const message =
          payload.error === 'TIMEOUT'
            ? 'A busca por nome excedeu o prazo de 10 segundos.'
            : searchMessage(payload.error)
        throw new Error(message)
      }
    })
    signal.throwIfAborted()
    return { paths, truncated }
  } finally {
    signal.removeEventListener('abort', cancel)
    await close()
  }
}
