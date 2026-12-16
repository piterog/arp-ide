<script setup lang="ts">
import { onBeforeUnmount, ref, shallowRef } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
  GitEvent,
  GitHistoryPage,
  GitRequest,
  Operation,
} from '../../shared/contracts/poc'
import { graphWidth, layoutHistory } from './historyGraph'

const props = defineProps<{
  workspaceId: string
  onCleanupError: (workspaceId: string, message: string) => void
}>()
const emit = defineEmits<{ close: [] }>()
const workspaceId = props.workspaceId
const page = shallowRef<GitHistoryPage>()
const graph = shallowRef<ReturnType<typeof layoutHistory>>()
const nextCursor = ref<string | null>(null)
const number = ref(0)
const loading = ref(false)
const message = ref('')
const error = ref('')
const pageLabel = ref<HTMLElement>()
const dateFormat = new Intl.DateTimeFormat('pt-BR', {
  dateStyle: 'short',
  timeStyle: 'short',
})
let stopActive: (() => void) | undefined

function formatDate(seconds: number) {
  const time = new Date(seconds * 1000)
  return Number.isFinite(time.getTime())
    ? dateFormat.format(time)
    : 'Data inválida'
}

function errorText(cause: unknown) {
  return cause &&
    typeof cause === 'object' &&
    'message' in cause &&
    typeof cause.message === 'string'
    ? cause.message
    : 'Não foi possível carregar o histórico Git.'
}

function cleanupError(label: string, cause: unknown) {
  props.onCleanupError(workspaceId, `${label}: ${errorText(cause)}`)
}

function cancelOperation(operationId: string) {
  void invoke('operation_cancel', { workspaceId, operationId }).catch(
    (cause: unknown) =>
      cleanupError('Falha ao cancelar a leitura do histórico', cause),
  )
}

function dismissCursor(cursor: string | null) {
  if (!cursor) return
  const channel = new Channel<GitEvent>()
  let event: GitEvent | undefined
  let id: string | undefined
  const report = (cause: unknown) =>
    cleanupError('Falha ao encerrar a sessão de histórico', cause)
  function finish() {
    if (!event || !id) return
    channel.onmessage = () => {}
    if (event.operationId !== id)
      report(new Error('Resposta Git de outra operação.'))
    else if (event.reply.type === 'error') report(event.reply.data)
    else if (event.reply.data.type !== 'completed')
      report(new Error('Resposta Git incompatível.'))
  }
  channel.onmessage = (value) => {
    event = value
    finish()
  }
  const request: GitRequest = { type: 'historyDismiss', cursor }
  void invoke<Operation>('git_start', {
    workspaceId,
    request,
    onResult: channel,
  })
    .then((operation) => {
      id = operation.id
      finish()
    })
    .catch(report)
}

async function load(cursor?: string) {
  stopActive?.()
  error.value = ''
  message.value = ''
  loading.value = true
  nextCursor.value = null
  if (!cursor) {
    page.value = undefined
    graph.value = undefined
    number.value = 0
  }

  const channel = new Channel<GitEvent>()
  let operationId: string | undefined
  let received: GitEvent | undefined
  let timer: ReturnType<typeof globalThis.setTimeout> | undefined
  let stopped = false
  let cancelledOperation = false
  let resolveResult: (value?: GitEvent) => void
  const result = new Promise<GitEvent | undefined>((resolve) => {
    resolveResult = resolve
  })

  function releaseStoppedRequest() {
    if (!stopped || !operationId) return
    if (received?.operationId === operationId) {
      if (
        received.reply.type === 'response' &&
        received.reply.data.type === 'history'
      )
        dismissCursor(received.reply.data.nextCursor)
      if (
        received.reply.type === 'error' &&
        received.reply.data.code === 'CLEANUP_FAILED'
      )
        cleanupError(
          'Falha ao limpar a leitura do histórico',
          received.reply.data,
        )
      channel.onmessage = () => {}
      received = undefined
    } else if (!cancelledOperation) {
      cancelledOperation = true
      cancelOperation(operationId)
    }
  }
  function stop() {
    stopped = true
    globalThis.clearTimeout(timer)
    resolveResult()
    releaseStoppedRequest()
    if (cursor) dismissCursor(cursor)
  }
  stopActive = stop
  channel.onmessage = (event) => {
    received = event
    resolveResult(event)
    releaseStoppedRequest()
  }

  try {
    const request: GitRequest = cursor
      ? { type: 'history', cursor }
      : { type: 'history' }
    const operation = await invoke<Operation>('git_start', {
      workspaceId,
      request,
      onResult: channel,
    })
    operationId = operation.id
    if (stopped) {
      releaseStoppedRequest()
      return
    }
    const event = await Promise.race([
      result,
      new Promise<never>((_resolve, reject) => {
        timer = globalThis.setTimeout(
          () =>
            reject(
              new Error(
                'Histórico Git indisponível. Atualize para tentar novamente.',
              ),
            ),
          70000,
        )
      }),
    ])
    if (!event || stopped) return
    if (event.operationId !== operationId)
      throw new Error('Resposta Git de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    const response = event.reply.data
    if (response.type !== 'history')
      throw new Error('Resposta de histórico Git incompatível.')
    if (cursor && response.headOid !== page.value?.headOid)
      throw new Error('O HEAD mudou. Atualize o histórico Git.')
    graph.value = layoutHistory(response.commits, graph.value?.lanes ?? [])
    page.value = response
    nextCursor.value = response.nextCursor
    number.value++
  } catch (cause) {
    if (!stopped) {
      error.value = errorText(cause)
      stop()
    }
  } finally {
    globalThis.clearTimeout(timer)
    if (!stopped) channel.onmessage = () => {}
    if (stopActive === stop) {
      stopActive = undefined
      loading.value = false
    }
  }
}

function refresh() {
  dismissCursor(nextCursor.value)
  void load()
}

function nextPage() {
  const cursor = nextCursor.value
  if (!cursor || loading.value) return
  pageLabel.value?.focus()
  void load(cursor)
}

function cancelLoading() {
  stopActive?.()
  stopActive = undefined
  loading.value = false
  message.value =
    'Carregamento cancelado. Atualize para iniciar uma nova leitura.'
}

onBeforeUnmount(() => {
  stopActive?.()
  dismissCursor(nextCursor.value)
})
void load()
</script>

<template>
  <section aria-label="Histórico Git" data-testid="git-history">
    <h3>Histórico do HEAD</h3>
    <div class="history-actions">
      <button type="button" @click="refresh">Atualizar histórico</button>
      <button v-if="loading" type="button" @click="cancelLoading">
        Cancelar leitura
      </button>
      <button type="button" @click="emit('close')">Fechar histórico</button>
    </div>
    <p v-if="loading" role="status">Carregando histórico Git…</p>
    <p v-if="message" role="status">{{ message }}</p>
    <p v-if="error" role="alert">{{ error }}</p>
    <template v-if="page">
      <p v-if="page.commits.length === 0">
        O repositório ainda não tem commits.
      </p>
      <template v-else>
        <p ref="pageLabel" role="status" tabindex="-1">
          Página {{ number }} · {{ page.commits.length }} commits
        </p>
        <ol class="commit-list" role="list" aria-label="Commits do HEAD">
          <li
            v-for="row in graph?.rows"
            :key="row.commit.oid"
            class="commit-row"
          >
            <div class="commit-graph" aria-hidden="true">
              <svg
                :viewBox="`0 0 ${graphWidth} 24`"
                preserveAspectRatio="none"
                focusable="false"
              >
                <line
                  v-for="(line, index) in row.segments"
                  :key="index"
                  :x1="line.from"
                  :y1="line.start"
                  :x2="line.to"
                  :y2="line.end"
                  stroke="currentColor"
                  vector-effect="non-scaling-stroke"
                />
              </svg>
              <span
                class="commit-node"
                :style="{ left: `${(row.point / graphWidth) * 100}%` }"
              />
            </div>
            <details class="commit-details">
              <summary>
                <bdi>{{ row.commit.subject || '(sem assunto)' }}</bdi>
                <small
                  ><code>{{ row.commit.oid.slice(0, 12) }}</code> ·
                  <bdi>{{ row.commit.author }}</bdi> ·
                  {{ formatDate(row.commit.authoredAt) }}</small
                >
                <small v-if="row.commit.shallowBoundary"
                  >Limite do clone raso</small
                >
                <small v-else-if="row.continues">Pais fora desta página</small>
                <small v-if="row.omittedConnections"
                  >Algumas conexões estão nos detalhes do commit.</small
                >
              </summary>
              <p>
                Commit <code>{{ row.commit.oid }}</code>
              </p>
              <p
                v-if="
                  row.commit.parents.length === 0 && !row.commit.shallowBoundary
                "
              >
                Commit sem pais.
              </p>
              <ul v-if="row.commit.parents.length" aria-label="Commits pais">
                <li v-for="parent in row.commit.parents" :key="parent">
                  <code>{{ parent }}</code>
                </li>
              </ul>
            </details>
          </li>
        </ol>
        <p v-if="page.limitReached" role="status">
          O histórico atingiu o limite de 10.000 commits por sessão.
        </p>
        <button
          v-if="nextCursor || loading"
          type="button"
          :disabled="loading || !nextCursor"
          @click="nextPage"
        >
          Próxima página
        </button>
      </template>
    </template>
  </section>
</template>

<style scoped>
.history-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.375rem;
}
.commit-list {
  list-style: none;
  padding: 0;
}
.commit-row {
  display: grid;
  grid-template-columns: min(32%, 130px) minmax(0, 1fr);
}
.commit-graph {
  position: relative;
}
.commit-graph svg {
  position: absolute;
  width: 100%;
  height: 100%;
}
.commit-node {
  position: absolute;
  top: 50%;
  width: 0.45rem;
  height: 0.45rem;
  transform: translate(-50%, -50%);
  background: currentColor;
  border-radius: 50%;
}
.commit-details {
  border-bottom: 1px solid #777;
  padding: 0.375rem 0.25rem;
  overflow-wrap: anywhere;
}
.commit-details small {
  display: block;
}
</style>
