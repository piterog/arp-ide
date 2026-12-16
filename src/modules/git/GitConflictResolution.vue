<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
  GitConflict,
  GitEvent,
  GitRequest,
  GitResponse,
  Operation,
} from '../../shared/contracts/poc'

const props = defineProps<{
  workspaceId: string
  onCleanupError: (message: string) => void
}>()
const emit = defineEmits<{ close: []; mutated: []; stateChanged: [] }>()
const session = ref<string>()
const conflicts = ref<readonly GitConflict[]>([])
const recoveries = ref<Extract<GitResponse, { type: 'conflictRecoveries' }>>({
  type: 'conflictRecoveries',
  recoveries: [],
})
const selected = ref<GitConflict>()
const sides = ref<{ base: string; ours: string; theirs: string }>()
const resolvedText = ref('')
const preview =
  ref<Extract<GitResponse, { type: 'conflictResolutionPreview' }>>()
const loading = ref(false)
const busy = ref(false)
const error = ref('')
let operationId: string | undefined
let disposed = false

function errorText(cause: unknown) {
  return cause &&
    typeof cause === 'object' &&
    'message' in cause &&
    typeof cause.message === 'string'
    ? cause.message
    : 'Não foi possível operar sobre o conflito Git.'
}

async function request(request: GitRequest): Promise<GitResponse> {
  const channel = new Channel<GitEvent>()
  let deliver: ((event: GitEvent) => void) | undefined
  const result = new Promise<GitEvent>((resolve) => {
    deliver = resolve
  })
  channel.onmessage = (event) => deliver?.(event)
  const operation = await invoke<Operation>('git_start', {
    workspaceId: props.workspaceId,
    request,
    onResult: channel,
  })
  operationId = operation.id
  let timeout: ReturnType<typeof globalThis.setTimeout> | undefined
  let event: GitEvent
  try {
    event = await Promise.race([
      result,
      new Promise<never>((_resolve, reject) => {
        timeout = globalThis.setTimeout(
          () =>
            reject(
              new Error('A operação Git excedeu o prazo. Atualize o painel.'),
            ),
          70000,
        )
      }),
    ])
  } finally {
    if (timeout) globalThis.clearTimeout(timeout)
  }
  if (disposed) throw new Error('O painel de conflitos foi fechado.')
  if (event.operationId !== operation.id)
    throw new Error('Resposta Git de outra operação foi descartada.')
  operationId = undefined
  if (event.reply.type === 'error') throw event.reply.data
  return event.reply.data
}

async function load() {
  loading.value = true
  error.value = ''
  try {
    const branchResponse = await request({ type: 'localBranches' })
    if (branchResponse.type !== 'localBranches')
      throw new Error('Resposta incompatível ao abrir conflitos.')
    session.value = branchResponse.session
    const conflictResponse = await request({
      type: 'localConflicts',
      session: branchResponse.session,
    })
    if (conflictResponse.type !== 'localConflicts')
      throw new Error('Resposta incompatível ao listar conflitos.')
    conflicts.value = conflictResponse.conflicts
    const recoveryResponse = await request({ type: 'listConflictRecoveries' })
    if (recoveryResponse.type !== 'conflictRecoveries')
      throw new Error('Resposta incompatível ao listar recuperações.')
    recoveries.value = recoveryResponse
  } catch (cause) {
    if (!disposed) error.value = errorText(cause)
  } finally {
    if (!disposed) loading.value = false
  }
}

async function openConflict(conflict: GitConflict) {
  if (!session.value || !conflict.supported || busy.value) return
  busy.value = true
  selected.value = conflict
  preview.value = undefined
  error.value = ''
  try {
    const read = async (side: 'base' | 'ours' | 'theirs') => {
      const result = await request({
        type: 'readConflictSide',
        session: session.value!,
        conflictId: conflict.id,
        side,
      })
      if (result.type !== 'conflictSide' || result.conflictId !== conflict.id)
        throw new Error('Resposta incompatível ao ler estágio do conflito.')
      return result.text
    }
    sides.value = {
      base: await read('base'),
      ours: await read('ours'),
      theirs: await read('theirs'),
    }
    resolvedText.value = ''
  } catch (cause) {
    error.value = errorText(cause)
    selected.value = undefined
  } finally {
    busy.value = false
  }
}

async function prepareResolution() {
  if (!session.value || !selected.value || busy.value) return
  busy.value = true
  error.value = ''
  try {
    const result = await request({
      type: 'previewConflictResolution',
      session: session.value,
      conflictId: selected.value.id,
      resolvedText: resolvedText.value,
    })
    if (result.type !== 'conflictResolutionPreview')
      throw new Error('Resposta incompatível ao preparar a resolução.')
    preview.value = result
  } catch (cause) {
    error.value = errorText(cause)
    if (
      cause &&
      typeof cause === 'object' &&
      'mayHaveChanged' in cause &&
      cause.mayHaveChanged === true
    )
      emit('stateChanged')
  } finally {
    busy.value = false
  }
}

async function confirmResolution() {
  if (!session.value || !preview.value || busy.value) return
  busy.value = true
  error.value = ''
  try {
    const result = await request({
      type: 'confirmConflictResolution',
      session: session.value,
      confirmationId: preview.value.confirmationId,
    })
    if (
      result.type !== 'conflictResolutionResult' ||
      result.path !== preview.value.path
    )
      throw new Error('Resposta incompatível ao concluir a resolução.')
    emit('mutated')
    selected.value = undefined
    sides.value = undefined
    preview.value = undefined
    await load()
  } catch (cause) {
    const message = errorText(cause)
    if (
      cause &&
      typeof cause === 'object' &&
      'mayHaveChanged' in cause &&
      cause.mayHaveChanged === true
    )
      emit('stateChanged')
    await load()
    if (!disposed) error.value = message
  } finally {
    busy.value = false
  }
}

async function recover(id: string) {
  if (busy.value) return
  busy.value = true
  error.value = ''
  try {
    const result = await request({ type: 'recoverConflict', recoveryId: id })
    if (result.type !== 'completed')
      throw new Error('Resposta incompatível ao recuperar o journal Git.')
    await load()
    emit('mutated')
  } catch (cause) {
    error.value = errorText(cause)
    if (
      cause &&
      typeof cause === 'object' &&
      'mayHaveChanged' in cause &&
      cause.mayHaveChanged === true
    )
      emit('stateChanged')
  } finally {
    busy.value = false
  }
}

function cancel() {
  preview.value = undefined
  selected.value = undefined
  sides.value = undefined
}

async function cancelOperation() {
  if (!operationId) return
  const id = operationId
  operationId = undefined
  try {
    await invoke('operation_cancel', {
      workspaceId: props.workspaceId,
      operationId: id,
    })
  } catch (cause) {
    if (disposed) props.onCleanupError(errorText(cause))
    else error.value = errorText(cause)
  }
}

onMounted(() => void load())
onBeforeUnmount(() => {
  disposed = true
  void cancelOperation()
})
</script>

<template>
  <section
    aria-label="Resolução de conflitos Git"
    data-testid="git-conflict-resolution"
  >
    <h3>Resolver conflitos Git</h3>
    <p>
      Somente arquivos UTF-8 suportados são editáveis. Nenhuma resolução
      automática é aplicada.
    </p>
    <p v-if="loading" role="status">Carregando conflitos e recuperações…</p>
    <p v-if="error" role="alert">{{ error }}</p>

    <section
      v-if="recoveries.recoveries.length"
      aria-label="Recuperação Git pendente"
    >
      <h4>Recuperação pendente</h4>
      <p>
        O Git fica bloqueado para novas alterações até concluir a recuperação.
      </p>
      <ul>
        <li v-for="item in recoveries.recoveries" :key="item.id">
          <code>{{ item.path }}</code>
          <span v-if="item.committed">
            A resolução terminou; falta limpar o journal.</span
          >
          <span v-else>
            A operação foi interrompida; restaurar arquivo e índice
            anteriores.</span
          >
          <button :disabled="busy" @click="recover(item.id)">
            {{
              item.committed
                ? 'Concluir limpeza'
                : 'Restaurar conteúdo anterior'
            }}
          </button>
        </li>
      </ul>
    </section>

    <ul v-if="!selected" data-testid="git-conflict-list">
      <li v-for="conflict in conflicts" :key="conflict.id">
        <code>{{ conflict.path }}</code>
        <span v-if="!conflict.supported"> — {{ conflict.reason }}</span>
        <button
          :disabled="busy || !conflict.supported"
          @click="openConflict(conflict)"
        >
          Inspecionar e resolver
        </button>
      </li>
      <li v-if="!loading && conflicts.length === 0">
        Nenhum conflito de índice.
      </li>
    </ul>

    <div v-if="selected && sides" data-testid="git-conflict-editor">
      <h4>{{ selected.path }}</h4>
      <div class="conflict-sides">
        <section>
          <h5>Base</h5>
          <pre>{{ sides.base }}</pre>
        </section>
        <section>
          <h5>Ours · local</h5>
          <pre>{{ sides.ours }}</pre>
        </section>
        <section>
          <h5>Theirs · entrante</h5>
          <pre>{{ sides.theirs }}</pre>
        </section>
      </div>
      <label>
        Resultado resolvido completo
        <textarea
          v-model="resolvedText"
          :disabled="busy || !!preview"
          rows="16"
        />
      </label>
      <div v-if="preview" role="alert" data-testid="git-conflict-confirmation">
        Confirmar gravação atômica em {{ preview.path }} ({{
          preview.byteCount
        }}
        bytes) e atualização do índice?
        <button
          :disabled="busy"
          data-testid="git-conflict-confirm"
          @click="confirmResolution"
        >
          Confirmar resolução
        </button>
      </div>
      <button v-else :disabled="busy" @click="prepareResolution">
        Preparar resolução
      </button>
      <button :disabled="busy" @click="cancel">Cancelar sem alterações</button>
    </div>
    <button :disabled="busy" @click="emit('close')">Fechar</button>
  </section>
</template>

<style scoped>
.conflict-sides {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0.75rem;
}
.conflict-sides pre {
  max-height: 16rem;
  overflow: auto;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
textarea {
  box-sizing: border-box;
  display: block;
  width: 100%;
  font-family: monospace;
}
@media (max-width: 800px) {
  .conflict-sides {
    grid-template-columns: 1fr;
  }
}
</style>
