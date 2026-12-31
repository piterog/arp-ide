<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import {
  isAppError,
  type GitEvent,
  type GitRequest,
  type GitResponse,
  type Operation,
} from '../../shared/contracts/poc'
import { watchGitIndex } from '../search/watch'
import GitSyncFeedbackIcon from './GitSyncFeedback.vue'
import type { GitSyncFeedback, GitSyncKind } from './syncFeedback'

const props = defineProps<{ workspaceId: string; panelBusy?: boolean }>()
const emit = defineEmits<{
  branches: []
  synced: []
  feedback: [value: GitSyncFeedback | null]
}>()
defineExpose({ sync })
const head = ref<Extract<GitResponse, { type: 'head' }>>()
const repository = ref(true)
const syncing = ref<'fetch' | 'pull' | 'push'>()
const message = ref('')
const failed = ref(false)
const feedback = ref<GitSyncFeedback | null>(null)
const announcement = ref('')
let feedbackTimer: ReturnType<typeof globalThis.setTimeout> | undefined
let operationId: string | undefined
let cancellationRequested = false
let disposed = false
let refreshing = false
let refreshAgain = false
let stopWatching: (() => void) | undefined

function setFeedback(value: GitSyncFeedback | null) {
  globalThis.clearTimeout(feedbackTimer)
  feedbackTimer = undefined
  feedback.value = value
  emit('feedback', value)
}

function showSuccess(kind: GitSyncKind) {
  setFeedback({ kind, state: 'success' })
  feedbackTimer = globalThis.setTimeout(() => {
    setFeedback({ kind, state: 'leaving' })
    feedbackTimer = globalThis.setTimeout(() => setFeedback(null), 300)
  }, 3000)
}

function errorText(cause: unknown) {
  if (isAppError(cause)) return cause.message
  if (cause && typeof cause === 'object' && 'message' in cause)
    return String(cause.message)
  return 'A operação Git falhou.'
}

async function perform(
  request: GitRequest,
  track = false,
): Promise<GitResponse> {
  const channel = new Channel<GitEvent>()
  const result = new Promise<GitEvent>((resolve) => {
    channel.onmessage = resolve
  })
  const operation = await invoke<Operation>('git_start', {
    workspaceId: props.workspaceId,
    request,
    onResult: channel,
  })
  if (track) operationId = operation.id
  try {
    const event = await result
    if (event.operationId !== operation.id)
      throw new Error('Resposta Git de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    return event.reply.data
  } finally {
    if (track && operationId === operation.id) operationId = undefined
  }
}

async function refresh() {
  if (refreshing) {
    refreshAgain = true
    return
  }
  refreshing = true
  try {
    do {
      refreshAgain = false
      try {
        const response = await perform({ type: 'head' })
        if (disposed) return
        if (response.type === 'head') {
          head.value = response
          repository.value = true
        }
      } catch (cause) {
        if (disposed) return
        if (
          cause &&
          typeof cause === 'object' &&
          'code' in cause &&
          cause.code === 'NOT_REPOSITORY'
        )
          repository.value = false
      }
    } while (refreshAgain && !disposed)
  } finally {
    refreshing = false
  }
}

async function sync(kind: GitSyncKind) {
  if (syncing.value || props.panelBusy) return
  if (!head.value?.upstream) {
    setFeedback(null)
    announcement.value = ''
    failed.value = true
    message.value =
      'A branch atual não tem upstream. Configure-o pelo terminal.'
    return
  }
  syncing.value = kind
  cancellationRequested = false
  failed.value = false
  const label = kind === 'fetch' ? 'Fetch' : kind === 'pull' ? 'Pull' : 'Push'
  setFeedback({ kind, state: 'loading' })
  message.value = ''
  announcement.value = `${label} em andamento.`
  try {
    const response = await perform(
      {
        type:
          kind === 'fetch'
            ? 'fetchUpstream'
            : kind === 'pull'
              ? 'pullUpstream'
              : 'pushUpstream',
      },
      true,
    )
    if (disposed) return
    if (kind === 'fetch') {
      if (response.type !== 'fetchCompleted')
        throw new Error(
          'Resposta de fetch inválida; o repositório pode ter sido alterado.',
        )
      message.value = response.forced
        ? 'Houve reescrita de histórico em referência remota; referências removidas podem permanecer.'
        : ''
    } else if (response.type !== 'completed')
      throw new Error(
        'Resposta Git inválida; o repositório pode ter sido alterado.',
      )
    showSuccess(kind)
    announcement.value = `${label} concluído.`
  } catch (cause) {
    if (disposed) return
    setFeedback(null)
    announcement.value = ''
    failed.value = true
    message.value = errorText(cause)
    if (
      !cancellationRequested &&
      cause &&
      typeof cause === 'object' &&
      'code' in cause &&
      cause.code === 'CANCELLED'
    )
      message.value =
        'Operação interrompida. Pode ter ocorrido cancelamento, revogação de confiança ou limite de tempo.'
    if (
      cause &&
      typeof cause === 'object' &&
      'mayHaveChanged' in cause &&
      cause.mayHaveChanged
    )
      message.value += ' O repositório pode ter sido alterado; atualize o Git.'
  } finally {
    if (!disposed) {
      syncing.value = undefined
      emit('synced')
      void refresh()
    }
  }
}

async function cancel() {
  if (!operationId) return
  cancellationRequested = true
  try {
    await invoke('operation_cancel', {
      workspaceId: props.workspaceId,
      operationId,
    })
  } catch (cause) {
    if (!disposed) {
      failed.value = true
      message.value = `Não foi possível solicitar cancelamento: ${errorText(cause)}`
    }
  }
}

function start() {
  stopWatching?.()
  setFeedback(null)
  announcement.value = ''
  head.value = undefined
  repository.value = true
  message.value = ''
  void refresh()
  // Branch switches in the terminal rewrite .git/HEAD; a failed watch only loses live updates.
  stopWatching = watchGitIndex(
    props.workspaceId,
    () => void refresh(),
    () => {
      stopWatching = undefined
    },
  )
}

watch(() => props.workspaceId, start, { immediate: true })
onBeforeUnmount(() => {
  disposed = true
  setFeedback(null)
  stopWatching?.()
  void cancel()
})
</script>

<template>
  <div
    v-if="repository"
    class="git-status-bar"
    role="group"
    aria-label="Git"
    data-testid="git-status-bar"
  >
    <button
      type="button"
      data-testid="git-status-branch"
      :disabled="!!syncing || panelBusy || !head"
      :title="
        head?.branch
          ? `Branch atual ${head.branch}${head.upstream ? ` · upstream ${head.upstream}` : ' · sem upstream'}. Abrir branches`
          : 'HEAD destacado. Abrir branches'
      "
      @click="emit('branches')"
    >
      ⎇ {{ head ? (head.branch ?? 'HEAD destacado') : '…' }}
    </button>
    <button
      type="button"
      data-testid="git-status-fetch"
      :disabled="!!syncing || panelBusy || !head?.upstream"
      :title="
        head?.upstream
          ? `Fetch de ${head.upstream}`
          : 'A branch atual não tem upstream'
      "
      @click="sync('fetch')"
    >
      <GitSyncFeedbackIcon
        v-if="feedback?.kind === 'fetch'"
        :state="feedback.state"
      />
      Fetch
    </button>
    <button
      type="button"
      data-testid="git-status-pull"
      :disabled="!!syncing || panelBusy || !head?.upstream"
      :title="
        head?.upstream
          ? `Pull de ${head.upstream}`
          : 'A branch atual não tem upstream'
      "
      @click="sync('pull')"
    >
      <GitSyncFeedbackIcon
        v-if="feedback?.kind === 'pull'"
        :state="feedback.state"
      />
      Pull
    </button>
    <button
      type="button"
      data-testid="git-status-push"
      :disabled="!!syncing || panelBusy || !head?.upstream"
      :title="
        head?.upstream
          ? `Push para ${head.upstream}`
          : 'A branch atual não tem upstream'
      "
      @click="sync('push')"
    >
      <GitSyncFeedbackIcon
        v-if="feedback?.kind === 'push'"
        :state="feedback.state"
      />
      Push
    </button>
    <button
      v-if="syncing"
      type="button"
      data-testid="git-status-cancel"
      @click="cancel"
    >
      Cancelar
    </button>
    <span
      v-if="message"
      data-testid="git-status-message"
      :role="failed ? 'alert' : 'status'"
      :title="message"
      >{{ message.split('\n')[0] }}</span
    >
    <span class="sr-only" role="status" aria-live="polite">{{
      announcement
    }}</span>
  </div>
</template>

<style scoped>
.git-status-bar {
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
}
.git-status-bar button {
  padding: 1px 6px;
}
.git-status-bar [data-testid='git-status-branch'] {
  max-width: 24ch;
  overflow: hidden;
  text-overflow: ellipsis;
}
.git-status-bar [data-testid='git-status-message'] {
  max-width: 40ch;
  overflow: hidden;
  text-overflow: ellipsis;
}
.git-status-bar .sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}
</style>
