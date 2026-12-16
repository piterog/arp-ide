<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import {
  isAppError,
  type AiEvent,
  type AiReply,
  type ContextPreview,
  type Operation,
} from '../../shared/contracts/poc'
import { watchGitIndex } from '../search/watch'
const props = defineProps<{ workspaceId: string; trusted: boolean }>()
const context = ref<ContextPreview>()
const title = ref('')
const body = ref('')
const stale = ref(false)
const busy = ref(false)
const feedback = ref('')
const operationId = ref<string>()
let generation = 0
let disposed = false
let stopWatching: (() => void) | undefined
function report(error: unknown) {
  feedback.value = isAppError(error)
    ? error.message
    : error instanceof Error
      ? error.message
      : 'A simulação falhou. Prepare um novo contexto.'
}
async function discard(id: string) {
  try {
    await invoke('ai_discard', {
      workspaceId: props.workspaceId,
      contextId: id,
    })
  } catch (error) {
    if (!(isAppError(error) && error.code === 'UNAUTHORIZED')) throw error
  }
}
async function cancel() {
  if (operationId.value) {
    try {
      await invoke('operation_cancel', {
        workspaceId: props.workspaceId,
        operationId: operationId.value,
      })
    } catch (error) {
      if (!disposed) report(error)
    }
  }
}
function invalidate() {
  generation++
  stale.value = true
  feedback.value =
    'O diff mudou. A sugestão anterior não está validada; prepare novo contexto.'
  stopWatching?.()
  stopWatching = undefined
  void cancel()
}
async function request(
  request: { type: 'preview' } | { type: 'generate'; contextId: string },
): Promise<AiReply> {
  const channel = new Channel<AiEvent>()
  let deliver: ((event: AiEvent) => void) | undefined
  const result = new Promise<AiEvent>((resolve) => {
    deliver = resolve
  })
  channel.onmessage = (event) => deliver?.(event)
  const operation = await invoke<Operation>('ai_start', {
    workspaceId: props.workspaceId,
    request,
    onResult: channel,
  })
  operationId.value = operation.id
  let timer: ReturnType<typeof globalThis.setTimeout> | undefined
  try {
    if (disposed) await cancel()
    const event = await Promise.race([
      result,
      new Promise<never>((_resolve, reject) => {
        timer = globalThis.setTimeout(
          () =>
            reject(
              new Error('Resultado indisponível. Prepare um novo contexto.'),
            ),
          70000,
        )
      }),
    ])
    if (event.operationId !== operation.id)
      throw new Error('Resposta de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    if (disposed && event.reply.type === 'preview')
      await discard(event.reply.data.id)
    return event.reply
  } finally {
    globalThis.clearTimeout(timer)
    operationId.value = undefined
  }
}
async function preview() {
  if (!props.trusted || busy.value || disposed) return
  busy.value = true
  const epoch = ++generation
  stopWatching?.()
  stopWatching = undefined
  feedback.value = ''
  try {
    if (context.value) await discard(context.value.id)
    context.value = undefined
    const reply = await request({ type: 'preview' })
    if (disposed || epoch !== generation) return
    if (reply.type !== 'preview')
      throw new Error('Resposta de preview inválida.')
    context.value = reply.data
    stale.value = false
    stopWatching = watchGitIndex(props.workspaceId, invalidate, (message) => {
      if (!disposed) {
        invalidate()
        feedback.value = message
      }
    })
  } catch (error) {
    if (!disposed && epoch === generation) report(error)
  } finally {
    busy.value = false
  }
}
async function generate() {
  const selected = context.value
  if (!selected || !props.trusted || stale.value || busy.value || disposed)
    return
  busy.value = true
  const epoch = generation
  feedback.value = ''
  try {
    const reply = await request({ type: 'generate', contextId: selected.id })
    if (disposed || epoch !== generation) return
    if (
      reply.type !== 'suggestion' ||
      reply.data.contextId !== selected.id ||
      reply.data.diffDigest !== selected.diffDigest
    )
      throw new Error('Sugestão de outro contexto foi descartada.')
    title.value = reply.data.title
    body.value = reply.data.body
    feedback.value = 'Sugestão simulada pronta. Revise e edite a mensagem.'
  } catch (error) {
    if (!disposed && epoch === generation) {
      stale.value = true
      report(error)
    }
  } finally {
    busy.value = false
  }
}
watch(
  () => props.trusted,
  (trusted) => {
    if (!trusted) {
      generation++
      stale.value = true
      stopWatching?.()
      stopWatching = undefined
      void cancel()
    }
  },
)
onBeforeUnmount(() => {
  disposed = true
  generation++
  stopWatching?.()
  void cancel()
  if (context.value)
    void discard(context.value.id).catch((error: unknown) =>
      globalThis.console.error(
        isAppError(error) ? error.code : 'CLEANUP_FAILED',
      ),
    )
})
</script>
<template>
  <section aria-label="Sugestão de commit simulada">
    <h2>Sugestão de commit</h2>
    <p>
      Simulação local, sem envio externo. Revise o contexto: a filtragem não
      garante ausência de todos os segredos.
    </p>
    <button
      data-testid="ai-preview"
      :disabled="!trusted || busy"
      @click="preview"
    >
      Preparar contexto selecionado
    </button>
    <button
      data-testid="ai-generate"
      :disabled="!trusted || busy || !context || stale"
      @click="generate"
    >
      Gerar sugestão simulada
    </button>
    <button v-if="busy" :disabled="!operationId" @click="cancel">
      Cancelar sugestão
    </button>
    <p v-if="!trusted">
      Marque o workspace como confiável para ler o contexto Git.
    </p>
    <p v-if="stale" role="alert">
      O contexto ou a sugestão precisa de nova revisão.
    </p>
    <p role="status">{{ feedback }}</p>
    <div v-if="context">
      <p>{{ context.files.length }} arquivo(s) selecionado(s).</p>
      <ul>
        <li v-for="file in context.files" :key="file">{{ file }}</li>
      </ul>
      <details v-if="context.promptTrusted">
        <summary>Regras do projeto confiável</summary>
        <pre>{{ context.prompt }}</pre>
      </details>
      <pre class="context-preview" data-testid="ai-context">{{
        context.text
      }}</pre>
    </div>
    <label
      >Título revisável
      <input v-model="title" data-testid="ai-title" :disabled="busy"
    /></label>
    <label
      >Corpo revisável
      <textarea v-model="body" data-testid="ai-body" :disabled="busy" />
    </label>
    <p v-if="title">
      A mensagem é um rascunho. A geração de uma nova sugestão substituirá os
      campos acima.
    </p>
  </section>
</template>
<style scoped>
.context-preview,
pre {
  max-height: 300px;
  overflow: auto;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  background: #161b22;
  color: #e6edf3;
  padding: 0.75rem;
}
label {
  display: block;
  margin-top: 0.5rem;
}
input,
textarea {
  display: block;
  width: min(100%, 650px);
}
textarea {
  min-height: 80px;
}
</style>
