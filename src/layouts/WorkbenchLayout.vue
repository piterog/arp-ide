<script setup lang="ts">
import { computed, nextTick, ref, useId, watch } from 'vue'
import type { ToolPanel } from '../shared/contracts/workbench'

const props = defineProps<{ panel: ToolPanel | null; workspaceOpen: boolean }>()
const emit = defineEmits<{ 'update:panel': [panel: ToolPanel | null] }>()

const tools = [
  {
    id: 'search',
    label: 'Busca no projeto',
    icon: 'M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13Zm4.6-1.9L20 20',
  },
  {
    id: 'git',
    label: 'Git',
    icon: 'M6 8v8m1.8-1.3C9 12 18 14 18 8M8 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0Zm0 12a2 2 0 1 1-4 0 2 2 0 0 1 4 0ZM20 6a2 2 0 1 1-4 0 2 2 0 0 1 4 0Z',
  },
  {
    id: 'terminal',
    label: 'Terminal',
    icon: 'M5 4h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Zm3 5 3 3-3 3m5 0h3',
  },
  {
    id: 'ai',
    label: 'Assistente',
    icon: 'M11 3a10 10 0 0 0 8 8 10 10 0 0 0-8 8 10 10 0 0 0-8-8 10 10 0 0 0 8-8Zm7 12a4 4 0 0 0 4 4 4 4 0 0 0-4 4 4 4 0 0 0-4-4 4 4 0 0 0 4-4Z',
  },
] as const satisfies ReadonlyArray<{
  id: ToolPanel
  label: string
  icon: string
}>

const handles = {
  project: {
    label: 'Largura do projeto',
    min: 144,
    max: 440,
    initial: 248,
    axis: 'x',
    direction: 1,
  },
  bottom: {
    label: 'Altura da ferramenta',
    min: 120,
    max: 500,
    initial: 260,
    axis: 'y',
    direction: -1,
  },
  right: {
    label: 'Largura do assistente',
    min: 220,
    max: 500,
    initial: 320,
    axis: 'x',
    direction: -1,
  },
  git: {
    label: 'Largura do Git',
    min: 320,
    max: 16384,
    initial: 960,
    axis: 'x',
    direction: -1,
  },
} as const

type Handle = keyof typeof handles
// shortcut: the Git width is not part of the saved session (ADR 016 record); add it there if asked.
type WorkbenchDimensions = Record<Exclude<Handle, 'git'>, number>
// Side tools open on the right; the others share the bottom dock.
const sideTools: ReadonlySet<ToolPanel> = new Set<ToolPanel>(['ai', 'git'])
type ResizePointerEvent = InstanceType<typeof globalThis.PointerEvent>

const id = useId()
const workspace = ref<HTMLElement>()
const project = ref<HTMLElement>()
const projectOpen = ref(true)
const openedTools = ref(new Set<ToolPanel>())
const defaultDimensions: Record<Handle, number> = {
  project: handles.project.initial,
  bottom: handles.bottom.initial,
  right: handles.right.initial,
  git: handles.git.initial,
}
const dimensions = ref({ ...defaultDimensions })
let drag: {
  handle: Handle
  pointerId: number
  origin: number
  size: number
} | null = null

const centralHeight = ref(0)
const viewportHeight = ref(globalThis.innerHeight)
const viewportWidth = ref(globalThis.innerWidth)
watch(
  workspace,
  (element, _, onCleanup) => {
    if (!element) return
    const measure = () => {
      centralHeight.value = element.getBoundingClientRect().height
      viewportHeight.value = globalThis.innerHeight
      viewportWidth.value = globalThis.innerWidth
    }
    measure()
    if (!globalThis.ResizeObserver) return
    const observer = new globalThis.ResizeObserver(measure)
    observer.observe(element)
    onCleanup(() => observer.disconnect())
  },
  { flush: 'post' },
)
const bottomMax = computed(() => {
  const h = centralHeight.value
  if (props.panel === 'terminal' && h > 0)
    return Math.max(0, Math.min(16384, Math.floor(h - 5), Math.ceil(h * 0.9)))
  return Math.min(500, Math.floor(viewportHeight.value * 0.55))
})
const bottomMin = computed(() => Math.min(120, bottomMax.value))
const gitMax = computed(() =>
  Math.max(handles.git.min, Math.floor(viewportWidth.value * 0.8)),
)
function maxOf(handle: Handle) {
  if (handle === 'bottom') return bottomMax.value
  return handle === 'git' ? gitMax.value : handles[handle].max
}
function visible(handle: Handle) {
  return handle === 'bottom' || handle === 'git'
    ? Math.min(maxOf(handle), dimensions.value[handle])
    : dimensions.value[handle]
}
const layoutStyle = computed(() => ({
  '--arp-explorer-width': `${dimensions.value.project}px`,
  '--arp-dock-height': `${visible('bottom')}px`,
  '--arp-assistant-width': `${props.panel === 'git' ? visible('git') : dimensions.value.right}px`,
}))

watch(
  () => [props.workspaceOpen, props.panel] as const,
  ([workspaceOpen, panel], previous) => {
    if (!workspaceOpen) {
      drag = null
      dimensions.value = { ...defaultDimensions }
      openedTools.value.clear()
      projectOpen.value = true
      return
    }

    if (panel) openedTools.value.add(panel)
    const previousPanel = previous?.[1]
    if (!previousPanel || panel) return
    const active = toolElement(previousPanel)?.contains(
      globalThis.document.activeElement,
    )
    if (active) {
      void nextTick(() => {
        if (!props.panel) toolButton(previousPanel)?.focus()
      })
    }
  },
  { immediate: true },
)

function toolElement(panel: ToolPanel) {
  return workspace.value?.querySelector<HTMLElement>(`[data-panel="${panel}"]`)
}

function toolButton(panel: ToolPanel) {
  return workspace.value?.querySelector<HTMLElement>(`[data-tool="${panel}"]`)
}

function focusPanel(panel: ToolPanel) {
  if (props.workspaceOpen && props.panel === panel) toolElement(panel)?.focus()
}

function getLayout(): WorkbenchDimensions {
  const { project, bottom, right } = dimensions.value
  return { project, bottom, right }
}

function restoreLayout(layout: WorkbenchDimensions) {
  setSize('project', layout.project)
  dimensions.value.bottom = Number.isFinite(layout.bottom)
    ? Math.min(16384, Math.max(120, layout.bottom))
    : handles.bottom.initial
  setSize('right', layout.right)
}

defineExpose({ focusPanel, getLayout, restoreLayout })

function toggleTool(panel: ToolPanel) {
  const next = props.panel === panel ? null : panel
  emit('update:panel', next)
  if (next) void nextTick(() => focusPanel(next))
}

function toggleProject() {
  projectOpen.value = !projectOpen.value
  if (projectOpen.value) void nextTick(() => project.value?.focus())
}

function startResize(handle: Handle, event: ResizePointerEvent) {
  if (event.button !== 0 || drag) return
  const control = event.currentTarget as HTMLElement
  control.setPointerCapture(event.pointerId)
  control.focus()
  drag = {
    handle,
    pointerId: event.pointerId,
    origin: handles[handle].axis === 'x' ? event.clientX : event.clientY,
    size: visible(handle),
  }
  event.preventDefault()
}

function moveResize(event: ResizePointerEvent) {
  if (!drag || event.pointerId !== drag.pointerId) return
  const { axis, direction } = handles[drag.handle]
  const position = axis === 'x' ? event.clientX : event.clientY
  setSize(drag.handle, drag.size + (position - drag.origin) * direction)
}

function finishResize(event: ResizePointerEvent) {
  if (drag?.pointerId === event.pointerId) drag = null
}

function setSize(handle: Handle, value: number) {
  const { initial, min, max } = handles[handle]
  dimensions.value[handle] = Number.isFinite(value)
    ? handle === 'bottom'
      ? Math.max(120, Math.min(bottomMax.value, value))
      : Math.min(handle === 'git' ? gitMax.value : max, Math.max(min, value))
    : initial
}

function resizeByKey(handle: Handle, event: KeyboardEvent) {
  const { axis, direction, min } = handles[handle]
  const negative = axis === 'x' ? 'ArrowLeft' : 'ArrowUp'
  const positive = axis === 'x' ? 'ArrowRight' : 'ArrowDown'
  if (event.key === negative || event.key === positive) {
    const step = event.shiftKey ? 32 : 12
    setSize(
      handle,
      visible(handle) + step * direction * (event.key === negative ? -1 : 1),
    )
  } else if (event.key === 'Home' || event.key === 'End') {
    setSize(handle, event.key === 'Home' ? min : maxOf(handle))
  } else {
    return
  }
  event.preventDefault()
}
</script>

<template>
  <div class="workbench">
    <header class="workbench-toolbar">
      <div class="workbench-brand" title="Artisan PHP">
        <img class="brand-icon" src="../assets/arpia.svg" alt="" />
        <span>ArP</span>
      </div>
      <div class="toolbar-content"><slot name="toolbar" /></div>
    </header>

    <div
      v-if="workspaceOpen"
      ref="workspace"
      class="workbench-body"
      :class="{
        'has-project': projectOpen,
        'has-bottom': panel && !sideTools.has(panel),
        'has-assistant': panel && sideTools.has(panel),
        'has-git': panel === 'git',
      }"
      :style="layoutStyle"
    >
      <nav class="activity-bar" aria-label="Ferramentas da IDE">
        <button
          type="button"
          title="Projeto"
          aria-label="Projeto"
          :aria-controls="`${id}-project`"
          :aria-expanded="projectOpen"
          @click="toggleProject"
        >
          <svg aria-hidden="true" viewBox="0 0 24 24">
            <path d="M4 6h6l2 2h8v11H4zM4 9V6a2 2 0 0 1 2-2h5l2 2h5" />
          </svg>
        </button>
        <button
          v-for="tool in tools"
          :key="tool.id"
          type="button"
          :class="{ 'activity-assistant': tool.id === 'ai' }"
          :title="tool.label"
          :aria-label="tool.label"
          :aria-controls="`${id}-${tool.id}`"
          :aria-expanded="panel === tool.id"
          :data-tool="tool.id"
          @click="toggleTool(tool.id)"
        >
          <svg aria-hidden="true" viewBox="0 0 24 24">
            <path :d="tool.icon" />
          </svg>
        </button>
      </nav>

      <aside
        v-show="projectOpen"
        :id="`${id}-project`"
        ref="project"
        class="project-pane"
        :aria-labelledby="`${id}-project-title`"
        tabindex="-1"
      >
        <header class="pane-heading">
          <h2 :id="`${id}-project-title`">Projeto</h2>
        </header>
        <div class="pane-content"><slot name="project" /></div>
      </aside>

      <main class="editor-area" aria-label="Área de edição">
        <slot name="editor" />
      </main>

      <section
        v-for="tool in tools"
        v-show="panel === tool.id"
        :id="`${id}-${tool.id}`"
        :key="tool.id"
        class="tool-pane"
        :class="{ 'assistant-pane': sideTools.has(tool.id) }"
        :data-panel="tool.id"
        :data-command-context="tool.id === 'terminal' ? 'terminal' : undefined"
        :aria-labelledby="`${id}-${tool.id}-title`"
        tabindex="-1"
      >
        <header class="pane-heading">
          <h2 :id="`${id}-${tool.id}-title`">{{ tool.label }}</h2>
          <button
            class="pane-close"
            type="button"
            :aria-label="`Recolher ${tool.label}`"
            :title="`Recolher ${tool.label}`"
            @click="toggleTool(tool.id)"
          >
            <svg aria-hidden="true" viewBox="0 0 24 24">
              <path d="m7 7 10 10M17 7 7 17" />
            </svg>
          </button>
        </header>
        <div v-if="openedTools.has(tool.id)" class="pane-content">
          <slot :name="tool.id" />
        </div>
      </section>

      <div
        v-for="(handle, name) in handles"
        v-show="
          name === 'project'
            ? projectOpen
            : name === 'right'
              ? panel === 'ai'
              : name === 'git'
                ? panel === 'git'
                : panel && !sideTools.has(panel)
        "
        :key="name"
        class="splitter"
        :class="`splitter-${name}`"
        role="separator"
        tabindex="0"
        :aria-label="handle.label"
        :aria-orientation="handle.axis === 'x' ? 'vertical' : 'horizontal'"
        :aria-valuemin="name === 'bottom' ? bottomMin : handle.min"
        :aria-valuemax="maxOf(name)"
        :aria-valuenow="visible(name)"
        @pointerdown="startResize(name, $event)"
        @pointermove="moveResize"
        @lostpointercapture="finishResize"
        @keydown="resizeByKey(name, $event)"
      />
    </div>

    <main v-else class="welcome-area">
      <slot name="welcome" />
    </main>

    <footer class="workbench-status"><slot name="status" /></footer>
  </div>
</template>

<style scoped>
.workbench {
  --arp-bg: #171b20;
  --arp-surface: #1d2229;
  --arp-surface-raised: #252c34;
  --arp-line: #343e48;
  --arp-text: #dce5eb;
  --arp-muted: #a5b3be;
  --arp-accent: #72e1c8;
  --arp-rail-width: 48px;
  --arp-splitter-size: 5px;
  display: grid;
  grid-template-rows: minmax(46px, auto) minmax(0, 1fr) minmax(24px, auto);
  min-width: 0;
  height: 100vh;
  color-scheme: dark;
  color: var(--arp-text);
  background: var(--arp-bg);
  font:
    13px/1.45 system-ui,
    sans-serif;
}

.workbench :deep(:focus-visible) {
  outline: 2px solid var(--arp-accent);
  outline-offset: -2px;
}

.workbench-toolbar {
  display: flex;
  align-items: center;
  gap: 14px;
  min-width: 0;
  padding: 0 14px 0 10px;
  border-bottom: 1px solid var(--arp-line);
  background: var(--arp-surface);
}

.workbench-brand {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
  color: var(--arp-text);
  font-size: 15px;
  font-weight: 700;
}

.brand-icon {
  width: 28px;
  height: 28px;
}

.toolbar-content {
  flex: 1;
  min-width: 0;
}

.workbench-body {
  --explorer-track: 0px;
  --project-divider: 0px;
  --right-track: 0px;
  --right-divider: 0px;
  --bottom-track: 0px;
  --bottom-divider: 0px;
  display: grid;
  min-height: 0;
  min-width: 0;
  grid-template-columns:
    var(--arp-rail-width) var(--explorer-track) var(--project-divider)
    minmax(0, 1fr) var(--right-divider) var(--right-track);
  grid-template-rows: minmax(0, 1fr) var(--bottom-divider) var(--bottom-track);
}

.has-project {
  --explorer-track: min(var(--arp-explorer-width), max(104px, 33vw));
  --project-divider: var(--arp-splitter-size);
}

.has-bottom {
  --bottom-track: var(--arp-dock-height);
  --bottom-divider: var(--arp-splitter-size);
}

.has-assistant {
  --right-track: min(var(--arp-assistant-width), 40vw);
  --right-divider: var(--arp-splitter-size);
}

/* Up to 80% of the window, leaving the editor at least 240px. */
.has-git {
  --right-track: max(
    0px,
    min(
      var(--arp-assistant-width),
      80vw,
      calc(100vw - var(--arp-rail-width) - var(--explorer-track) - 250px)
    )
  );
}

.activity-bar {
  grid-row: 1 / -1;
  grid-column: 1;
  display: flex;
  flex-direction: column;
  gap: 3px;
  overflow: auto;
  box-sizing: border-box;
  padding: 7px 4px;
  border-right: 1px solid var(--arp-line);
  background: var(--arp-surface);
}

.activity-bar button,
.pane-close {
  display: grid;
  position: relative;
  flex: none;
  height: 36px;
  place-items: center;
  padding: 0;
  border: 0;
  border-radius: 5px;
  color: var(--arp-muted);
  background: transparent;
  cursor: pointer;
}

.activity-bar button:hover,
.pane-close:hover {
  color: var(--arp-text);
  background: var(--arp-surface-raised);
}

.activity-bar button[aria-expanded='true'] {
  color: var(--arp-accent);
  background: #283b3a;
}

.activity-bar button[aria-expanded='true']::before {
  position: absolute;
  inset: 6px auto 6px -4px;
  width: 2px;
  border-radius: 0 2px 2px 0;
  background: var(--arp-accent);
  content: '';
}

.activity-bar .activity-assistant {
  margin-top: auto;
}

.activity-bar svg,
.pane-close svg {
  width: 19px;
  height: 19px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.65;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.project-pane,
.tool-pane {
  display: flex;
  min-width: 0;
  min-height: 0;
  flex-direction: column;
  background: var(--arp-surface);
}

.project-pane {
  grid-row: 1 / -1;
  grid-column: 2;
}

.pane-heading {
  display: flex;
  min-height: 35px;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 8px 0 12px;
  border-bottom: 1px solid var(--arp-line);
}

.pane-heading h2 {
  margin: 0;
  color: var(--arp-muted);
  font-size: 12px;
  font-weight: 650;
}

.pane-close {
  width: 26px;
  height: 25px;
}

.pane-close svg {
  width: 16px;
  height: 16px;
}

.pane-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow: auto;
}

.editor-area {
  display: flex;
  min-width: 0;
  min-height: 0;
  grid-row: 1;
  grid-column: 4;
  flex-direction: column;
  overflow: auto;
  background: var(--arp-bg);
}

.tool-pane {
  grid-row: 3;
  grid-column: 4;
}

.assistant-pane {
  grid-row: 1 / -1;
  grid-column: 6;
}

.splitter {
  z-index: 1;
  touch-action: none;
}

.splitter:hover,
.splitter:focus-visible {
  background: var(--arp-accent);
}

.splitter-project,
.splitter-right,
.splitter-git {
  grid-row: 1 / -1;
  grid-column: 3;
  background: linear-gradient(90deg, var(--arp-line) 1px, transparent 1px);
  cursor: col-resize;
}

.splitter-right,
.splitter-git {
  grid-column: 5;
  background: linear-gradient(270deg, var(--arp-line) 1px, transparent 1px);
}

.splitter-bottom {
  grid-row: 2;
  grid-column: 4;
  background: linear-gradient(0deg, var(--arp-line) 1px, transparent 1px);
  cursor: row-resize;
}

.has-assistant .splitter-bottom {
  display: none;
}

.welcome-area {
  display: grid;
  min-height: 0;
  overflow: auto;
  padding: 24px;
  place-items: center;
}

.workbench-status {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  overflow: auto;
  padding: 0 10px;
  border-top: 1px solid var(--arp-line);
  color: var(--arp-muted);
  background: var(--arp-surface);
  font-size: 11px;
}

@media (max-width: 760px) {
  .has-assistant {
    --right-track: 0px;
    --right-divider: 0px;
    --bottom-track: var(--arp-dock-height);
    --bottom-divider: var(--arp-splitter-size);
  }

  .assistant-pane {
    grid-row: 3;
    grid-column: 4;
  }

  .has-assistant .splitter-bottom {
    display: block;
  }

  .splitter-right,
  .splitter-git {
    display: none;
  }
}

@media (max-width: 520px) {
  .workbench {
    --arp-rail-width: 42px;
  }

  .workbench-toolbar {
    gap: 8px;
  }

  .welcome-area {
    padding: 16px;
  }
}
</style>
