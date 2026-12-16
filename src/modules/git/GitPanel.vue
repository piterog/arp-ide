<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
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
const props = defineProps<{
  workspaceId: string
  trusted: boolean
  dirtyPaths?: string[]
}>()
const emit = defineEmits<{ open: [target: OpenTarget] }>()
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
const dirty = computed(() => new Set(props.dirtyPaths))
const dirtyStaged = computed(() =>
  stagedEntries.value.filter((entry) => dirty.value.has(entry.path)),
)
const message = ref('')
const commitMessage = ref('')
const commitOpen = ref(false)
const commitInput = ref<globalThis.HTMLTextAreaElement>()
const review = ref<{ diff: string; staged: string }>()
const busy = ref(false)
const localRemote = ref(false)
const operationId = ref<string>()
let operationWorkspace: string | undefined
let interrupt: (() => void) | undefined
const historyOpen = ref(false)
const branchesOpen = ref(false)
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
  historyOpen.value = false
  branchesOpen.value = false
  conflictsOpen.value = false
  closeCommit()
  fileComparison.value = { path, scope, key: ++nextComparisonKey }
}
function openHistory() {
  if (!props.trusted || busy.value || disposed) return
  fileComparison.value = undefined
  closeCommit()
  branchesOpen.value = false
  conflictsOpen.value = false
  historyOpen.value = true
}
function openBranches() {
  if (!props.trusted || busy.value || disposed) return
  fileComparison.value = undefined
  closeCommit()
  historyOpen.value = false
  conflictsOpen.value = false
  branchesOpen.value = true
}
function openConflicts() {
  if (!props.trusted || busy.value || disposed) return
  historyOpen.value = false
  branchesOpen.value = false
  fileComparison.value = undefined
  closeCommit()
  conflictsOpen.value = true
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
  fileComparison.value = undefined
  review.value = undefined
  if (request.type !== 'diff') diff.value = undefined
  if (request.type === 'pull') historyOpen.value = false
  const epoch = generation
  busy.value = true
  message.value = ''
  try {
    const response = await perform(request)
    if (disposed || generation !== epoch) return
    apply(response, request)
    if (request.type !== 'status' && request.type !== 'diff') {
      statusFresh.value = false
      const status = await perform({ type: 'status' })
      if (disposed || generation !== epoch) return
      apply(status)
    }
  } catch (error) {
    if (!disposed && generation === epoch) {
      if (
        request.type === 'status' ||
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
    busy.value = false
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

async function openCommit() {
  if (!props.trusted || busy.value || disposed) return
  const epoch = generation
  review.value = undefined
  fileComparison.value = undefined
  historyOpen.value = false
  branchesOpen.value = false
  conflictsOpen.value = false
  commitOpen.value = true
  busy.value = true
  statusFresh.value = false
  message.value = ''
  try {
    review.value = await readReview(epoch)
  } catch (error) {
    if (epoch === generation && !disposed) message.value = failure(error)
  } finally {
    busy.value = false
  }
  await nextTick()
  commitInput.value?.focus()
}
defineExpose({ openCommit })

async function confirmCommit(push: boolean) {
  const reviewed = review.value
  if (!canCommit.value || !reviewed || (push && !localRemote.value)) return
  const commit = { type: 'commit', message: commitMessage.value, push } as const
  const epoch = generation
  review.value = undefined
  statusFresh.value = false
  busy.value = true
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
    busy.value = false
  }
}
function onBranchMutation() {
  statusFresh.value = false
  diff.value = undefined
  review.value = undefined
  fileComparison.value = undefined
  historyOpen.value = false
  void action({ type: 'status' })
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
  busy.value = true
  try {
    await invoke('git_remote_select', { workspaceId: props.workspaceId })
    localRemote.value = true
    message.value = 'Remoto local selecionado.'
  } catch (error) {
    message.value = failure(error)
  } finally {
    busy.value = false
  }
}
function reset() {
  generation++
  localRemote.value = false
  entries.value = []
  statusFresh.value = false
  diff.value = undefined
  fileComparison.value = undefined
  historyOpen.value = false
  branchesOpen.value = false
  conflictsOpen.value = false
  commitOpen.value = false
  commitMessage.value = ''
  review.value = undefined
  message.value = ''
  void cancel()
}
watch(
  () => props.trusted,
  (trusted) => {
    if (!trusted) reset()
  },
)
watch(() => props.workspaceId, reset)
onBeforeUnmount(() => {
  disposed = true
  generation++
  void cancel()
})
</script>
<template>
  <section aria-label="Git">
    <p v-if="!trusted">Marque o workspace como confiável para usar Git.</p>
    <button
      type="button"
      data-testid="git-review-open"
      :aria-expanded="commitOpen"
      :disabled="!trusted || busy"
      @click="openCommit"
    >
      Revisar commit
    </button>
    <button
      data-testid="git-status"
      :disabled="!trusted || busy"
      @click="action({ type: 'status' })"
    >
      Atualizar status
    </button>
    <button
      ref="historyButton"
      type="button"
      data-testid="git-history-open"
      :aria-expanded="historyOpen"
      :disabled="!trusted || busy"
      @click="historyOpen ? closeHistory() : openHistory()"
    >
      Histórico
    </button>
    <button
      type="button"
      data-testid="git-branches-open"
      :aria-expanded="branchesOpen"
      :disabled="!trusted || busy"
      @click="branchesOpen ? (branchesOpen = false) : openBranches()"
    >
      Branches e comparar commits
    </button>
    <button
      type="button"
      data-testid="git-conflicts-open"
      :aria-expanded="conflictsOpen"
      :disabled="!trusted || busy"
      @click="conflictsOpen ? (conflictsOpen = false) : openConflicts()"
    >
      Conflitos e recuperação
    </button>
    <button
      :disabled="!trusted || busy"
      @click="action({ type: 'diff', staged: false })"
    >
      Diff não selecionado
    </button>
    <button
      :disabled="!trusted || busy"
      @click="action({ type: 'diff', staged: true })"
    >
      Diff selecionado
    </button>
    <button v-if="busy" :disabled="!operationId" @click="cancel">
      Cancelar operação Git
    </button>
    <p role="status">{{ message }}</p>
    <GitHistory
      v-if="historyOpen && trusted"
      :key="workspaceId"
      :workspace-id="workspaceId"
      :on-cleanup-error="historyCleanupError"
      @close="closeHistory"
    />
    <GitBranchComparison
      v-if="branchesOpen && trusted"
      :key="workspaceId"
      :workspace-id="workspaceId"
      :on-cleanup-error="comparisonCleanupError"
      @close="branchesOpen = false"
      @mutated="onBranchMutation"
    />
    <GitConflictResolution
      v-if="conflictsOpen && trusted"
      :key="workspaceId"
      :workspace-id="workspaceId"
      :on-cleanup-error="comparisonCleanupError"
      @close="conflictsOpen = false"
      @mutated="onConflictMutation"
      @state-changed="onBranchMutation"
    />
    <p v-if="trusted && !statusFresh" role="alert">
      O status exibido pode estar desatualizado. Atualize antes de decidir quais
      alterações selecionar.
    </p>
    <section aria-label="Alterações selecionadas para commit">
      <h3>Selecionadas para commit ({{ stagedEntries.length }})</h3>
      <p v-if="stagedEntries.length === 0">Nenhum arquivo selecionado.</p>
      <ul data-testid="git-staged-files">
        <li v-for="entry in stagedEntries" :key="`staged:${entry.path}`">
          <code>{{ entry.index }}{{ entry.worktree }} {{ entry.path }}</code>
          <span v-if="entry.originalPath">
            (antes: {{ entry.originalPath }})</span
          >
          <button
            :disabled="busy || !trusted || !statusFresh"
            @click="action({ type: 'unstage', paths: [entry.path] })"
          >
            Retirar do commit
          </button>
          <button
            type="button"
            :disabled="busy || !trusted || !statusFresh"
            :aria-pressed="
              fileComparison?.path === entry.path &&
              fileComparison.scope === 'staged'
            "
            @click="compareFile(entry.path, 'staged')"
          >
            Comparar selecionado
          </button>
          <button
            v-if="!absent(entry)"
            type="button"
            :disabled="!trusted || !statusFresh"
            :aria-label="`Abrir ${entry.path} no editor`"
            @click="openFile(entry)"
          >
            Abrir no editor
          </button>
          <span v-else class="git-entry-note">Ausente no disco</span>
          <span v-if="dirty.has(entry.path)" class="git-entry-note"
            >Edições não salvas</span
          >
        </li>
      </ul>
    </section>
    <section aria-label="Alterações não selecionadas">
      <h3>Não selecionadas ({{ unstagedEntries.length }})</h3>
      <p v-if="unstagedEntries.length === 0">Nenhum arquivo pendente.</p>
      <ul data-testid="git-unstaged-files">
        <li v-for="entry in unstagedEntries" :key="`unstaged:${entry.path}`">
          <code>{{ entry.index }}{{ entry.worktree }} {{ entry.path }}</code>
          <span v-if="entry.originalPath">
            (antes: {{ entry.originalPath }})</span
          >
          <button
            :disabled="busy || !trusted || !statusFresh"
            @click="action({ type: 'stage', paths: [entry.path] })"
          >
            Selecionar para commit
          </button>
          <button
            type="button"
            :disabled="busy || !trusted || !statusFresh"
            :aria-pressed="
              fileComparison?.path === entry.path &&
              fileComparison.scope === 'unstaged'
            "
            @click="compareFile(entry.path, 'unstaged')"
          >
            Comparar não selecionado
          </button>
          <button
            v-if="!absent(entry)"
            type="button"
            :disabled="!trusted || !statusFresh"
            :aria-label="`Abrir ${entry.path} no editor`"
            @click="openFile(entry)"
          >
            Abrir no editor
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
      <ul data-testid="git-untracked-files">
        <li v-for="entry in untrackedEntries" :key="`untracked:${entry.path}`">
          <code>{{ entry.path }}</code>
          <button
            :disabled="busy || !trusted || !statusFresh"
            @click="action({ type: 'stage', paths: [entry.path] })"
          >
            Selecionar para commit
          </button>
          <button
            type="button"
            :disabled="busy || !trusted || !statusFresh"
            :aria-pressed="
              fileComparison?.path === entry.path &&
              fileComparison.scope === 'unstaged'
            "
            @click="compareFile(entry.path, 'unstaged')"
          >
            Comparar não selecionado
          </button>
          <button
            type="button"
            :disabled="!trusted || !statusFresh"
            :aria-label="`Abrir ${entry.path} no editor`"
            @click="openFile(entry)"
          >
            Abrir no editor
          </button>
          <span v-if="dirty.has(entry.path)" class="git-entry-note"
            >Edições não salvas</span
          >
        </li>
      </ul>
    </section>
    <section v-if="conflicts.length" aria-label="Conflitos Git">
      <h3>Conflitos ({{ conflicts.length }})</h3>
      <ul data-testid="git-conflicts">
        <li v-for="entry in conflicts" :key="`conflict:${entry.path}`">
          <code>{{ entry.index }}{{ entry.worktree }} {{ entry.path }}</code>
          <span
            >Resolva o conflito no arquivo antes de selecionar para
            commit.</span
          >
          <button
            type="button"
            :disabled="busy || !trusted"
            @click="openConflicts"
          >
            Inspecionar conflitos
          </button>
          <button
            v-if="!absent(entry)"
            type="button"
            :disabled="!trusted || !statusFresh"
            :aria-label="`Abrir ${entry.path} no editor`"
            @click="openFile(entry)"
          >
            Abrir no editor
          </button>
          <span v-else class="git-entry-note">Ausente no disco</span>
          <span v-if="dirty.has(entry.path)" class="git-entry-note"
            >Edições não salvas</span
          >
        </li>
      </ul>
    </section>
    <template v-if="fileComparison && trusted">
      <p
        v-if="dirty.has(fileComparison.path)"
        class="git-entry-note"
        role="status"
      >
        Há edições não salvas no editor. A comparação usa versões do Git e do
        disco.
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
    <template v-if="diff">
      <h3>
        {{ diff.staged ? 'Alterações no índice' : 'Alterações no disco' }}
      </h3>
      <pre v-if="diff.text" class="git-diff" data-testid="git-diff">{{
        diff.text
      }}</pre>
      <p v-else>Nenhuma diferença neste lado.</p>
    </template>
    <section v-if="commitOpen && trusted" aria-label="Revisão de commit">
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
          {{ dirtyStaged.map((entry) => entry.path).join(', ') }} ficam fora do
          commit.
        </p>
        <pre class="git-diff" data-testid="git-review-diff">{{
          review.diff
        }}</pre>
      </template>
      <button type="button" :disabled="busy" @click="closeCommit">
        Fechar revisão
      </button>
      <form @submit.prevent="confirmCommit(false)">
        <label>
          Mensagem de commit
          <textarea
            ref="commitInput"
            v-model="commitMessage"
            data-testid="git-message"
            :disabled="busy"
          />
        </label>
        <button type="submit" data-testid="git-commit" :disabled="!canCommit">
          Criar commit local
        </button>
        <button
          type="button"
          :disabled="!canCommit || !localRemote"
          @click="confirmCommit(true)"
        >
          Criar commit e enviar
        </button>
      </form>
    </section>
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
  </section>
</template>
<style scoped>
.git-diff {
  max-height: 350px;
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
textarea {
  display: block;
  width: min(100%, 600px);
  min-height: 70px;
}
</style>
