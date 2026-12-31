<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
  GitBranch,
  GitEvent,
  GitFailure,
  GitRequest,
  GitResponse,
  GitStatusEntry,
  Operation,
} from '../../shared/contracts/poc'
import type { OpenTarget } from '../../shared/contracts/workbench'
import GitFileComparison from './GitFileComparison.vue'
import GitBranchComparison from './GitBranchComparison.vue'
import GitHistory from './GitHistory.vue'
import GitConflictResolution from './GitConflictResolution.vue'
import GitBranchList from './GitBranchList.vue'
import GitSyncFeedbackIcon from './GitSyncFeedback.vue'
import type { GitSyncFeedback } from './syncFeedback'
const props = defineProps<{
  workspaceId: string
  trusted: boolean
  dirtyPaths?: string[]
  syncFeedback?: GitSyncFeedback | null
}>()
const emit = defineEmits<{
  open: [target: OpenTarget]
  /** Network operations run in the footer bar (ADRs 022 and 028). */
  sync: [kind: 'fetch' | 'pull' | 'push']
  'busy-change': [busy: boolean]
}>()
const entries = ref<GitStatusEntry[]>([])
const isUntracked = (entry: GitStatusEntry) =>
  entry.index === '?' && entry.worktree === '?'
const isConflict = (entry: GitStatusEntry) =>
  ['DD', 'AU', 'UD', 'UA', 'DU', 'AA', 'UU'].includes(
    `${entry.index}${entry.worktree}`,
  )
const conflicts = computed(() => entries.value.filter(isConflict))
const isStaged = (entry: GitStatusEntry) =>
  !isConflict(entry) &&
  !isUntracked(entry) &&
  entry.index !== ' ' &&
  entry.index !== '?'
const stagedEntries = computed(() => entries.value.filter(isStaged))
const unstagedEntries = computed(() =>
  entries.value.filter(
    (entry) =>
      !isConflict(entry) && !isUntracked(entry) && entry.worktree !== ' ',
  ),
)
const untrackedEntries = computed(() => entries.value.filter(isUntracked))
const diff = ref<{ text: string; staged: boolean }>()
const statusFresh = ref(false)
const statusRevision = ref<string>()
const dirty = computed(() => new Set(props.dirtyPaths))
const dirtyStaged = computed(() =>
  stagedEntries.value.filter((entry) => dirty.value.has(entry.path)),
)
const message = ref('')
const commitMessage = ref('')
const commitOpen = ref(false)
const commitInput = ref<globalThis.HTMLTextAreaElement>()
const review = ref<{ diff: string; staged: string }>()
const localBusy = ref(false)
const busy = computed(
  () => localBusy.value || props.syncFeedback?.state === 'loading',
)
watch(localBusy, (value) => emit('busy-change', value), { flush: 'sync' })
const localRemote = ref(false)
const operationId = ref<string>()
let operationWorkspace: string | undefined
let interrupt: (() => void) | undefined
// The graph is the default center view; the key reloads it after commits and syncs.
const historyOpen = ref(true)
const historyKey = ref(0)
const branchesOpen = ref(false)
const branches = ref<readonly GitBranch[]>([])
const branchesLoading = ref(false)
const branchesError = ref('')
const pickedBranch = ref<string>()
// Narrow panels show one column at a time.
const tab = ref<'stage' | 'center' | 'branches'>('stage')
const conflictsOpen = ref(false)
const historyButton = ref<HTMLElement>()
let disposed = false
let generation = 0
const fileComparison = ref<{
  path: string
  scope: 'staged' | 'unstaged'
  key: number
}>()
let nextComparisonKey = 0
const center = computed(() => {
  if (fileComparison.value) return 'comparison'
  if (branchesOpen.value) return 'branches'
  if (conflictsOpen.value) return 'conflicts'
  if (commitOpen.value) return 'review'
  if (diff.value) return 'diff'
  return historyOpen.value ? 'history' : 'empty'
})
const centerLabels = {
  comparison: 'Comparação',
  branches: 'Comparar branches',
  conflicts: 'Conflitos',
  review: 'Revisão',
  diff: 'Diff',
  history: 'Histórico',
  empty: 'Histórico',
} as const
const pending = computed(() => [
  ...unstagedEntries.value,
  ...untrackedEntries.value,
])
const statusBadges: Record<string, [string, string]> = {
  M: ['Modificado', 'modified'],
  T: ['Tipo alterado', 'modified'],
  A: ['Adicionado', 'added'],
  '?': ['Não rastreado', 'added'],
  D: ['Removido', 'deleted'],
  R: ['Renomeado', 'renamed'],
  C: ['Copiado', 'renamed'],
  U: ['Conflito', 'conflict'],
}
function badge(code: string) {
  return statusBadges[code] ?? ['Alterado', 'modified']
}
const canCommit = computed(
  () =>
    props.trusted &&
    !busy.value &&
    statusFresh.value &&
    review.value &&
    commitMessage.value.trim(),
)

function closeCommit() {
  commitOpen.value = false
  review.value = undefined
}

function absent(entry: GitStatusEntry) {
  if (untrackedEntries.value.some((current) => current.path === entry.path))
    return false
  if (isConflict(entry)) return entry.index === 'D' && entry.worktree === 'D'
  return (
    entry.worktree === 'D' || (entry.index === 'D' && entry.worktree === ' ')
  )
}

function openFile(entry: GitStatusEntry) {
  if (!props.trusted || disposed || !statusFresh.value || absent(entry)) return
  emit('open', {
    workspaceId: props.workspaceId,
    path: entry.path,
    origin: 'git',
    focus: true,
  })
}
function compareFile(path: string, scope: 'staged' | 'unstaged') {
  if (!props.trusted || busy.value || disposed || !statusFresh.value) return
  branchesOpen.value = false
  conflictsOpen.value = false
  diff.value = undefined
  closeCommit()
  fileComparison.value = { path, scope, key: ++nextComparisonKey }
  tab.value = 'center'
}
function openHistory() {
  if (!props.trusted || busy.value || disposed) return
  fileComparison.value = undefined
  closeCommit()
  branchesOpen.value = false
  conflictsOpen.value = false
  diff.value = undefined
  historyOpen.value = true
  tab.value = 'center'
}
// Requests from the footer or the assistant can arrive while the panel reads the status.
let afterBusy: (() => void) | undefined
watch(busy, (value) => {
  if (value || !afterBusy) return
  const next = afterBusy
  afterBusy = undefined
  next()
})
function openBranches(name?: string) {
  if (!props.trusted || disposed) return
  if (busy.value) {
    afterBusy = () => openBranches(name)
    return
  }
  fileComparison.value = undefined
  closeCommit()
  conflictsOpen.value = false
  diff.value = undefined
  pickedBranch.value = name
  branchesOpen.value = true
  tab.value = 'center'
}
function openConflicts() {
  if (!props.trusted || busy.value || disposed) return
  branchesOpen.value = false
  fileComparison.value = undefined
  diff.value = undefined
  closeCommit()
  conflictsOpen.value = true
  tab.value = 'center'
}
function showDiff(staged: boolean) {
  fileComparison.value = undefined
  branchesOpen.value = false
  conflictsOpen.value = false
  closeCommit()
  tab.value = 'center'
  void action({ type: 'diff', staged })
}
/** Read-only list for the side column; failures stay there instead of the panel message. */
async function loadBranchList(epoch: number) {
  if (branchesOpen.value) return
  branchesLoading.value = true
  branchesError.value = ''
  try {
    const response = await perform({ type: 'localBranches' })
    if (disposed || epoch !== generation) return
    branches.value = response.type === 'localBranches' ? response.branches : []
  } catch (error) {
    if (!disposed && epoch === generation) branchesError.value = failure(error)
  } finally {
    if (!disposed && epoch === generation) branchesLoading.value = false
  }
}
async function closeHistory() {
  historyOpen.value = false
  await nextTick()
  historyButton.value?.focus()
}
function historyCleanupError(workspaceId: string, error: string) {
  if (!disposed && props.trusted && workspaceId === props.workspaceId)
    message.value = error
}
function comparisonCleanupError(error: string) {
  if (!disposed) message.value = `Falha ao cancelar comparação Git: ${error}`
}
function failure(error: unknown) {
  if (
    error &&
    typeof error === 'object' &&
    'message' in error &&
    typeof error.message === 'string'
  )
    return error.message
  return 'A operação Git falhou. Atualize o status antes de tentar novamente.'
}
async function perform(request: GitRequest): Promise<GitResponse> {
  const workspaceId = props.workspaceId
  const epoch = generation
  const channel = new Channel<GitEvent>()
  let deliver: ((event: GitEvent) => void) | undefined
  const result = new Promise<GitEvent>((resolve) => {
    deliver = resolve
  })
  channel.onmessage = (event) => deliver?.(event)
  const operation = await invoke<Operation>('git_start', {
    workspaceId,
    request,
    onResult: channel,
  })
  operationId.value = operation.id
  operationWorkspace = workspaceId
  let timer: ReturnType<typeof globalThis.setTimeout> | undefined
  try {
    if (disposed || epoch !== generation) {
      await cancel()
      throw new Error('Operação Git cancelada.')
    }
    const event = await Promise.race([
      result,
      new Promise<never>((_resolve, reject) => {
        interrupt = () => reject(new Error('Operação Git cancelada.'))
        timer = globalThis.setTimeout(
          () =>
            reject(
              new Error(
                'Resultado Git indisponível; atualize o status do repositório.',
              ),
            ),
          70000,
        )
      }),
    ])
    if (event.operationId !== operation.id)
      throw new Error('Resposta Git de outra operação foi descartada.')
    if (event.reply.type === 'error') throw event.reply.data
    return event.reply.data
  } finally {
    globalThis.clearTimeout(timer)
    operationId.value = undefined
    operationWorkspace = undefined
    interrupt = undefined
  }
}
function apply(response: GitResponse, request?: GitRequest) {
  if (response.type === 'status') {
    entries.value = response.entries
    statusFresh.value = true
    statusRevision.value = response.revision ?? undefined
    if (response.revisionError) message.value = response.revisionError
  }
  if (response.type === 'diff' && request?.type === 'diff')
    diff.value = { text: response.text, staged: request.staged }
  if (response.type === 'commit') {
    message.value = response.pushError
      ? `Commit ${response.oid.slice(0, 12)} criado localmente. Falha no push: ${response.pushError.message}`
      : `Commit ${response.oid.slice(0, 12)} ${request?.type === 'commit' && request.push ? 'criado e enviado ao remoto local' : 'criado localmente'}.`
  }
}
async function action(request: GitRequest) {
  if (busy.value || !props.trusted || disposed) return
  if (
    (request.type === 'stage' || request.type === 'unstage') &&
    !statusRevision.value
  ) {
    statusFresh.value = false
    message.value =
      'Atualize o status e revise os arquivos antes de selecionar alterações.'
    return
  }
  fileComparison.value = undefined
  review.value = undefined
  if (request.type !== 'diff') diff.value = undefined
  if (request.type === 'pull') historyKey.value++
  const epoch = generation
  localBusy.value = true
  message.value = ''
  try {
    const observed = request.type === 'stage' || request.type === 'unstage'
    const outgoing: GitRequest =
      observed && statusRevision.value
        ? {
            type:
              request.type === 'stage' ? 'stageObserved' : 'unstageObserved',
            paths: request.paths,
            revision: statusRevision.value,
          }
        : request
    if (observed) statusRevision.value = undefined
    const response = await perform(outgoing)
    if (disposed || generation !== epoch) return
    apply(response, request)
    if (request.type !== 'status' && request.type !== 'diff') {
      statusFresh.value = false
      const status = await perform({ type: 'status' })
      if (disposed || generation !== epoch) return
      apply(status)
    }
    if (request.type === 'status') await loadBranchList(epoch)
  } catch (error) {
    if (!disposed && generation === epoch) {
      if (
        request.type === 'status' ||
        (error as GitFailure | undefined)?.code === 'STALE' ||
        ((request.type === 'stage' ||
          request.type === 'unstage' ||
          request.type === 'commit' ||
          request.type === 'pull' ||
          request.type === 'push') &&
          (error as GitFailure | undefined)?.mayHaveChanged)
      )
        statusFresh.value = false
      message.value = failure(error)
      if ((error as GitFailure | undefined)?.mayHaveChanged)
        message.value +=
          ' O estado pode ter mudado; atualize o status. Nenhuma alteração foi desfeita automaticamente.'
    }
  } finally {
    localBusy.value = false
  }
}

async function readReview(epoch: number) {
  const status = await perform({ type: 'status' })
  if (epoch !== generation || disposed) return undefined
  if (status.type !== 'status')
    throw new Error('Resposta de status Git inválida.')
  apply(status)
  if (conflicts.value.length)
    throw new Error('Resolva os conflitos antes de revisar o commit.')
  if (!stagedEntries.value.length)
    throw new Error('Selecione alterações antes de revisar o commit.')
  const staged = JSON.stringify(
    stagedEntries.value.map(({ path, originalPath, index }) => [
      path,
      originalPath,
      index,
    ]),
  )
  const comparison = await perform({ type: 'diff', staged: true })
  if (epoch !== generation || disposed) return undefined
  if (comparison.type !== 'diff' || !comparison.text)
    throw new Error('Diff selecionado indisponível para revisão.')
  return { staged, diff: comparison.text }
}

/** `draft` comes from the AI suggestion the user reviewed; it never commits by itself. */
async function openCommit(draft?: string) {
  if (!props.trusted || disposed) return
  if (busy.value) {
    afterBusy = () => void openCommit(draft)
    return
  }
  if (typeof draft === 'string') commitMessage.value = draft
  const epoch = generation
  review.value = undefined
  fileComparison.value = undefined
  branchesOpen.value = false
  conflictsOpen.value = false
  diff.value = undefined
  commitOpen.value = true
  tab.value = 'stage'
  localBusy.value = true
  statusFresh.value = false
  message.value = ''
  try {
    review.value = await readReview(epoch)
  } catch (error) {
    if (epoch === generation && !disposed) message.value = failure(error)
  } finally {
    localBusy.value = false
  }
  await nextTick()
  commitInput.value?.focus()
}
defineExpose({ openCommit, openBranches, refresh: onBranchMutation })

async function confirmCommit(push: boolean) {
  const reviewed = review.value
  if (!canCommit.value || !reviewed || (push && !localRemote.value)) return
  const commit = { type: 'commit', message: commitMessage.value, push } as const
  const epoch = generation
  review.value = undefined
  statusFresh.value = false
  localBusy.value = true
  message.value = ''
  try {
    const latest = await readReview(epoch)
    if (!latest || epoch !== generation || disposed) return
    if (latest.staged !== reviewed.staged || latest.diff !== reviewed.diff) {
      review.value = latest
      message.value =
        'A seleção mudou. Revise o diff atualizado antes de confirmar.'
      return
    }
    statusFresh.value = false
    const response = await perform(commit)
    if (epoch !== generation || disposed) return
    if (response.type !== 'commit')
      throw new Error('Resposta de commit Git inválida.')
    apply(response, commit)
    commitOpen.value = false
    commitMessage.value = ''
    diff.value = undefined
    historyKey.value++
    const status = await perform({ type: 'status' })
    if (epoch === generation && !disposed) apply(status)
  } catch (error) {
    if (epoch === generation && !disposed) {
      const warning = (error as GitFailure | undefined)?.mayHaveChanged
        ? ' O índice pode ter mudado. Atualize o status antes de continuar.'
        : ''
      message.value = [message.value, failure(error) + warning]
        .filter(Boolean)
        .join(' ')
    }
  } finally {
    localBusy.value = false
  }
}
function onBranchMutation() {
  statusFresh.value = false
  diff.value = undefined
  review.value = undefined
  fileComparison.value = undefined
  historyKey.value++
  void action({ type: 'status' })
}
function closeBranches() {
  branchesOpen.value = false
  void loadBranchList(generation)
}
function onConflictMutation() {
  conflictsOpen.value = false
  onBranchMutation()
}
async function cancel() {
  const id = operationId.value
  const workspaceId = operationWorkspace
  if (!id || !workspaceId) return
  const finish = interrupt
  try {
    await invoke('operation_cancel', {
      workspaceId,
      operationId: id,
    })
    finish?.()
  } catch (error) {
    if (!disposed) message.value = failure(error)
  }
}
async function selectRemote() {
  if (busy.value || !props.trusted) return
  localBusy.value = true
  try {
    await invoke('git_remote_select', { workspaceId: props.workspaceId })
    localRemote.value = true
    message.value = 'Remoto local selecionado.'
  } catch (error) {
    message.value = failure(error)
  } finally {
    localBusy.value = false
  }
}
function reset() {
  generation++
  afterBusy = undefined
  localRemote.value = false
  entries.value = []
  statusFresh.value = false
  diff.value = undefined
  fileComparison.value = undefined
  historyOpen.value = true
  historyKey.value++
  branchesOpen.value = false
  branches.value = []
  branchesError.value = ''
  conflictsOpen.value = false
  commitOpen.value = false
  commitMessage.value = ''
  review.value = undefined
  message.value = ''
  tab.value = 'stage'
  void cancel()
}
// Opening the panel in a trusted project reads the status, as the side list and graph need it.
watch(
  () => [props.workspaceId, props.trusted] as const,
  ([workspaceId, trusted], previous) => {
    if (previous && (!trusted || workspaceId !== previous[0])) reset()
    if (trusted) void action({ type: 'status' })
  },
  { immediate: true },
)
onBeforeUnmount(() => {
  disposed = true
  generation++
  emit('busy-change', false)
  void cancel()
})
</script>
<template>
  <section aria-label="Git" class="git-panel">
    <p v-if="!trusted" class="git-note">
      Marque o workspace como confiável para usar Git.
    </p>
    <div class="git-toolbar" role="toolbar" aria-label="Ações Git">
      <button
        type="button"
        data-testid="git-status"
        class="git-icon"
        title="Atualizar status"
        aria-label="Atualizar status"
        :disabled="!trusted || busy"
        @click="((tab = 'stage'), action({ type: 'status' }))"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7" />
        </svg>
      </button>
      <button
        type="button"
        data-testid="git-fetch"
        class="git-icon"
        title="Fetch do upstream"
        aria-label="Fetch do upstream"
        :disabled="!trusted || busy"
        @click="emit('sync', 'fetch')"
      >
        <GitSyncFeedbackIcon
          v-if="syncFeedback?.kind === 'fetch'"
          :state="syncFeedback.state"
        />
        <svg v-else aria-hidden="true" viewBox="0 0 24 24">
          <path d="M12 3v11m-4-4 4 4 4-4M5 18h14M5 21h14" />
        </svg>
      </button>
      <button
        type="button"
        data-testid="git-pull"
        class="git-icon"
        title="Pull do upstream"
        aria-label="Pull do upstream"
        :disabled="!trusted || busy"
        @click="emit('sync', 'pull')"
      >
        <GitSyncFeedbackIcon
          v-if="syncFeedback?.kind === 'pull'"
          :state="syncFeedback.state"
        />
        <svg v-else aria-hidden="true" viewBox="0 0 24 24">
          <path d="M12 3v12m-5-5 5 5 5-5M5 20h14" />
        </svg>
      </button>
      <button
        type="button"
        data-testid="git-push"
        class="git-icon"
        title="Push para o upstream"
        aria-label="Push para o upstream"
        :disabled="!trusted || busy"
        @click="emit('sync', 'push')"
      >
        <GitSyncFeedbackIcon
          v-if="syncFeedback?.kind === 'push'"
          :state="syncFeedback.state"
        />
        <svg v-else aria-hidden="true" viewBox="0 0 24 24">
          <path d="M12 21V9m-5 5 5-5 5 5M5 4h14" />
        </svg>
      </button>
      <span class="git-toolbar-gap" aria-hidden="true" />
      <button
        type="button"
        data-testid="git-branches-open"
        class="git-icon"
        title="Branches e comparar commits"
        aria-label="Branches e comparar commits"
        :aria-expanded="branchesOpen"
        :disabled="!trusted || busy"
        @click="branchesOpen ? closeBranches() : openBranches()"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path
            d="M6 4v10m0 0a3 3 0 1 0 0 6 3 3 0 0 0 0-6Zm12-4a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm0 0c0 4-6 4-9.5 6.5"
          />
        </svg>
      </button>
      <button
        ref="historyButton"
        type="button"
        data-testid="git-history-open"
        class="git-icon"
        title="Histórico"
        aria-label="Histórico"
        :aria-pressed="center === 'history'"
        :disabled="!trusted || busy"
        @click="openHistory"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="M12 7v5l3 2M4 12a8 8 0 1 0 2.4-5.7M4 3v4h4" />
        </svg>
      </button>
      <button
        type="button"
        data-testid="git-conflicts-open"
        class="git-icon"
        title="Conflitos e recuperação"
        aria-label="Conflitos e recuperação"
        :aria-expanded="conflictsOpen"
        :disabled="!trusted || busy"
        @click="conflictsOpen ? (conflictsOpen = false) : openConflicts()"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path
            d="M12 9v4m0 3.5v.5M10.3 4 2.6 17.5A2 2 0 0 0 4.3 20.5h15.4a2 2 0 0 0 1.7-3L13.7 4a2 2 0 0 0-3.4 0Z"
          />
        </svg>
      </button>
      <span class="git-toolbar-gap" aria-hidden="true" />
      <button
        type="button"
        class="git-icon"
        title="Diff não selecionado"
        aria-label="Diff não selecionado"
        :disabled="!trusted || busy"
        @click="showDiff(false)"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="M9 4H5v16h4m6-16h4v16h-4M8.5 12h7" />
        </svg>
      </button>
      <button
        type="button"
        class="git-icon"
        title="Diff selecionado"
        aria-label="Diff selecionado"
        :disabled="!trusted || busy"
        @click="showDiff(true)"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="M9 4H5v16h4m6-16h4v16h-4M8.5 12h7M12 8.5v7" />
        </svg>
      </button>
      <button
        v-if="busy"
        type="button"
        class="git-icon"
        title="Cancelar operação Git"
        aria-label="Cancelar operação Git"
        :disabled="!operationId"
        @click="cancel"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="m7 7 10 10M17 7 7 17" />
        </svg>
      </button>
    </div>
    <p role="status" class="git-message">{{ message }}</p>
    <p v-if="trusted && !statusFresh" role="alert" class="git-note">
      O status exibido pode estar desatualizado. Atualize antes de decidir quais
      alterações selecionar.
    </p>
    <div class="git-tabs" role="tablist" aria-label="Seções do Git">
      <button
        v-for="[value, label] in [
          ['stage', 'Alterações'],
          ['center', centerLabels[center]],
          ['branches', 'Branches'],
        ] as const"
        :key="value"
        type="button"
        role="tab"
        :aria-selected="tab === value"
        @click="tab = value"
      >
        {{ label }}
      </button>
    </div>
    <div class="git-columns" :data-tab="tab">
      <aside class="git-column git-side">
        <GitBranchList
          :branches="branches"
          :loading="branchesLoading"
          :error="branchesError"
          :disabled="!trusted || busy"
          @pick="openBranches"
        />
      </aside>
      <div class="git-column git-center">
        <template v-if="center === 'comparison' && fileComparison && trusted">
          <p
            v-if="dirty.has(fileComparison.path)"
            class="git-entry-note"
            role="status"
          >
            Há edições não salvas no editor. A comparação usa versões do Git e
            do disco.
          </p>
          <GitFileComparison
            :key="fileComparison.key"
            :workspace-id="workspaceId"
            :path="fileComparison.path"
            :scope="fileComparison.scope"
            :on-cleanup-error="comparisonCleanupError"
            @close="fileComparison = undefined"
          />
        </template>
        <GitBranchComparison
          v-else-if="center === 'branches' && trusted"
          :key="`${workspaceId}:${pickedBranch ?? ''}`"
          :workspace-id="workspaceId"
          :initial-branch="pickedBranch"
          :on-cleanup-error="comparisonCleanupError"
          @close="closeBranches"
          @mutated="onBranchMutation"
          @loaded="branches = $event"
        />
        <GitConflictResolution
          v-else-if="center === 'conflicts' && trusted"
          :key="workspaceId"
          :workspace-id="workspaceId"
          :on-cleanup-error="comparisonCleanupError"
          @close="conflictsOpen = false"
          @mutated="onConflictMutation"
          @state-changed="onBranchMutation"
        />
        <section
          v-else-if="center === 'review' && trusted"
          aria-label="Revisão de commit"
        >
          <h3>Revisão do índice</h3>
          <p v-if="busy" role="status">Consultando o índice Git…</p>
          <template v-if="review">
            <p>
              {{ stagedEntries.length }}
              {{
                stagedEntries.length === 1
                  ? 'arquivo selecionado'
                  : 'arquivos selecionados'
              }}
              para o commit.
            </p>
            <p v-if="dirtyStaged.length" class="git-entry-note" role="status">
              Edições ainda em memória em
              {{ dirtyStaged.map((entry) => entry.path).join(', ') }} ficam fora
              do commit.
            </p>
            <pre class="git-diff" data-testid="git-review-diff">{{
              review.diff
            }}</pre>
          </template>
          <button type="button" :disabled="busy" @click="closeCommit">
            Fechar revisão
          </button>
        </section>
        <section v-else-if="center === 'diff' && diff" aria-label="Diff">
          <h3>
            {{ diff.staged ? 'Alterações no índice' : 'Alterações no disco' }}
          </h3>
          <pre v-if="diff.text" class="git-diff" data-testid="git-diff">{{
            diff.text
          }}</pre>
          <p v-else>Nenhuma diferença neste lado.</p>
          <button type="button" @click="diff = undefined">Fechar diff</button>
        </section>
        <GitHistory
          v-if="historyOpen && trusted"
          v-show="center === 'history'"
          :key="`${workspaceId}:${historyKey}`"
          :workspace-id="workspaceId"
          :on-cleanup-error="historyCleanupError"
          @close="closeHistory"
        />
        <p v-if="center === 'empty' && trusted" class="git-note">
          Abra o histórico ou escolha um arquivo para comparar.
        </p>
      </div>
      <div class="git-column git-stage">
        <section v-if="conflicts.length" aria-label="Conflitos Git">
          <h3>Conflitos ({{ conflicts.length }})</h3>
          <ul data-testid="git-conflicts" class="git-files">
            <li v-for="entry in conflicts" :key="`conflict:${entry.path}`">
              <span
                class="git-badge conflict"
                role="img"
                aria-label="Conflito"
                title="Conflito"
                >U</span
              >
              <code>{{ entry.path }}</code>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Inspecionar conflitos em ${entry.path}`"
                title="Inspecionar conflitos"
                :disabled="busy || !trusted"
                @click="openConflicts"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path
                    d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13Zm4.6-1.9L20 20"
                  />
                </svg>
              </button>
              <button
                v-if="!absent(entry)"
                type="button"
                class="git-icon"
                :aria-label="`Abrir ${entry.path} no editor`"
                title="Abrir no editor"
                :disabled="!trusted || !statusFresh"
                @click="openFile(entry)"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M14 4h6v6m0-6-9 9m7 1v6H4V6h6" />
                </svg>
              </button>
              <span v-else class="git-entry-note">Ausente no disco</span>
              <span v-if="dirty.has(entry.path)" class="git-entry-note"
                >Edições não salvas</span
              >
            </li>
          </ul>
          <p class="git-entry-note">
            Resolva os conflitos antes de selecionar para commit.
          </p>
        </section>
        <section aria-label="Alterações não selecionadas">
          <h3>
            <span>Não selecionadas ({{ unstagedEntries.length }})</span>
            <button
              type="button"
              class="git-icon"
              title="Selecionar todas para commit"
              aria-label="Selecionar todas para commit"
              :disabled="busy || !trusted || !statusFresh || !pending.length"
              @click="
                action({
                  type: 'stage',
                  paths: pending.slice(0, 1000).map((entry) => entry.path),
                })
              "
            >
              <svg aria-hidden="true" viewBox="0 0 24 24">
                <path d="M12 5v14M5 12h14" />
              </svg>
            </button>
          </h3>
          <p v-if="unstagedEntries.length === 0" class="git-empty">
            Nenhum arquivo pendente.
          </p>
          <ul data-testid="git-unstaged-files" class="git-files">
            <li
              v-for="entry in unstagedEntries"
              :key="`unstaged:${entry.path}`"
            >
              <span
                class="git-badge"
                :class="badge(entry.worktree)[1]"
                role="img"
                :aria-label="badge(entry.worktree)[0]"
                :title="badge(entry.worktree)[0]"
                >{{ entry.worktree }}</span
              >
              <code
                >{{ entry.path
                }}<span v-if="entry.originalPath" class="git-entry-note">
                  (antes: {{ entry.originalPath }})</span
                ></code
              >
              <button
                type="button"
                class="git-icon"
                :aria-label="`Selecionar ${entry.path} para commit`"
                title="Selecionar para commit"
                :disabled="busy || !trusted || !statusFresh"
                @click="action({ type: 'stage', paths: [entry.path] })"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M12 5v14M5 12h14" />
                </svg>
              </button>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Comparar ${entry.path} não selecionado`"
                title="Comparar não selecionado"
                :disabled="busy || !trusted || !statusFresh"
                :aria-pressed="
                  fileComparison?.path === entry.path &&
                  fileComparison.scope === 'unstaged'
                "
                @click="compareFile(entry.path, 'unstaged')"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M9 4H5v16h4m6-16h4v16h-4M12 3v18" />
                </svg>
              </button>
              <button
                v-if="!absent(entry)"
                type="button"
                class="git-icon"
                :aria-label="`Abrir ${entry.path} no editor`"
                title="Abrir no editor"
                :disabled="!trusted || !statusFresh"
                @click="openFile(entry)"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M14 4h6v6m0-6-9 9m7 1v6H4V6h6" />
                </svg>
              </button>
              <span v-else class="git-entry-note">Ausente no disco</span>
              <span v-if="dirty.has(entry.path)" class="git-entry-note"
                >Edições não salvas</span
              >
            </li>
          </ul>
        </section>
        <section aria-label="Arquivos não rastreados">
          <h3>Não rastreados ({{ untrackedEntries.length }})</h3>
          <ul data-testid="git-untracked-files" class="git-files">
            <li
              v-for="entry in untrackedEntries"
              :key="`untracked:${entry.path}`"
            >
              <span
                class="git-badge added"
                role="img"
                aria-label="Não rastreado"
                title="Não rastreado"
                >?</span
              >
              <code>{{ entry.path }}</code>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Selecionar ${entry.path} para commit`"
                title="Selecionar para commit"
                :disabled="busy || !trusted || !statusFresh"
                @click="action({ type: 'stage', paths: [entry.path] })"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M12 5v14M5 12h14" />
                </svg>
              </button>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Comparar ${entry.path} não selecionado`"
                title="Comparar não selecionado"
                :disabled="busy || !trusted || !statusFresh"
                :aria-pressed="
                  fileComparison?.path === entry.path &&
                  fileComparison.scope === 'unstaged'
                "
                @click="compareFile(entry.path, 'unstaged')"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M9 4H5v16h4m6-16h4v16h-4M12 3v18" />
                </svg>
              </button>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Abrir ${entry.path} no editor`"
                title="Abrir no editor"
                :disabled="!trusted || !statusFresh"
                @click="openFile(entry)"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M14 4h6v6m0-6-9 9m7 1v6H4V6h6" />
                </svg>
              </button>
              <span v-if="dirty.has(entry.path)" class="git-entry-note"
                >Edições não salvas</span
              >
            </li>
          </ul>
        </section>
        <section aria-label="Alterações selecionadas para commit">
          <h3>
            <span>Selecionadas para commit ({{ stagedEntries.length }})</span>
            <button
              type="button"
              class="git-icon"
              title="Retirar todas do commit"
              aria-label="Retirar todas do commit"
              :disabled="
                busy || !trusted || !statusFresh || !stagedEntries.length
              "
              @click="
                action({
                  type: 'unstage',
                  paths: stagedEntries
                    .slice(0, 1000)
                    .map((entry) => entry.path),
                })
              "
            >
              <svg aria-hidden="true" viewBox="0 0 24 24">
                <path d="M5 12h14" />
              </svg>
            </button>
          </h3>
          <p v-if="stagedEntries.length === 0" class="git-empty">
            Nenhum arquivo selecionado.
          </p>
          <ul data-testid="git-staged-files" class="git-files">
            <li v-for="entry in stagedEntries" :key="`staged:${entry.path}`">
              <span
                class="git-badge"
                :class="badge(entry.index)[1]"
                role="img"
                :aria-label="badge(entry.index)[0]"
                :title="badge(entry.index)[0]"
                >{{ entry.index }}</span
              >
              <code
                >{{ entry.path
                }}<span v-if="entry.originalPath" class="git-entry-note">
                  (antes: {{ entry.originalPath }})</span
                ></code
              >
              <button
                type="button"
                class="git-icon"
                :aria-label="`Retirar ${entry.path} do commit`"
                title="Retirar do commit"
                :disabled="busy || !trusted || !statusFresh"
                @click="action({ type: 'unstage', paths: [entry.path] })"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M5 12h14" />
                </svg>
              </button>
              <button
                type="button"
                class="git-icon"
                :aria-label="`Comparar ${entry.path} selecionado`"
                title="Comparar selecionado"
                :disabled="busy || !trusted || !statusFresh"
                :aria-pressed="
                  fileComparison?.path === entry.path &&
                  fileComparison.scope === 'staged'
                "
                @click="compareFile(entry.path, 'staged')"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M9 4H5v16h4m6-16h4v16h-4M12 3v18" />
                </svg>
              </button>
              <button
                v-if="!absent(entry)"
                type="button"
                class="git-icon"
                :aria-label="`Abrir ${entry.path} no editor`"
                title="Abrir no editor"
                :disabled="!trusted || !statusFresh"
                @click="openFile(entry)"
              >
                <svg aria-hidden="true" viewBox="0 0 24 24">
                  <path d="M14 4h6v6m0-6-9 9m7 1v6H4V6h6" />
                </svg>
              </button>
              <span v-else class="git-entry-note">Ausente no disco</span>
              <span v-if="dirty.has(entry.path)" class="git-entry-note"
                >Edições não salvas</span
              >
            </li>
          </ul>
        </section>
      </div>
      <!-- Own grid item: in a narrow panel it stays visible under Alterações and the centre tab. -->
      <div class="git-commit-area">
        <form
          v-if="trusted"
          class="git-commit"
          @submit.prevent="confirmCommit(false)"
        >
          <label>
            Mensagem de commit
            <textarea
              ref="commitInput"
              v-model="commitMessage"
              data-testid="git-message"
              :disabled="busy"
            />
          </label>
          <div class="git-commit-actions">
            <button
              type="button"
              data-testid="git-review-open"
              :aria-expanded="commitOpen"
              :disabled="busy"
              @click="(openCommit(), (tab = 'center'))"
            >
              Revisar commit
            </button>
            <button
              type="submit"
              class="primary-action"
              data-testid="git-commit"
              :disabled="!canCommit"
            >
              Commit de {{ stagedEntries.length }}
              {{ stagedEntries.length === 1 ? 'arquivo' : 'arquivos' }}
            </button>
            <button
              v-if="localRemote"
              type="button"
              :disabled="!canCommit"
              @click="confirmCommit(true)"
            >
              Criar commit e enviar
            </button>
          </div>
        </form>
        <details class="git-local-remote">
          <summary>Remoto bare local (demonstração)</summary>
          <button :disabled="busy || !trusted" @click="selectRemote">
            Selecionar remoto bare local…
          </button>
          <button
            :disabled="busy || !trusted || !localRemote"
            @click="action({ type: 'pull' })"
          >
            Pull local
          </button>
          <button
            :disabled="busy || !trusted || !localRemote"
            @click="action({ type: 'push' })"
          >
            Push local
          </button>
        </details>
      </div>
    </div>
  </section>
</template>
<style scoped>
.git-panel {
  display: flex;
  box-sizing: border-box;
  height: 100%;
  flex-direction: column;
  container-type: inline-size;
}
.git-toolbar {
  position: sticky;
  z-index: 1;
  top: 0;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 4px 8px;
  border-bottom: 1px solid #343e48;
  background: #1d2229;
}
.git-toolbar-gap {
  width: 1px;
  height: 18px;
  margin: 0 6px;
  background: #343e48;
}
.git-icon {
  display: inline-grid;
  flex: none;
  width: 28px;
  height: 26px;
  place-items: center;
  padding: 0;
  border: 1px solid transparent;
  border-radius: 5px;
  background: transparent;
  color: #c9d5dd;
}
.git-icon:hover:not(:disabled),
.git-icon[aria-pressed='true'],
.git-icon[aria-expanded='true'] {
  border-color: #38444f;
  background: #252c34;
  color: #b8eae0;
}
.git-icon svg {
  width: 17px;
  height: 17px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
  stroke-linejoin: round;
}
.git-message:empty {
  display: none;
}
.git-message,
.git-note {
  margin: 6px 10px;
}
.git-tabs {
  display: none;
  gap: 4px;
  padding: 4px 8px;
  border-bottom: 1px solid #343e48;
}
.git-tabs [aria-selected='true'] {
  border-color: #559486;
  color: #b8eae0;
}
.git-columns {
  display: grid;
  flex: 1;
  min-height: 0;
  grid-template-columns: minmax(170px, 220px) minmax(0, 1fr) minmax(
      280px,
      360px
    );
  grid-template-rows: minmax(0, 1fr) auto;
}
.git-side,
.git-center {
  grid-row: 1 / span 2;
}
.git-stage,
.git-commit-area {
  grid-column: 3;
}
.git-commit-area {
  padding: 0 10px 8px;
  border-inline-start: 1px solid #343e48;
}
.git-column {
  min-width: 0;
  min-height: 0;
  overflow: auto;
  padding: 8px 10px;
}
.git-side {
  border-inline-end: 1px solid #343e48;
}
.git-stage {
  display: flex;
  flex-direction: column;
  gap: 4px;
  border-inline-start: 1px solid #343e48;
}
.git-stage h3,
.git-center h3 {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin: 6px 0 4px;
  color: #a5b3be;
  font-size: 12px;
  font-weight: 650;
}
.git-files {
  margin: 0;
  padding: 0;
  list-style: none;
}
.git-files li {
  display: flex;
  align-items: center;
  gap: 4px;
  min-height: 26px;
}
.git-files code {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: 12px;
}
.git-badge {
  display: inline-grid;
  flex: none;
  width: 16px;
  height: 16px;
  place-items: center;
  border-radius: 3px;
  color: #11161b;
  font:
    700 10px/1 ui-monospace,
    monospace;
}
.git-badge.modified {
  background: #e2c08d;
}
.git-badge.added {
  background: #73c991;
}
.git-badge.deleted {
  background: #f48771;
}
.git-badge.renamed {
  background: #75beff;
}
.git-badge.conflict {
  background: #ff9e64;
}
.git-empty {
  margin: 0 0 4px;
  color: #a5b3be;
}
.git-commit {
  padding-top: 8px;
  border-top: 1px solid #343e48;
}
/* The workbench lays pane forms out in a row; the message spans the column. */
.git-commit label {
  flex: 1 1 100%;
}
.git-commit textarea {
  display: block;
  box-sizing: border-box;
  width: 100%;
  min-height: 70px;
  margin-top: 4px;
}
.git-commit-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 6px;
}
.git-local-remote {
  margin-top: 8px;
  color: #a5b3be;
}
.git-local-remote button {
  margin: 4px 4px 0 0;
}
.git-diff {
  max-height: 60vh;
  overflow: auto;
  white-space: pre;
  padding: 1rem;
  background: #161b22;
  color: #e6edf3;
}
.git-entry-note {
  color: #e1bc87;
  font-size: 0.85em;
}
@container (max-width: 880px) {
  .git-tabs {
    display: flex;
  }
  .git-columns {
    grid-template-columns: minmax(0, 1fr);
  }
  .git-side,
  .git-center,
  .git-stage {
    grid-row: 1;
    grid-column: 1;
  }
  .git-commit-area {
    grid-column: 1;
  }
  .git-side,
  .git-stage,
  .git-commit-area {
    border: 0;
  }
  .git-columns[data-tab='branches'] .git-commit-area {
    display: none;
  }
  .git-columns:not([data-tab='branches']) .git-side,
  .git-columns:not([data-tab='center']) .git-center,
  .git-columns:not([data-tab='stage']) .git-stage {
    display: none;
  }
}
</style>
