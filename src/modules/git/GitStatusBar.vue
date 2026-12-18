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

const props = defineProps<{ workspaceId: string }>()
const emit = defineEmits<{ branches: []; synced: [] }>()
defineExpose({ sync })
const head = ref<Extract<GitResponse, { type: 'head' }>>()
const repository = ref(true)
const syncing = ref<'pull' | 'push'>()
const message = ref('')
const failed = ref(false)
let operationId: string | undefined
let disposed = false
let refreshing = false
let refreshAgain = false
let stopWatching: (() => void) | undefined

function errorText(cause: unknown) {
  if (isAppError(cause)) return cause.message
  if (cause && typeof cause === 'object' && 'message' in cause)
    return String(cause.message)
  return 'A operação Git falhou.'
}

async function perform(request: GitRequest): Promise<GitResponse> {
  const channel = new Channel<GitEvent>()
  const result = new Promise<GitEvent>((resolve) => {
    channel.onmessage = resolve
  })
  const operation = await invoke<Operation>('git_start', {
    workspaceId: props.workspaceId,
    request,
    onResult: channel,
  })
  operationId = operation.id
  try {
    const event = await result
    if (event.operationId !== operation.id)
      throw new Error('Resposta Git de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    return event.reply.data
  } finally {
    operationId = undefined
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

async function sync(kind: 'pull' | 'push') {
  if (syncing.value) return
  if (!head.value?.upstream) {
    failed.value = true
    message.value =
      'A branch atual não tem upstream. Configure-o pelo terminal.'
    return
  }
  syncing.value = kind
  failed.value = false
  message.value = kind === 'pull' ? 'Pull em andamento…' : 'Push em andamento…'
  try {
    await perform({ type: kind === 'pull' ? 'pullUpstream' : 'pushUpstream' })
    if (disposed) return
    message.value = kind === 'pull' ? 'Pull concluído.' : 'Push concluído.'
  } catch (cause) {
    if (disposed) return
    failed.value = true
    message.value = errorText(cause)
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
  try {
    await invoke('operation_cancel', {
      workspaceId: props.workspaceId,
      operationId,
    })
  } catch (cause) {
    if (!disposed) message.value = errorText(cause)
  }
}

function start() {
  stopWatching?.()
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
      :disabled="!head"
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
      data-testid="git-status-pull"
      :disabled="!!syncing || !head?.upstream"
      :title="
        head?.upstream
          ? `Pull de ${head.upstream}`
          : 'A branch atual não tem upstream'
      "
      @click="sync('pull')"
    >
      Pull
    </button>
    <button
      type="button"
      data-testid="git-status-push"
      :disabled="!!syncing || !head?.upstream"
      :title="
        head?.upstream
          ? `Push para ${head.upstream}`
          : 'A branch atual não tem upstream'
      "
      @click="sync('push')"
    >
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
</style>
