<script setup lang="ts">
import {
  computed,
  nextTick,
  onBeforeUnmount,
  ref,
  shallowRef,
  watch,
} from 'vue'
import { isAppError, type Workspace } from '../../shared/contracts/poc'
import type {
  OpenTarget,
  TabState,
  SessionLayout,
} from '../../shared/contracts/workbench'
import type EditorPanel from './EditorPanel.vue'
import { documents, watchDocuments } from './documents'
import type { EditorSettings } from '../settings/editor'
import { recentFiles } from '../workspace/session'

const props = defineProps<{
  workspace: Workspace
  suspended: boolean
  settings?: EditorSettings
}>()
const emit = defineEmits<{
  dirtyChanged: [dirty: boolean]
  activeChanged: [path: string | null]
  tabsChanged: [tabs: TabState[]]
  feedback: [message: string]
  cursorChanged: []
  compare: [path: string]
}>()
type Panel = InstanceType<typeof EditorPanel>
type View = NonNullable<ReturnType<Panel['view']>>
const history: { path: string; view: View }[] = []
const results = shallowRef<OpenTarget[]>([])
const previous = ref(false)
const panelComponent = shallowRef<typeof EditorPanel>()
const panels = new Map<string, Panel>()
const workspaceId = props.workspace.id
const files = documents(workspaceId, (message) => emit('feedback', message))
const loaded = computed(() => Array.from(files.tabs.values()))
// Placeholders preserve the saved order without allocating a model per restored tab.
const restored = shallowRef<SessionLayout['tabs']>([])
const tabs = computed<TabState[]>(() => {
  if (!restored.value.length) return loaded.value
  const ordered = new Map<string, TabState>()
  for (const { path } of restored.value)
    ordered.set(path, { path, dirty: false })
  for (const tab of loaded.value) ordered.set(tab.path, tab)
  return [...ordered.values()]
})
const active = ref<string | null>(null)
const recent = recentFiles()
const prompt = ref<string | null>(null)
const cancelPrompt = ref<HTMLElement>()
const activePanel = () => (active.value ? panels.get(active.value) : undefined)
const watchProblem = ref('')
const monitor = watchDocuments(
  workspaceId,
  (path) => panels.get(path)?.scheduleCheck(),
  (message) => {
    watchProblem.value = message
  },
)
const bar = ref<HTMLElement>()
let generation = 0
let disposed = false

function restartWatch() {
  watchProblem.value = ''
  monitor.replace(Array.from(files.tabs.keys()))
}
watch(loaded, restartWatch)
watch(
  () => tabs.value.some((tab) => tab.dirty),
  (value) => emit('dirtyChanged', value),
  { flush: 'sync' },
)
watch(
  () => tabs.value.map(({ path, dirty }) => ({ path, dirty })),
  (value) => emit('tabsChanged', value),
)
watch(active, (path) => emit('activeChanged', path))
watch(
  () => [
    props.workspace.trust,
    props.workspace.analysis.generation,
    props.suspended,
  ],
  ([, nextGeneration], [, oldGeneration]) => {
    generation++
    results.value = []
    if (
      nextGeneration !== oldGeneration ||
      props.workspace.trust !== 'trusted'
    ) {
      history.length = 0
      previous.value = false
    }
  },
)
onBeforeUnmount(() => {
  disposed = true
  generation++
  files.dispose()
  monitor.dispose()
})

function focus() {
  activePanel()?.focus()
}
async function saveActive() {
  if (!props.suspended) await activePanel()?.save()
}
function saveUnavailable() {
  const panel = activePanel()
  return panel ? panel.saveUnavailable?.() : 'Abra um arquivo.'
}
function closeActive() {
  if (active.value) return close(active.value)
}
function captureSelection(origin: HTMLElement, held: () => boolean) {
  const panel = activePanel()
  return panel?.captureSelection(
    origin,
    () => !disposed && !props.suspended && activePanel() === panel && held(),
  )
}
async function restoreTabs(layout: SessionLayout) {
  restored.value = layout.tabs
  const path = layout.active ?? layout.tabs[0]?.path
  if (path) await open({ workspaceId, path, origin: 'session', focus: false })
}
async function open(target: OpenTarget) {
  if (disposed || props.suspended) return
  if (
    target.workspaceId !== workspaceId ||
    props.workspace.id !== workspaceId ||
    (target.origin === 'php' && props.workspace.trust !== 'trusted')
  ) {
    emit('feedback', 'O destino não está autorizado neste projeto.')
    return
  }
  results.value = []
  const request = ++generation
  const placeholder = restored.value.find((tab) => tab.path === target.path)
  try {
    panelComponent.value ??= (await import('./EditorPanel.vue')).default
    if (disposed || (placeholder && !restored.value.includes(placeholder)))
      return
    const existing = files.tabs.has(target.path)
    const tab = await files.read(target.path)
    if (
      !tab ||
      request !== generation ||
      disposed ||
      props.suspended ||
      files.tabs.get(tab.path) !== tab
    )
      return
    active.value = tab.path
    recent.visit(tab.path)
    prompt.value = null
    await nextTick()
    if (request !== generation) return
    const panel = activePanel()
    if (target.line !== undefined) panel?.reveal(target.line, target.column)
    else if (placeholder && !existing)
      panel?.reveal(placeholder.line, placeholder.column)
    if (existing) panel?.scheduleCheck()
    if (target.focus !== false) panel?.focus()
    bar.value
      ?.querySelector('[aria-current="page"]')
      ?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' })
  } catch (error) {
    if (placeholder && !files.tabs.has(target.path))
      restored.value = restored.value.filter((item) => item !== placeholder)
    if (!disposed)
      emit(
        'feedback',
        isAppError(error) ? error.message : 'Não foi possível abrir o arquivo.',
      )
  }
}
function select(path: string) {
  return open({ workspaceId, path, origin: 'manual' })
}
async function close(path: string) {
  const tab = tabs.value.find((entry) => entry.path === path)
  if (!tab || props.suspended) return
  if (tab.dirty) {
    await select(path)
    if (active.value === path) {
      prompt.value = path
      await nextTick()
      cancelPrompt.value?.focus()
    }
    return
  }
  if (active.value === path) generation++
  prompt.value = null
  const index = tabs.value.indexOf(tab)
  recent.rememberPosition(path, getPosition(path))
  restored.value = restored.value.filter((item) => item.path !== path)
  files.close(path)
  for (let i = history.length - 1; i >= 0; i--)
    if (history[i].path === path) history.splice(i, 1)
  previous.value = history.length > 0
  if (active.value === path) {
    const next = tabs.value[index] ?? tabs.value[index - 1]
    active.value = null
    if (next) await select(next.path)
  }
}
function cancelClose() {
  prompt.value = null
  focus()
}
async function saveAndClose() {
  const path = prompt.value
  if (!path || path !== active.value) return
  await saveActive()
  if (prompt.value === path && !files.tabs.get(path)?.dirty) await close(path)
}
function edited(path: string) {
  if (active.value !== path) return
  results.value = []
  generation++
}
async function navigate(target: OpenTarget) {
  if (props.suspended || props.workspace.trust !== 'trusted') return
  const path = active.value
  const view = activePanel()?.view()
  const next = generation + 1
  await open(target)
  if (path && view && generation === next && active.value === target.path) {
    history.push({ path, view })
    if (history.length > 100) history.shift()
    previous.value = true
  }
}
async function back() {
  const origin = history.at(-1)
  if (!origin) {
    emit('feedback', 'Nenhum destino anterior.')
    return
  }
  const next = generation + 1
  await select(origin.path)
  if (generation !== next || active.value !== origin.path) return
  activePanel()?.restore(origin.view)
  history.pop()
  previous.value = history.length > 0
}
async function find(kind: 'definition' | 'references') {
  if (props.suspended || props.workspace.trust !== 'trusted') return
  results.value = []
  const id = ++generation
  const matches = await activePanel()?.locations(kind)
  if (id !== generation || !matches) return
  if (!matches.length)
    emit('feedback', 'Nenhum destino encontrado para este símbolo.')
  else if (matches.length === 1 && kind === 'definition')
    await navigate(matches[0])
  else results.value = matches
}
const definition = () => find('definition')
const references = () => find('references')
function getPosition(path: string) {
  const position = panels.get(path)?.view()?.cursorState[0]?.position
  if (position) return { line: position.lineNumber, column: position.column }
  const stored = restored.value.find((tab) => tab.path === path)
  return stored ? { line: stored.line, column: stored.column } : undefined
}
defineExpose({
  open,
  restoreTabs,
  saveActive,
  saveUnavailable,
  captureSelection,
  closeActive,
  focus,
  back,
  definition,
  references,
  getPosition,
  recent: recent.entries,
  clearRecent: recent.clear,
})
</script>

<template>
  <section class="workspace-editor" aria-label="Editor">
    <div
      v-if="tabs.length"
      ref="bar"
      class="tabs"
      aria-label="Arquivos abertos"
    >
      <div
        v-for="tab in tabs"
        :key="tab.path"
        class="tab"
        :class="{ active: active === tab.path }"
      >
        <button
          type="button"
          class="select"
          :title="tab.path"
          :aria-label="tab.path"
          :aria-current="active === tab.path ? 'page' : undefined"
          @click="select(tab.path)"
        >
          {{ tab.path.split('/').at(-1) }}
        </button>
        <span
          v-if="tab.dirty"
          title="Alterações não salvas"
          aria-label="Alterações não salvas"
          >●</span
        >
        <button
          type="button"
          class="close"
          :aria-label="'Fechar ' + tab.path"
          @click="close(tab.path)"
        >
          ×
        </button>
      </div>
    </div>
    <div
      v-if="
        active &&
        workspace.trust === 'trusted' &&
        workspace.analysis.state === 'defined' &&
        (/\.(php|phtml)$/i.test(active) || previous)
      "
      class="php-tools"
    >
      <button v-if="previous" type="button" @click="back">← Voltar</button>
      <template v-if="/\.(php|phtml)$/i.test(active)">
        <button type="button" title="Ctrl+B" @click="definition">
          Definição
        </button>
        <button type="button" title="Alt+F7" @click="references">
          Referências
        </button>
      </template>
    </div>
    <div
      v-if="results.length"
      class="results"
      aria-label="Destinos PHP"
      @keydown.esc="results = []"
    >
      <button type="button" @click="results = []">
        Fechar resultados ({{ results.length }})
      </button>
      <button
        v-for="(target, index) in results.slice(0, 500)"
        :key="index"
        type="button"
        @click="navigate(target)"
      >
        {{ target.path }} · {{ target.line }}:{{ target.column }}
      </button>
      <span v-if="results.length > 500"
        >Exibidos os primeiros 500 destinos.</span
      >
    </div>
    <aside v-if="prompt" role="alert" @keydown.esc.stop="cancelClose">
      Salvar as alterações de {{ prompt }} antes de fechar?
      <button type="button" @click="saveAndClose">Salvar e fechar</button>
      <button ref="cancelPrompt" type="button" @click="cancelClose">
        Cancelar
      </button>
    </aside>
    <aside v-if="watchProblem && tabs.length" role="alert">
      {{ watchProblem }}
      <button type="button" @click="activePanel()?.checkExternal()">
        Verificar arquivo no disco
      </button>
      <button type="button" @click="restartWatch">
        Reativar monitoramento
      </button>
    </aside>
    <component
      :is="panelComponent"
      v-for="tab in loaded"
      v-show="tab.path === active"
      :key="tab.path"
      :ref="
        (instance) => {
          if (instance) panels.set(tab.path, instance as Panel)
          else panels.delete(tab.path)
        }
      "
      :workspace-id="workspaceId"
      v-bind="tab.initial"
      :active="tab.path === active"
      :trusted="
        workspace.trust === 'trusted' && workspace.analysis.state === 'defined'
      "
      :analysis-generation="workspace.analysis.generation"
      :suspended="suspended"
      :settings="settings"
      :recovery="tab.recovery"
      grouped-watch
      @dirty="(value: boolean) => (tab.dirty = value)"
      @navigate="navigate"
      @changed="edited(tab.path)"
      @cursor-changed="emit('cursorChanged')"
      @compare="emit('compare', tab.path)"
      @recovery-cleared="tab.recovery = undefined"
    />
    <slot v-if="!active" name="empty" />
  </section>
</template>
<style scoped>
.workspace-editor {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  flex: 1;
  height: 100%;
  background: var(--arp-bg);
  color: var(--arp-text);
}
.tabs {
  display: flex;
  overflow-x: auto;
  scrollbar-width: thin;
  flex-shrink: 0;
  background: var(--arp-bg);
  border-bottom: 1px solid var(--arp-line);
}
.tab {
  display: flex;
  flex: none;
  align-items: center;
  height: 34px;
  border-right: 1px solid var(--arp-line);
  border-top: 2px solid transparent;
  color: var(--arp-muted);
}
.active {
  color: var(--arp-text);
  border-top-color: var(--arp-accent);
  background: var(--arp-surface);
}
.tab button {
  background: transparent;
  border: 0;
  border-radius: 0;
  color: inherit;
  height: 100%;
  font-size: 13px;
  cursor: pointer;
}
.tab button:hover {
  background: var(--arp-surface-raised);
}
.tab button:focus-visible {
  outline: 2px solid var(--arp-accent);
  outline-offset: -2px;
}
.tab .select {
  padding: 0 10px 0 13px;
  max-width: 220px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.tab .close {
  font-size: 17px;
  padding: 0 9px;
}
.tab span {
  color: var(--arp-accent);
  font-size: 10px;
}
aside {
  font-size: 13px;
  padding: 6px 10px;
  color: #f6c886;
  overflow-wrap: anywhere;
}
.php-tools,
.results {
  display: flex;
  gap: 4px;
  padding: 4px 10px;
  background: var(--arp-surface);
  border-bottom: 1px solid var(--arp-line);
}
.php-tools button,
.results button {
  font-size: 12px;
  text-align: left;
}
.results {
  flex-direction: column;
  max-height: 32%;
  overflow: auto;
}
</style>
