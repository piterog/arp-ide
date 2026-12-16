<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
  GitComparisonSide,
  GitEvent,
  GitResponse,
  Operation,
} from '../../shared/contracts/poc'

const props = defineProps<{
  workspaceId: string
  path: string
  scope: 'staged' | 'unstaged'
  onCleanupError: (message: string) => void
}>()
const emit = defineEmits<{ close: [] }>()
const comparison = ref<Extract<GitResponse, { type: 'fileComparison' }>>()
const host = ref<HTMLElement>()
const errorMessage = ref('')
const loading = ref(true)
let operationId: string | undefined
let disposed = false
let view: { dispose(): void } | undefined
let timeout: ReturnType<typeof globalThis.setTimeout> | undefined
let finishCancelled: (() => void) | undefined
const cancelled = new Promise<null>((resolve) => {
  finishCancelled = () => resolve(null)
})

function describe(side: GitComparisonSide): string {
  if (side.state === 'absent') return 'Arquivo ausente'
  const text = side.text
  const crlf = /\r\n/.test(text)
  const bareLf = /(^|[^\r])\n/.test(text)
  const bareCr = /\r(?!\n)/.test(text)
  const kinds = [crlf, bareLf, bareCr].filter(Boolean).length
  const eol =
    kinds > 1
      ? 'mistos'
      : crlf
        ? 'CRLF'
        : bareLf
          ? 'LF'
          : bareCr
            ? 'CR'
            : 'sem quebra de linha'
  return `Presente${text.length === 0 ? ' (vazio)' : ''}; ${text.startsWith('\uFEFF') ? 'com BOM UTF-8' : 'sem BOM'}; finais de linha ${eol}`
}

async function cancel() {
  if (!operationId) return
  const id = operationId
  operationId = undefined
  try {
    await invoke('operation_cancel', {
      workspaceId: props.workspaceId,
      operationId: id,
    })
  } catch (error) {
    if (!disposed) errorMessage.value = errorText(error)
    else props.onCleanupError(errorText(error))
  }
}
function errorText(error: unknown): string {
  if (
    error &&
    typeof error === 'object' &&
    'message' in error &&
    typeof error.message === 'string'
  )
    return error.message
  return 'Não foi possível comparar o arquivo Git.'
}

async function load() {
  const channel = new Channel<GitEvent>()
  let deliver: ((event: GitEvent) => void) | undefined
  const result = new Promise<GitEvent>((resolve) => {
    deliver = resolve
  })
  channel.onmessage = (event) => deliver?.(event)
  try {
    const operation = await invoke<Operation>('git_start', {
      workspaceId: props.workspaceId,
      request: { type: 'fileComparison', path: props.path, scope: props.scope },
      onResult: channel,
    })
    operationId = operation.id
    if (disposed) {
      await cancel()
      return
    }
    const event = await Promise.race([
      result,
      cancelled,
      new Promise<never>((_resolve, reject) => {
        timeout = globalThis.setTimeout(
          () =>
            reject(new Error('Resultado Git indisponível; atualize o status.')),
          70000,
        )
      }),
    ])
    if (disposed || event === null) return
    if (event.operationId !== operation.id)
      throw new Error('Resposta Git de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    const response = event.reply.data
    if (
      response.type !== 'fileComparison' ||
      response.path !== props.path ||
      response.scope !== props.scope
    )
      throw new Error('Resposta Git incompatível foi descartada.')
    operationId = undefined
    comparison.value = response
    await nextTick()
    if (disposed || !host.value) return
    const { createReadOnlyComparison } = await import('../editor/monaco')
    if (disposed || !host.value) return
    view = createReadOnlyComparison(
      host.value,
      response.left.text ?? '',
      response.right.text ?? '',
    )
  } catch (error) {
    if (!disposed) {
      errorMessage.value = errorText(error)
      await cancel()
    }
  } finally {
    globalThis.clearTimeout(timeout)
    loading.value = false
  }
}
onBeforeUnmount(() => {
  disposed = true
  finishCancelled?.()
  globalThis.clearTimeout(timeout)
  view?.dispose()
  void cancel()
})
void load()
</script>

<template>
  <section aria-label="Comparação Git" data-testid="git-file-comparison">
    <h3>
      {{ path }} —
      {{ scope === 'staged' ? 'selecionado para commit' : 'não selecionado' }}
    </h3>
    <button type="button" @click="emit('close')">Fechar comparação Git</button>
    <p v-if="loading" role="status">Carregando comparação Git…</p>
    <p v-if="errorMessage" role="alert">{{ errorMessage }}</p>
    <template v-if="comparison">
      <p>
        Esquerda ({{ scope === 'staged' ? 'HEAD' : 'índice' }}):
        {{ describe(comparison.left) }}
      </p>
      <p>
        Direita ({{ scope === 'staged' ? 'índice' : 'disco' }}):
        {{ describe(comparison.right) }}
      </p>
      <p>
        Visualização somente leitura; diferenças de finais de linha podem ser
        normalizadas.
      </p>
      <div
        ref="host"
        class="comparison-host"
        data-testid="git-comparison-editor"
      />
    </template>
  </section>
</template>
<style scoped>
.comparison-host {
  height: 360px;
  min-width: 0;
  border: 1px solid #777;
}
</style>
