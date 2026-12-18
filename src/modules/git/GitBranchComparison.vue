<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import type {
  GitBranch,
  GitBranchComparisonPage,
  GitCommitFile,
  GitCommitFileComparison,
  GitEvent,
  GitRequest,
  GitResponse,
  Operation,
} from '../../shared/contracts/poc'

const props = defineProps<{
  workspaceId: string
  onCleanupError: (message: string) => void
  /** Branch picked in the side list: preselected as the destination. */
  initialBranch?: string
}>()
const emit = defineEmits<{
  close: []
  mutated: []
  loaded: [branches: readonly GitBranch[]]
}>()
const branches = ref<readonly GitBranch[]>([])
const session = ref<string>()
const leftBranchId = ref('')
const rightBranchId = ref('')
const comparison = ref<GitBranchComparisonPage>()
const files = ref<GitCommitFile[]>([])
const nextCursor = ref<string | null>(null)
const fileComparison = ref<GitCommitFileComparison>()
const branchName = ref('')
const createBaseBranchId = ref('')
const pendingMutation =
  ref<Extract<GitResponse, { type: 'branchMutationPreview' }>>()
const mutationMessage = ref('')
const editor = ref<HTMLElement>()
const view = ref<{ dispose(): void }>()
const loadingBranches = ref(true)
const loading = ref(false)
const error = ref('')
let operationId: string | undefined
let disposed = false
let timeout: ReturnType<typeof globalThis.setTimeout> | undefined
let generation = 0

function errorText(cause: unknown) {
  if (
    cause &&
    typeof cause === 'object' &&
    'message' in cause &&
    typeof cause.message === 'string'
  )
    return cause.message
  return 'Não foi possível consultar branches e commits locais.'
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
  } catch (cause) {
    if (disposed) props.onCleanupError(errorText(cause))
    else error.value = errorText(cause)
  }
}

async function perform(request: GitRequest): Promise<GitResponse> {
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
  if (disposed) await cancel()
  const event = await Promise.race([
    result,
    new Promise<never>((_resolve, reject) => {
      timeout = globalThis.setTimeout(
        () =>
          reject(
            new Error('Resultado Git indisponível; atualize a comparação.'),
          ),
        70000,
      )
    }),
  ])
  globalThis.clearTimeout(timeout)
  if (disposed) throw new Error('A comparação foi fechada.')
  if (event.operationId !== operation.id)
    throw new Error('Resposta Git de outra operação foi descartada.')
  operationId = undefined
  if (event.reply.type === 'error') throw event.reply.data
  return event.reply.data
}

async function loadBranches() {
  const epoch = ++generation
  loadingBranches.value = true
  error.value = ''
  // A failed reload must not leave branches or a token that no longer match the repository.
  session.value = undefined
  branches.value = []
  comparison.value = undefined
  files.value = []
  fileComparison.value = undefined
  pendingMutation.value = undefined
  view.value?.dispose()
  view.value = undefined
  try {
    const response = await perform({ type: 'localBranches' })
    if (disposed || epoch !== generation) return
    if (response.type !== 'localBranches')
      throw new Error('Resposta incompatível ao listar branches.')
    session.value = response.session
    branches.value = response.branches
    const picked = response.branches.find(
      (branch) => branch.name === props.initialBranch,
    )
    const head = response.branches.find((branch) => branch.isHead)
    leftBranchId.value =
      (picked ? head?.id : undefined) ?? response.branches[0]?.id ?? ''
    rightBranchId.value = picked?.id ?? response.branches[1]?.id ?? ''
    emit('loaded', response.branches)
    createBaseBranchId.value =
      response.branches.find((branch) => branch.isHead)?.id ??
      response.branches[0]?.id ??
      ''
  } catch (cause) {
    if (!disposed && epoch === generation) error.value = errorText(cause)
  } finally {
    if (!disposed && epoch === generation) loadingBranches.value = false
  }
}

async function prepareBranchMutation(request: GitRequest) {
  if (!session.value || loading.value) return
  const epoch = ++generation
  loading.value = true
  error.value = ''
  mutationMessage.value = ''
  pendingMutation.value = undefined
  try {
    const response = await perform(request)
    if (disposed || epoch !== generation) return
    if (response.type !== 'branchMutationPreview')
      throw new Error('Resposta incompatível ao preparar a operação de branch.')
    pendingMutation.value = response
  } catch (cause) {
    if (!disposed && epoch === generation) error.value = errorText(cause)
  } finally {
    if (!disposed && epoch === generation) loading.value = false
  }
}

function previewCreateBranch() {
  if (!session.value || !createBaseBranchId.value) return
  void prepareBranchMutation({
    type: 'previewBranchCreate',
    session: session.value,
    name: branchName.value,
    baseBranchId: createBaseBranchId.value,
  })
}

function previewSwitchBranch() {
  if (!session.value || !rightBranchId.value) return
  void prepareBranchMutation({
    type: 'previewBranchSwitch',
    session: session.value,
    targetBranchId: rightBranchId.value,
  })
}

async function confirmBranchMutation() {
  if (!session.value || !pendingMutation.value || loading.value) return
  const epoch = ++generation
  const pending = pendingMutation.value
  loading.value = true
  error.value = ''
  mutationMessage.value = ''
  try {
    const response = await perform({
      type: 'confirmBranchMutation',
      session: session.value,
      confirmationId: pending.confirmationId,
    })
    if (disposed || epoch !== generation) return
    if (
      response.type !== 'branchMutationResult' ||
      response.kind !== pending.kind ||
      response.branchName !== pending.branchName
    )
      throw new Error('Resposta incompatível ao concluir a operação de branch.')
    pendingMutation.value = undefined
    branchName.value = ''
    mutationMessage.value =
      response.kind === 'create'
        ? `Branch ${response.branchName} criada sem trocar a branch atual.`
        : `Branch atualizada para ${response.branchName}.`
    emit('mutated')
    await loadBranches()
    if (disposed || epoch !== generation) return
  } catch (cause) {
    if (!disposed && epoch === generation) {
      error.value = errorText(cause)
      if (
        cause &&
        typeof cause === 'object' &&
        'mayHaveChanged' in cause &&
        cause.mayHaveChanged === true
      ) {
        emit('mutated')
        await loadBranches()
      }
    }
  } finally {
    if (!disposed) loading.value = false
  }
}

async function compareBranches() {
  if (!session.value || !leftBranchId.value || !rightBranchId.value) return
  if (leftBranchId.value === rightBranchId.value) {
    error.value = 'Escolha duas branches diferentes.'
    return
  }
  const epoch = ++generation
  loading.value = true
  error.value = ''
  comparison.value = undefined
  files.value = []
  fileComparison.value = undefined
  view.value?.dispose()
  view.value = undefined
  try {
    const response = await perform({
      type: 'compareBranches',
      session: session.value,
      leftBranchId: leftBranchId.value,
      rightBranchId: rightBranchId.value,
    })
    if (disposed || epoch !== generation) return
    if (response.type !== 'branchComparison')
      throw new Error('Resposta incompatível ao comparar branches.')
    comparison.value = response
    files.value = [...response.files]
    nextCursor.value = response.nextCursor
  } catch (cause) {
    if (!disposed && epoch === generation) error.value = errorText(cause)
  } finally {
    if (!disposed && epoch === generation) loading.value = false
  }
}

async function loadMore() {
  if (!session.value || !comparison.value || !nextCursor.value || loading.value)
    return
  const epoch = generation
  const cursor = nextCursor.value
  loading.value = true
  error.value = ''
  try {
    const response = await perform({
      type: 'compareBranchesNext',
      session: session.value,
      comparisonId: comparison.value.comparisonId,
      cursor,
    })
    if (disposed || epoch !== generation) return
    if (
      response.type !== 'branchComparison' ||
      response.comparisonId !== comparison.value.comparisonId
    )
      throw new Error('Resposta incompatível ao paginar a comparação.')
    files.value = [...files.value, ...response.files]
    nextCursor.value = response.nextCursor
  } catch (cause) {
    if (!disposed && epoch === generation) error.value = errorText(cause)
  } finally {
    if (!disposed && epoch === generation) loading.value = false
  }
}

async function compareFile(file: GitCommitFile) {
  if (!session.value || !comparison.value || loading.value) return
  const epoch = generation
  loading.value = true
  error.value = ''
  fileComparison.value = undefined
  view.value?.dispose()
  view.value = undefined
  try {
    const response = await perform({
      type: 'compareBranchFile',
      session: session.value,
      comparisonId: comparison.value.comparisonId,
      fileId: file.id,
    })
    if (disposed || epoch !== generation) return
    if (
      response.type !== 'commitFileComparison' ||
      response.path !== file.path ||
      response.originalPath !== file.originalPath
    )
      throw new Error('Resposta incompatível para o arquivo selecionado.')
    fileComparison.value = response
    await nextTick()
    if (disposed || !editor.value) return
    const { createReadOnlyComparison } = await import('../editor/monaco')
    if (disposed || !editor.value) return
    view.value = createReadOnlyComparison(
      editor.value,
      response.left.text ?? '',
      response.right.text ?? '',
    )
  } catch (cause) {
    if (!disposed && epoch === generation) error.value = errorText(cause)
  } finally {
    if (!disposed && epoch === generation) loading.value = false
  }
}

function close() {
  emit('close')
}

onBeforeUnmount(() => {
  disposed = true
  generation++
  globalThis.clearTimeout(timeout)
  view.value?.dispose()
  void cancel()
})

void loadBranches()
</script>

<template>
  <section
    aria-label="Branches e comparação de commits"
    data-testid="git-branch-comparison"
  >
    <h3>Branches locais e comparação de commits</h3>
    <button type="button" :disabled="loading" @click="close">
      Fechar branches
    </button>
    <button
      type="button"
      :disabled="loadingBranches || loading"
      @click="loadBranches"
    >
      Atualizar branches
    </button>
    <p v-if="loadingBranches" role="status">Carregando branches locais…</p>
    <p v-if="session && branches.length === 0">
      Nenhuma branch local disponível.
    </p>
    <div v-if="branches.length >= 2" class="branch-pickers">
      <label>
        Commit base (branch)
        <select
          v-model="leftBranchId"
          data-testid="git-branch-left"
          :disabled="loading"
        >
          <option
            v-for="branch in branches"
            :key="branch.id"
            :value="branch.id"
          >
            {{ branch.name }}
          </option>
        </select>
      </label>
      <label>
        Commit destino (branch)
        <select
          v-model="rightBranchId"
          data-testid="git-branch-right"
          :disabled="loading"
        >
          <option
            v-for="branch in branches"
            :key="branch.id"
            :value="branch.id"
          >
            {{ branch.name }}
          </option>
        </select>
      </label>
      <button
        type="button"
        data-testid="git-branch-compare"
        :disabled="loading || leftBranchId === rightBranchId"
        @click="compareBranches"
      >
        Comparar commits das branches
      </button>
    </div>
    <p v-else-if="branches.length === 1">
      Só há uma branch local disponível para comparar.
    </p>
    <fieldset class="branch-actions" :disabled="loading || !session">
      <legend>Ações locais de branch</legend>
      <label>
        Nome da nova branch
        <input
          v-model="branchName"
          data-testid="git-branch-create-name"
          maxlength="128"
          autocomplete="off"
        />
      </label>
      <label>
        Criar a partir de
        <select
          v-model="createBaseBranchId"
          data-testid="git-branch-create-base"
        >
          <option
            v-for="branch in branches"
            :key="branch.id"
            :value="branch.id"
          >
            {{ branch.name }}{{ branch.isHead ? ' (atual)' : '' }}
          </option>
        </select>
      </label>
      <button
        type="button"
        data-testid="git-branch-create-preview"
        :disabled="!branchName.trim() || !createBaseBranchId"
        @click="previewCreateBranch"
      >
        Revisar criação
      </button>
      <button
        v-if="branches.length"
        type="button"
        data-testid="git-branch-switch-preview"
        :disabled="!rightBranchId"
        @click="previewSwitchBranch"
      >
        Revisar troca para a branch destino
      </button>
    </fieldset>
    <section
      v-if="pendingMutation"
      aria-label="Confirmação da operação de branch"
      data-testid="git-branch-mutation-confirmation"
      class="branch-confirmation"
    >
      <h4>Confirme a operação de branch</h4>
      <p v-if="pendingMutation.kind === 'create'">
        Criar <code>{{ pendingMutation.branchName }}</code> a partir de
        <code>{{ pendingMutation.baseBranch }}</code>. A branch atual
        <code>{{ pendingMutation.currentBranch ?? 'HEAD destacado' }}</code>
        e o worktree não serão trocados. Alterações existentes no worktree:
        {{ pendingMutation.worktreeChangeCount }}.
      </p>
      <p v-else>
        Trocar de
        <code>{{ pendingMutation.currentBranch ?? 'HEAD destacado' }}</code>
        para <code>{{ pendingMutation.branchName }}</code>. A troca só prossegue
        com worktree limpo; nenhum stash ou descarte será feito.
      </p>
      <button
        type="button"
        data-testid="git-branch-mutation-confirm"
        :disabled="loading"
        @click="confirmBranchMutation"
      >
        {{
          pendingMutation.kind === 'create'
            ? 'Confirmar criação'
            : 'Confirmar troca'
        }}
      </button>
      <button
        type="button"
        :disabled="loading"
        @click="pendingMutation = undefined"
      >
        Cancelar
      </button>
    </section>
    <p v-if="mutationMessage" role="status">{{ mutationMessage }}</p>
    <p v-if="error" role="alert">{{ error }}</p>
    <p v-if="loading" role="status">Carregando comparação somente leitura…</p>
    <template v-if="comparison">
      <h4>{{ comparison.leftBranch }} → {{ comparison.rightBranch }}</h4>
      <p v-if="files.length === 0">As branches têm o mesmo conteúdo.</p>
      <ul data-testid="git-commit-files">
        <li v-for="file in files" :key="file.id">
          <code>{{ file.status }} {{ file.path }}</code>
          <span v-if="file.originalPath">
            (antes: {{ file.originalPath }})</span
          >
          <button type="button" :disabled="loading" @click="compareFile(file)">
            Comparar arquivo
          </button>
        </li>
      </ul>
      <button
        v-if="nextCursor"
        type="button"
        data-testid="git-branch-next"
        :disabled="loading"
        @click="loadMore"
      >
        Mais arquivos
      </button>
    </template>
    <template v-if="fileComparison">
      <h4>
        {{ fileComparison.originalPath ?? fileComparison.path }} →
        {{ fileComparison.path }}
      </h4>
      <p>
        Comparação de commits somente leitura; diferenças de EOL podem ser
        normalizadas.
      </p>
      <div
        ref="editor"
        class="comparison-host"
        data-testid="git-branch-file-editor"
      />
    </template>
  </section>
</template>

<style scoped>
.branch-pickers {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  align-items: end;
}
.branch-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  align-items: end;
  margin-block: 1rem;
}
.branch-actions label {
  display: grid;
  gap: 0.25rem;
}
.branch-confirmation {
  border: 1px solid currentColor;
  padding: 0.75rem;
  margin-block: 1rem;
}
.branch-pickers label {
  display: grid;
  gap: 0.25rem;
}
.comparison-host {
  height: 360px;
  min-width: 0;
  border: 1px solid #777;
}
</style>
