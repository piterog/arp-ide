<script setup lang="ts">
import {
  computed,
  defineAsyncComponent,
  nextTick,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowRef,
  watch,
} from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { resetLanguageSession } from './modules/language/session'
import manifest from '../fixtures/manifest.json'
import {
  isAppError,
  isAnalysis,
  type SearchMatch,
  type Workspace,
  type WorkspaceTarget,
} from './shared/contracts/poc'
import type {
  Entry,
  OpenTarget,
  TabState,
  ToolPanel,
} from './shared/contracts/workbench'
import WorkbenchLayout from './layouts/WorkbenchLayout.vue'
import WorkbenchMenu from './layouts/WorkbenchMenu.vue'
import AnalysisTarget from './modules/workspace/AnalysisTarget.vue'
import GitStatusBar from './modules/git/GitStatusBar.vue'
import type { GitSyncFeedback } from './modules/git/syncFeedback'
import AboutDialog from './layouts/AboutDialog.vue'
import {
  canFocusMenu,
  createCommandRegistry,
  ignoreShortcut,
} from './shared/commands/registry'
import type { EditAction, EditorSelection } from './modules/editor/monaco'
import EditorWorkspace from './modules/editor/EditorWorkspace.vue'
import ExplorerPanel from './modules/explorer/ExplorerPanel.vue'
import { listChildren, createEntry } from './modules/explorer/client'
import { findWorkspaceFiles } from './modules/search/findFiles'
import { privateSession, sessionMetadata } from './modules/workspace/session'
import EditorSettings from './modules/settings/EditorSettings.vue'
import AiSettings from './modules/settings/AiSettings.vue'
import TrustDialog from './modules/workspace/TrustDialog.vue'
import {
  defaultEditorSettings,
  validatedSettings,
  type EditorSettings as Preferences,
} from './modules/settings/editor'
import './workbench.css'

const CommitPanel = defineAsyncComponent(
  () => import('./modules/ai/CommitPanel.vue'),
)
const SearchPanel = defineAsyncComponent(
  () => import('./modules/search/SearchPanel.vue'),
)
const GitPanel = defineAsyncComponent(
  () => import('./modules/git/GitPanel.vue'),
)
const TerminalPanel = defineAsyncComponent(
  () => import('./modules/terminal/TerminalPanel.vue'),
)
const FileComparison = defineAsyncComponent(
  () => import('./modules/editor/FileComparison.vue'),
)
const QuickOpen = defineAsyncComponent(
  () => import('./modules/search/QuickOpen.vue'),
)
const targets: readonly WorkspaceTarget[] = manifest.targets.map((target) => ({
  phpTarget: target.phpTarget as WorkspaceTarget['phpTarget'],
  laravelMajor: target.laravelMajor,
}))
const workspace = ref<Workspace>()
const trusted = computed(() => workspace.value?.trust === 'trusted')
const menu = ref<InstanceType<typeof WorkbenchMenu>>()
const selection = shallowRef<EditorSelection>()
const aboutOpen = ref(false)
const trustPrompt = ref(false)
let overlayOrigin: HTMLElement | undefined
const layout = ref<InstanceType<typeof WorkbenchLayout>>()
const editor = ref<InstanceType<typeof EditorWorkspace>>()
const git = ref<InstanceType<typeof GitPanel>>()
const gitStatus = ref<InstanceType<typeof GitStatusBar>>()
const gitSyncFeedback = ref<GitSyncFeedback | null>(null)
const gitPanelBusy = ref(false)
const terminal = ref<InstanceType<typeof TerminalPanel>>()
const search = ref<InstanceType<typeof SearchPanel>>()
const gitRequest = ref<'commit' | 'branches'>()
const commitDraft = ref<string>()
const panel = ref<ToolPanel | null>(null)
const activePath = ref<string | null>(null)
const tabs = ref<TabState[]>([])
const dirtyPaths = computed(() =>
  tabs.value.filter((t) => t.dirty).map((t) => t.path),
)
const editorDirty = ref(false)
const busy = ref(false)
const feedback = ref('')
const compare = ref<{ left: string; right?: string }>()
const quickOpen = ref<'tabs' | 'recent' | 'path' | null>(null)
const settingsOpen = ref<false | 'editor' | 'ai'>(false)
const settings = ref({ ...defaultEditorSettings })
const session = shallowRef<ReturnType<typeof privateSession>>()
const sessionWarning = computed(
  () => session.value?.sessionError.value || session.value?.settingsError.value,
)
const workspaceId = computed(() => workspace.value?.id)
const clients = computed(() => {
  const id = workspaceId.value
  if (!id) return undefined
  return {
    list: (path?: string) => listChildren(id, path),
    create: (parent: string | undefined, name: string, kind: Entry['kind']) =>
      createEntry(id, parent, name, kind),
    find: (
      query: string,
      signal: InstanceType<typeof globalThis.AbortController>['signal'],
    ) => findWorkspaceFiles(id, query, signal),
  }
})
function snapshot() {
  const current = editor.value
  if (!current || !layout.value) return
  return sessionMetadata(
    tabs.value.map((tab) => tab.path),
    activePath.value,
    layout.value.getLayout(),
    current.getPosition,
  )
}
function updatePreferences(value: Preferences) {
  settings.value = validatedSettings(value)
  session.value?.saveSettings(settings.value)
}
async function forgetSession() {
  const current = session.value
  if (!current) return
  await current.forget()
  if (current === session.value && current.forgotten.value) {
    editor.value?.clearRecent()
    feedback.value =
      'Sessão apagada. As abas desta abertura não serão guardadas.'
  }
}
watch(
  [
    () => tabs.value.map((tab) => tab.path).join('\0'),
    activePath,
    () => layout.value?.getLayout(),
  ],
  () => {
    session.value?.schedule()
  },
  { flush: 'post' },
)
let isMainWindow = false
try {
  isMainWindow = getCurrentWindow().label === 'main'
} catch {
  // Unit tests render without a native window.
}
function errorMessage(error: unknown) {
  return isAppError(error)
    ? error.message
    : 'A operação falhou. Tente novamente.'
}

let dirtyWrites: Promise<void> = Promise.resolve()
const dirtyError = ref('')
function recordDirty(dirty: boolean) {
  const id = workspace.value?.id
  if (!id || (editorDirty.value === dirty && !dirtyError.value)) return
  editorDirty.value = dirty
  dirtyWrites = dirtyWrites.then(async () => {
    if (workspace.value?.id !== id) return
    try {
      await invoke('workspace_mark_dirty', { workspaceId: id, dirty })
      if (workspace.value?.id === id) dirtyError.value = ''
    } catch (error) {
      if (workspace.value?.id === id)
        dirtyError.value =
          'Falha ao proteger o fechamento. ' + errorMessage(error)
    }
  })
}

async function openWorkspace(startup = false) {
  if (workspace.value || busy.value) return
  busy.value = true
  feedback.value = ''
  try {
    const opened = await invoke<Workspace | null>('workspace_open', {
      ...(startup ? { startup: true } : {}),
    })
    if (!opened) return
    if (!isAnalysis(opened.analysis, targets))
      throw new Error('Alvo de análise inválido.')
    const state = privateSession(opened.id, snapshot)
    const stored = await state.load()
    settings.value = stored.settings
    workspace.value = opened
    session.value = state
    feedback.value = 'Workspace aberto nesta janela.'
    if (stored.session) {
      const { layout: restored, skipped } = stored.session
      if (skipped)
        feedback.value = `${skipped} arquivo(s) indisponível(is) foram ignorados.`
      busy.value = false
      await nextTick()
      layout.value?.restoreLayout(restored.dimensions)
      await editor.value?.restoreTabs(restored)
    }
    // Trust is never restored (ADR 016): each opening asks.
    trustPrompt.value = opened.trust !== 'trusted'
  } catch (error) {
    feedback.value = errorMessage(error)
  } finally {
    busy.value = false
  }
}
async function setTarget(target: WorkspaceTarget) {
  const current = workspace.value
  if (!current || busy.value) return
  busy.value = true
  try {
    const updated = await invoke<Workspace>('workspace_set_target', {
      workspaceId: current.id,
      generation: current.analysis.generation,
      target,
    })
    if (workspace.value?.id !== updated.id) return
    if (!isAnalysis(updated.analysis, targets))
      throw new Error('Alvo de análise inválido.')
    resetLanguageSession(current.id)
    workspace.value = updated
    feedback.value = 'Versão de análise atualizada.'
  } catch (error) {
    feedback.value = errorMessage(error)
  } finally {
    busy.value = false
  }
}
async function changeTrust() {
  const current = workspace.value
  if (!current || busy.value) return
  busy.value = true
  const trust = trusted.value ? 'untrusted' : 'trusted'
  try {
    workspace.value = await invoke<Workspace>('workspace_set_trust', {
      id: current.id,
      trust,
    })
    if (trust === 'untrusted') resetLanguageSession(current.id)
    feedback.value =
      trust === 'trusted'
        ? 'Ferramentas do projeto habilitadas.'
        : 'Confiança revogada.'
  } catch (error) {
    feedback.value = errorMessage(error)
  } finally {
    busy.value = false
  }
}
async function closeWorkspace() {
  const id = workspace.value?.id
  if (!id || busy.value) return
  if (editorDirty.value) {
    feedback.value = 'Salve as abas alteradas antes de fechar o projeto.'
    return
  }
  busy.value = true
  try {
    if (dirtyError.value) recordDirty(false)
    await dirtyWrites
    if (editorDirty.value || dirtyError.value) return
    await session.value?.flush()
    const warning = sessionWarning.value
    await invoke<void>('workspace_close', { id })
    session.value?.dispose()
    session.value = undefined
    resetLanguageSession(id)
    workspace.value = undefined
    panel.value = null
    compare.value = undefined
    activePath.value = null
    quickOpen.value = null
    settingsOpen.value = false
    trustPrompt.value = false
    tabs.value = []
    feedback.value = warning
      ? 'Workspace fechado. ' + warning
      : 'Workspace fechado.'
  } catch (error) {
    feedback.value = errorMessage(error)
  } finally {
    busy.value = false
  }
}
async function createWorkspaceWindow() {
  if (busy.value) return
  busy.value = true
  try {
    await invoke<string>('workspace_window_new')
    feedback.value = 'Nova janela de workspace aberta.'
  } catch (error) {
    feedback.value = errorMessage(error)
  } finally {
    busy.value = false
  }
}

async function openTarget(target: OpenTarget) {
  if (busy.value || target.workspaceId !== workspace.value?.id || !editor.value)
    return
  closeOpenFile()
  compare.value = undefined
  await nextTick()
  try {
    await editor.value?.open(target)
  } catch (error) {
    if (target.workspaceId === workspace.value?.id)
      feedback.value = errorMessage(error)
  }
}
function openSearchResult(result: SearchMatch) {
  const id = workspace.value?.id
  if (!id) return
  const offset = result.ranges[0]?.start ?? 0
  const prefix = new TextEncoder().encode(result.text).subarray(0, offset)
  const column = new globalThis.TextDecoder().decode(prefix).length + 1
  void openTarget({
    workspaceId: id,
    path: result.path,
    line: result.line,
    column,
    origin: 'search',
  })
}
function compareFiles(left: string, right?: string) {
  compare.value = { left, right }
}
async function showPanel(name: ToolPanel) {
  panel.value = name
  await nextTick()
  layout.value?.focusPanel(name)
}
function togglePanel(name: ToolPanel) {
  if (panel.value === name) {
    panel.value = null
    if (activePath.value && !compare.value) editor.value?.focus()
  } else void showPanel(name)
}
function rememberOverlayOrigin() {
  const current = globalThis.document.activeElement
  if (current instanceof globalThis.HTMLElement) overlayOrigin = current
}
function showFiles(mode: NonNullable<typeof quickOpen.value>) {
  rememberOverlayOrigin()
  quickOpen.value = mode
}
function closeOpenFile() {
  if (!quickOpen.value) return
  dismissOverlay()
}
function requestCommit() {
  gitRequest.value = 'commit'
  void showPanel('git')
}
function useCommitMessage(text: string) {
  commitDraft.value = text
  requestCommit()
}
function requestBranches() {
  gitRequest.value = 'branches'
  void showPanel('git')
}
watch([panel, git, terminal, search, gitRequest], async () => {
  await nextTick()
  if (panel.value !== 'git') gitRequest.value = commitDraft.value = undefined
  if (panel.value === 'git' && gitRequest.value && git.value) {
    const request = gitRequest.value
    const draft = commitDraft.value
    gitRequest.value = commitDraft.value = undefined
    if (trusted.value) {
      if (request === 'commit') void git.value.openCommit(draft)
      else git.value.openBranches()
    }
  }
  if (panel.value === 'terminal') await terminal.value?.focus()
  if (panel.value === 'search')
    search.value?.$el.querySelector('[data-testid="search-query"]')?.focus()
})
function dismissOverlay() {
  if (trustPrompt.value) trustPrompt.value = false
  else if (aboutOpen.value) aboutOpen.value = false
  else if (quickOpen.value) quickOpen.value = null
  else if (settingsOpen.value) settingsOpen.value = false
  else if (compare.value) compare.value = undefined
  else return
  const origin = overlayOrigin
  overlayOrigin = undefined
  void nextTick(() => {
    if (origin?.isConnected) origin.focus()
    else editor.value?.focus()
  })
}
function updateEditOrigin(origin: HTMLElement | null) {
  const id = workspaceId.value
  selection.value = origin
    ? editor.value?.captureSelection(
        origin,
        () => workspaceId.value === id && !busy.value && !compare.value,
      )
    : undefined
}
function projectUnavailable() {
  return busy.value
    ? 'Aguarde a operação atual.'
    : !workspace.value
      ? 'Abra um projeto.'
      : undefined
}
function documentUnavailable() {
  return (
    projectUnavailable() ??
    (compare.value || !activePath.value ? 'Abra uma aba de edição.' : undefined)
  )
}
function trustUnavailable() {
  return (
    projectUnavailable() ??
    (trusted.value
      ? undefined
      : 'Conceda confiança ao projeto para usar ferramentas.')
  )
}
function analysisUnavailable() {
  return (
    documentUnavailable() ??
    trustUnavailable() ??
    (workspace.value?.analysis.state === 'defined'
      ? undefined
      : 'Escolha a versão de análise.')
  )
}
function editCommand(action: EditAction) {
  return {
    unavailable: () =>
      documentUnavailable() ??
      (selection.value
        ? selection.value.unavailable(action)
        : 'Volte ao editor e selecione o destino.'),
    run: async () => {
      const id = workspaceId.value
      const result = await selection.value?.run(action)
      if (result && id === workspaceId.value) feedback.value = result
    },
  }
}
const commands = createCommandRegistry({
  'project.open': {
    run: () => openWorkspace(),
    unavailable: () =>
      busy.value
        ? 'Aguarde a operação atual.'
        : workspace.value
          ? 'Feche o projeto atual primeiro.'
          : undefined,
  },
  'project.close': { run: closeWorkspace, unavailable: projectUnavailable },
  'window.new': {
    run: createWorkspaceWindow,
    unavailable: () =>
      busy.value || !isMainWindow
        ? 'Nova janela disponível na janela principal quando livre.'
        : undefined,
  },
  'editor.save': {
    run: () => editor.value?.saveActive(),
    unavailable: () => documentUnavailable() ?? editor.value?.saveUnavailable(),
  },
  'editor.close': {
    run: () => editor.value?.closeActive(),
    unavailable: documentUnavailable,
  },
  'editor.back': {
    run: () => editor.value?.back(),
    unavailable: documentUnavailable,
  },
  'files.quickOpen': {
    run: () => showFiles('tabs'),
    unavailable: projectUnavailable,
  },
  'files.openPath': {
    run: () => showFiles('path'),
    unavailable: projectUnavailable,
  },
  'files.recent': {
    run: () => showFiles('recent'),
    unavailable: projectUnavailable,
  },
  'files.clearRecent': {
    run: () => editor.value?.clearRecent(),
    unavailable: () =>
      projectUnavailable() ??
      (editor.value?.recent.length ? undefined : 'Nenhum arquivo recente.'),
  },
  'edit.copy': editCommand('copy'),
  'edit.cut': editCommand('cut'),
  'edit.paste': editCommand('paste'),
  'settings.open': {
    run: () => {
      rememberOverlayOrigin()
      settingsOpen.value = 'editor'
    },
    unavailable: projectUnavailable,
  },
  'settings.ai': {
    run: () => {
      rememberOverlayOrigin()
      settingsOpen.value = 'ai'
    },
    unavailable: projectUnavailable,
  },
  'about.open': {
    run: () => {
      rememberOverlayOrigin()
      aboutOpen.value = true
    },
    unavailable: () => (busy.value ? 'Aguarde a operação atual.' : undefined),
  },
  'search.workspace': {
    run: () => showPanel('search'),
    unavailable: projectUnavailable,
  },
  'terminal.toggle': {
    run: () => togglePanel('terminal'),
    unavailable: projectUnavailable,
  },
  'git.toggle': {
    run: () => togglePanel('git'),
    unavailable: projectUnavailable,
  },
  'ai.toggle': {
    run: () => togglePanel('ai'),
    unavailable: projectUnavailable,
  },
  'git.openCommit': { run: requestCommit, unavailable: trustUnavailable },
  'php.definition': {
    run: () => editor.value?.definition(),
    unavailable: analysisUnavailable,
  },
  'php.references': {
    run: () => editor.value?.references(),
    unavailable: analysisUnavailable,
  },
})
function onKey(event: KeyboardEvent) {
  if (busy.value || ignoreShortcut(event)) return
  if (
    event.key === 'Escape' &&
    (settingsOpen.value || compare.value) &&
    !quickOpen.value &&
    !aboutOpen.value
  ) {
    dismissOverlay()
    event.preventDefault()
    return
  }
  if (
    trustPrompt.value ||
    settingsOpen.value ||
    quickOpen.value ||
    aboutOpen.value ||
    compare.value
  )
    return
  if (
    event.key === 'F10' &&
    !event.shiftKey &&
    !event.ctrlKey &&
    !event.altKey &&
    canFocusMenu(event.target)
  ) {
    menu.value?.focusFromWorkbench()
    event.preventDefault()
    event.stopPropagation()
    return
  }
  if (commands.handleKeydown(event)) event.stopPropagation()
}
onMounted(() => {
  globalThis.window.addEventListener('keydown', onKey, true)
  if (isMainWindow) void openWorkspace(true)
})
onBeforeUnmount(() => {
  session.value?.dispose()
  globalThis.window.removeEventListener('keydown', onKey, true)
})
</script>
<template>
  <WorkbenchLayout
    ref="layout"
    v-model:panel="panel"
    :workspace-open="!!workspace"
  >
    <template #welcome>
      <section class="start">
        <img class="brand-mark" src="./assets/arpia.svg" alt="ArP" />
        <h1>ArP — Artisan PHP</h1>
        <p>Abra a pasta do projeto para começar.</p>

        <button
          class="primary-action"
          data-testid="workspace-open"
          :disabled="busy"
          @click="openWorkspace()"
        >
          <svg viewBox="0 0 24 24" aria-hidden="true">
            <path d="M3 19V5h6l2 3h10v11Z M3 11h18" />
          </svg>
          Abrir projeto…
        </button>
        <p role="status" aria-live="polite">{{ feedback }}</p>
      </section>
    </template>
    <template #toolbar>
      <div class="workbench-actions">
        <WorkbenchMenu
          ref="menu"
          :registry="commands"
          :main-window="isMainWindow"
          @origin="updateEditOrigin"
          @dismissed="selection = undefined"
        />
        <div v-if="workspace" class="project-tools">
          <button
            data-testid="workspace-trust"
            :disabled="busy"
            :title="
              trusted
                ? 'Encerrar ferramentas e revogar confiança'
                : 'Permitir Git, terminal e análise PHP neste projeto'
            "
            @click="changeTrust"
          >
            {{ trusted ? 'Revogar confiança' : 'Confiar no projeto' }}
          </button>
        </div>
      </div>
    </template>
    <template #project>
      <ExplorerPanel
        v-if="workspace"
        :key="workspace.id"
        :workspace-id="workspace.id"
        :active-path="activePath"
        :list="clients?.list"
        :trusted="trusted"
        :create="clients?.create"
        @open="openTarget"
        @compare="compareFiles"
      />
    </template>
    <template #editor>
      <div v-if="workspace" class="edit-stack">
        <EditorWorkspace
          v-show="!compare"
          ref="editor"
          :key="workspace.id"
          :workspace="workspace"
          :suspended="busy"
          :settings="settings"
          @active-changed="activePath = $event"
          @cursor-changed="session?.schedule()"
          @dirty-changed="recordDirty"
          @feedback="feedback = $event"
          @tabs-changed="tabs = $event"
          @compare="compareFiles"
        >
          <template #empty>
            <div class="empty-editor">
              <h2>Abra um arquivo</h2>
              <button @click="commands.execute('files.openPath')">
                Digitar caminho
              </button>
              <button @click="commands.execute('search.workspace')">
                Buscar no projeto <kbd>Ctrl Shift F</kbd>
              </button>
              <button @click="commands.execute('terminal.toggle')">
                Terminal <kbd>Ctrl Shift T</kbd>
              </button>
            </div>
          </template>
        </EditorWorkspace>
        <div v-if="compare" class="diff-screen">
          <button @click="dismissOverlay">Voltar ao editor</button>
          <FileComparison
            :key="JSON.stringify(compare)"
            :workspace-id="workspace.id"
            :initial-path="compare.left"
            :second-path="compare.right"
            :dirty-paths="dirtyPaths"
          />
        </div>
      </div>
    </template>
    <template #search
      ><SearchPanel
        v-if="workspace"
        ref="search"
        :workspace-id="workspace.id"
        @open="openSearchResult"
    /></template>
    <template #git
      ><GitPanel
        v-if="workspace"
        ref="git"
        :workspace-id="workspace.id"
        :trusted="trusted"
        :dirty-paths="dirtyPaths"
        :sync-feedback="gitSyncFeedback"
        @busy-change="gitPanelBusy = $event"
        @open="openTarget"
        @sync="gitStatus?.sync($event)"
    /></template>
    <template #terminal
      ><TerminalPanel
        v-if="workspace"
        ref="terminal"
        :workspace-id="workspace.id"
        :trusted="trusted"
        :visible="panel === 'terminal'"
    /></template>
    <template #ai
      ><CommitPanel
        v-if="workspace"
        :workspace-id="workspace.id"
        :trusted="trusted"
        @use="useCommitMessage"
    /></template>
    <template #status>
      <div v-if="workspace" class="project-info">
        <span v-if="editorDirty" data-testid="workspace-dirty"
          >● Alterações não salvas</span
        >
        <span
          role="status"
          aria-live="polite"
          :title="dirtyError || sessionWarning || feedback"
          >{{ dirtyError || sessionWarning || feedback }}</span
        >
        <span v-if="tabs.length > 32">Sessão limitada a 32 abas</span>
        <span
          tabindex="0"
          data-testid="workspace-label"
          :title="`${workspace.label} · ${workspace.id}`"
          >{{ workspace.label }} · {{ workspace.id.slice(-6) }}</span
        >
        <GitStatusBar
          v-if="trusted"
          ref="gitStatus"
          :key="workspace.id"
          :workspace-id="workspace.id"
          :panel-busy="gitPanelBusy"
          @feedback="gitSyncFeedback = $event"
          @branches="requestBranches"
          @synced="git?.refresh()"
        />
        <span>{{ trusted ? 'Confiável' : 'Modo restrito' }}</span>
        <AnalysisTarget
          :key="workspace.id"
          :analysis="workspace.analysis"
          :targets="targets"
          :busy="busy"
          @apply="setTarget"
        />
      </div>
    </template>
  </WorkbenchLayout>
  <QuickOpen
    v-if="workspace && quickOpen"
    :workspace-id="workspace.id"
    :mode="quickOpen"
    :tabs="tabs"
    :find="quickOpen === 'tabs' ? clients?.find : undefined"
    :recent="quickOpen === 'recent' ? (editor?.recent ?? []) : undefined"
    @open="openTarget"
    @path="quickOpen = 'path'"
    @close="dismissOverlay"
  />
  <AboutDialog v-if="aboutOpen" @close="dismissOverlay" />
  <EditorSettings
    v-if="workspace && settingsOpen === 'editor'"
    :model-value="settings"
    :forgotten="session?.forgotten.value"
    :warning="sessionWarning"
    @update:model-value="updatePreferences"
    @forget="forgetSession"
    @close="dismissOverlay"
  />
  <TrustDialog
    v-if="workspace && trustPrompt"
    :project="workspace.label"
    @trust="trusted || changeTrust()"
    @close="dismissOverlay"
  />
  <AiSettings
    v-if="workspace && settingsOpen === 'ai'"
    :workspace-id="workspace.id"
    @close="dismissOverlay"
  />
</template>
