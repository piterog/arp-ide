import { isAppError } from '../../shared/contracts/poc'
import { Channel, invoke } from '@tauri-apps/api/core'
import type { SearchEvent, SearchPayload } from '../../shared/contracts/poc'
export function searchMessage(error: unknown): string {
  const messages: Record<string, string> = {
    UNAUTHORIZED: 'A sessão de busca não está mais autorizada.',
    INVALID_INPUT: 'Confira a consulta, extensões e filtros de busca.',
    LIMIT_EXCEEDED: 'O limite da busca foi atingido. Refine a consulta.',
    TOOL_MISSING: 'ripgrep não está disponível no caminho configurado.',
    TOOL_FAILED: 'ripgrep não concluiu a busca.',
    CANCELLED: 'Busca cancelada.',
    TIMEOUT: 'A busca excedeu o prazo de 60 segundos.',
    CLEANUP_FAILED: 'Não foi possível confirmar o encerramento da busca.',
    WATCH_FAILED:
      'Monitoramento de arquivos indisponível. Confira o arquivo antes de salvar.',
    RESCAN_REQUIRED:
      'O monitoramento perdeu eventos. Confira o arquivo e reative o monitoramento.',
  }
  if (isAppError(error)) return error.message
  if (typeof error === 'string') return messages[error] ?? 'A busca falhou.'
  if (error instanceof Error) return error.message
  return 'A busca falhou.'
}
export async function closeSearch(workspaceId: string, searchId: string) {
  try {
    await invoke('search_close', { workspaceId, searchId })
  } catch (error) {
    if (
      error !== 'UNAUTHORIZED' &&
      !(isAppError(error) && error.code === 'UNAUTHORIZED')
    )
      throw error
  }
}
export async function consumeSearch(
  workspaceId: string,
  id: string,
  signal: AbortSignal,
  receive: (payload: SearchPayload) => void | Promise<void>,
) {
  let sequence = 0
  let finished = false
  while (!signal.aborted && !finished) {
    const channel = new Channel<SearchEvent>()
    let accept: (() => void) | undefined
    let receiveError: unknown
    let failed = false
    const processed = new Promise<void>((resolve) => {
      accept = resolve
    })
    const aborted = () => accept?.()
    signal.addEventListener('abort', aborted, { once: true })
    channel.onmessage = (event) => {
      void (async () => {
        if (signal.aborted) {
          accept?.()
          return
        }
        if (event.id !== id || event.sequence !== sequence++)
          throw new Error(
            'Resultado de outra sessão ou fora de ordem foi descartado.',
          )
        finished = event.payload.type === 'finished'
        await receive(event.payload)
        accept?.()
      })().catch((error: unknown) => {
        failed = true
        receiveError = error
        accept?.()
      })
    }
    try {
      const sent = await invoke<boolean>('search_output', {
        workspaceId,
        searchId: id,
        onEvent: channel,
      })
      if (sent) await processed
      if (failed) throw receiveError
    } finally {
      signal.removeEventListener('abort', aborted)
    }
  }
}
