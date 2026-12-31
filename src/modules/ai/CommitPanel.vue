<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import {
  aiProviders,
  isAppError,
  type AiEvent,
  type AiReply,
  type AiRequest,
  type AiToolsStatus,
  type ContextPreview,
  type Operation,
} from '../../shared/contracts/poc'
import { watchGitIndex } from '../search/watch'
const props = defineProps<{ workspaceId: string; trusted: boolean }>()
const emit = defineEmits<{ use: [message: string] }>()
const tools = ref<AiToolsStatus>()
const context = ref<ContextPreview>()
const title = ref('')
const body = ref('')
const stale = ref(false)
const suggestionInvalid = ref(false)
const hasGeneratedSuggestion = ref(false)
const busy = ref(false)
const feedback = ref('')
const operationId = ref<string>()
let generation = 0
let disposed = false
let stopWatching: (() => void) | undefined
// The choice shown before sending; the backend refuses a request if it changed since.
const chosen = computed(() => {
  const settings = tools.value?.settings
  if (!settings || settings.provider === 'none') return undefined
  const tool = tools.value?.tools.find((t) => t.provider === settings.provider)
  return { ...settings, ...aiProviders[settings.provider], tool }
})
const unavailable = computed(() => {
  if (!tools.value) return 'Lendo as preferências de IA…'
  if (!chosen.value)
    return 'Nenhuma ferramenta de IA configurada. Escolha uma em Editar › Preferências de IA.'
  const reviewed = context.value?.generation
  if (reviewed) {
    return reviewed.provider === chosen.value.provider &&
      reviewed.model === chosen.value.model
      ? undefined
      : 'As preferências mudaram. Prepare e revise um novo contexto.'
  }
  if (context.value?.blockedReason === 'notPrepared')
    return 'Prepare e revise um novo contexto para autorizar outro envio.'
  if (context.value?.blockedReason === 'unsupported')
    return 'O filesystem do cache não oferece a proteção necessária. A edição manual continua disponível.'
  if (context.value?.blockedReason === 'busy')
    return 'Há outra preparação ou geração de IA em andamento. Aguarde e prepare novamente.'
  if (context.value?.blockedReason === 'resourceLimit')
    return 'A preparação excedeu o orçamento de recursos. A edição manual continua disponível.'
  if (context.value?.blockedReason === 'preparationFailed')
    return 'A preparação protegida da ferramenta falhou. Prepare novamente ou use a edição manual.'
  if (!chosen.value.tool?.available)
    return `${chosen.value.label} não foi encontrado nesta conta. Instale e faça login pelo terminal.`
  if (!chosen.value.tool.validated)
    return 'Geração indisponível: a versão e a identidade da ferramenta ainda não foram validadas.'
  return 'Prepare e revise um novo contexto antes de enviar.'
})
async function loadTools() {
  try {
    tools.value = await invoke<AiToolsStatus>('ai_tools_status', {
      workspaceId: props.workspaceId,
    })
  } catch (error) {
    if (!disposed) report(error)
  }
}
onMounted(loadTools)
function report(error: unknown) {
  feedback.value = isAppError(error)
    ? error.message
    : error instanceof Error
      ? error.message
      : 'A sugestão falhou. Prepare um novo contexto.'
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
  if (hasGeneratedSuggestion.value) suggestionInvalid.value = true
  feedback.value =
    'O diff mudou. A sugestão anterior não está validada; prepare novo contexto.'
  stopWatching?.()
  stopWatching = undefined
  void cancel()
}
async function request(request: AiRequest): Promise<AiReply> {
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
          // The tool itself is limited to 120 s in Rust.
          request.type === 'generate' ? 130000 : 70000,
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
  if (title.value && hasGeneratedSuggestion.value)
    suggestionInvalid.value = true
  busy.value = true
  const epoch = ++generation
  stopWatching?.()
  stopWatching = undefined
  feedback.value = ''
  try {
    if (context.value) await discard(context.value.id)
    context.value = undefined
    await loadTools()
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
  const authorization = selected?.generation
  const target = authorization && {
    ...authorization,
    label: aiProviders[authorization.provider].label,
  }
  if (
    !selected ||
    !target ||
    unavailable.value ||
    !props.trusted ||
    stale.value ||
    busy.value ||
    disposed
  )
    return
  busy.value = true
  const epoch = generation
  feedback.value = `Aguardando ${target.label}…`
  context.value = {
    ...selected,
    generation: null,
    blockedReason: 'notPrepared',
  }
  try {
    const reply = await request({
      type: 'generate',
      contextId: selected.id,
      permitId: target.permitId,
      provider: target.provider,
      model: target.model,
    })
    if (disposed || epoch !== generation) return
    if (
      reply.type !== 'suggestion' ||
      reply.data.contextId !== selected.id ||
      reply.data.diffDigest !== selected.diffDigest
    )
      throw new Error('Sugestão de outro contexto foi descartada.')
    title.value = reply.data.title
    body.value = reply.data.body
    hasGeneratedSuggestion.value = true
    suggestionInvalid.value = false
    feedback.value = `Sugestão de ${target.label} pronta. Revise e edite a mensagem.${
      reply.data.usage ? ` Consumo: ${reply.data.usage}.` : ''
    }`
  } catch (error) {
    if (!disposed && epoch === generation) {
      stale.value = true
      if (hasGeneratedSuggestion.value) suggestionInvalid.value = true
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
      if (hasGeneratedSuggestion.value) suggestionInvalid.value = true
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
  <section aria-label="Sugestão de commit">
    <h2>Sugestão de commit</h2>
    <p>
      Revise o contexto antes de enviar: a filtragem não garante ausência de
      todos os segredos. A IA só sugere o texto; o commit continua com você.
    </p>
    <p data-testid="ai-destination">
      <template v-if="chosen">
        Destino: {{ chosen.label }}, modelo
        {{ chosen.model || 'padrão da ferramenta' }}, contexto enviado à
        {{ chosen.destination }}.
      </template>
      <template v-else-if="unavailable">{{ unavailable }}</template>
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
      :disabled="!trusted || busy || !context || stale || !!unavailable"
      :title="unavailable"
      @click="generate"
    >
      Enviar e gerar sugestão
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
      <p v-if="context.generation" data-testid="ai-generation-review">
        Preparação: {{ aiProviders[context.generation.provider].label }}, versão
        {{ context.generation.version }}, modelo
        {{ context.generation.model || 'padrão da ferramenta' }}, destino
        {{ context.generation.destination }}. Ao enviar, você autoriza esta
        preparação.
      </p>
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
    <template v-if="title">
      <p>
        A mensagem é um rascunho. A geração de uma nova sugestão substituirá os
        campos acima.
      </p>
      <button
        data-testid="ai-use"
        :disabled="busy || !trusted || suggestionInvalid || !title.trim()"
        :title="
          !trusted
            ? 'Confie no workspace para usar a sugestão.'
            : suggestionInvalid
              ? 'Prepare o contexto e gere uma nova sugestão antes de usá-la.'
              : undefined
        "
        @click="
          emit(
            'use',
            body.trim() ? `${title.trim()}\n\n${body.trim()}` : title.trim(),
          )
        "
      >
        Usar no commit
      </button>
    </template>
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
