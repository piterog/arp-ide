<script setup lang="ts">
import { nextTick, ref, useId, watch } from 'vue'
import TerminalSession from './TerminalSession.vue'

const props = withDefaults(
  defineProps<{ workspaceId: string; trusted: boolean; visible?: boolean }>(),
  { visible: true },
)
const idPrefix = useId()
const tabs = ref<number[]>([])
const labels = ref<Record<number, string>>({})
const aliases = ref<Record<number, string>>({})
const editing = ref<number>()
const draft = ref('')
const invalid = ref(false)
function label(id: number) {
  return aliases.value[id] || labels.value[id] || 'Terminal ' + id
}
async function edit(id: number) {
  draft.value = aliases.value[id] || ''
  invalid.value = false
  editing.value = id
  await nextTick()
  const field = panel.value?.querySelector('input')
  field?.focus()
  field?.select()
}
async function finish(id: number, save: boolean) {
  if (editing.value !== id) return
  if (save) {
    const value = draft.value.trim()
    if (
      Array.from(value).length > 64 ||
      /[\p{Cc}\p{Bidi_Control}]/u.test(draft.value)
    ) {
      invalid.value = true
      return
    }
    aliases.value[id] = value
  }
  editing.value = undefined
  await nextTick()
  panel.value
    ?.querySelector<HTMLElement>(`[id="${idPrefix}-terminal-tab-${id}"]`)
    ?.focus()
}
const selected = ref(1)
const sessions = new Map<number, InstanceType<typeof TerminalSession>>()
const panel = ref<HTMLElement>()
const closingTab = ref(false)
let nextId = 2

async function addTab() {
  if (!props.trusted || tabs.value.length >= 4) return
  const id = nextId++
  tabs.value.push(id)
  selected.value = id
  await nextTick()
  await sessions.get(id)?.open()
}
async function removeTab(id: number) {
  const index = tabs.value.indexOf(id)
  if (index < 0 || closingTab.value) return
  closingTab.value = true
  try {
    if (!(await sessions.get(id)?.close())) return
  } finally {
    closingTab.value = false
  }
  tabs.value.splice(index, 1)
  delete aliases.value[id]
  delete labels.value[id]
  if (selected.value === id)
    selected.value = tabs.value[Math.min(index, tabs.value.length - 1)]!
  await focus()
}
function selectTab(id: number) {
  selected.value = id
}
async function focus() {
  await nextTick()
  if (!props.visible) return
  const session = sessions.get(selected.value)
  if (typeof session?.focus === 'function') session.focus()
  else panel.value?.focus()
}
defineExpose({ focus })
// Showing the panel (or trusting the project while it is shown) opens a shell in the project
// folder. Closing the last tab does not reopen one until the panel is shown again.
watch(
  () => props.visible && props.trusted,
  (ready) => {
    if (ready && tabs.value.length === 0) void addTab()
  },
  { immediate: true },
)

async function onTabKey(event: KeyboardEvent, id: number) {
  const index = tabs.value.indexOf(id)
  const size = tabs.value.length
  let target: number
  switch (event.key) {
    case 'ArrowLeft':
      target = (index - 1 + size) % size
      break
    case 'ArrowRight':
      target = (index + 1) % size
      break
    case 'F2':
      event.preventDefault()
      await edit(id)
      return
    case 'Home':
      target = 0
      break
    case 'End':
      target = size - 1
      break
    default:
      return
  }
  event.preventDefault()
  selectTab(tabs.value[target]!)
  await nextTick()
  panel.value
    ?.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]')
    ?.focus()
}
</script>
<template>
  <section ref="panel" aria-label="Terminais" class="terminals" tabindex="-1">
    <div class="terminal-tabs">
      <div role="tablist" aria-label="Sessões de terminal">
        <span
          v-for="id in tabs"
          :key="id"
          class="terminal-tab"
          :class="{ selected: selected === id }"
        >
          <button
            :id="`${idPrefix}-terminal-tab-${id}`"
            type="button"
            role="tab"
            :aria-selected="selected === id"
            :aria-controls="`${idPrefix}-terminal-panel-${id}`"
            :tabindex="selected === id ? 0 : -1"
            @click="selectTab(id)"
            @dblclick="edit(id)"
            @keydown="onTabKey($event, id)"
          >
            {{ label(id) }}
          </button>
          <input
            v-if="editing === id"
            v-model="draft"
            aria-label="Apelido do terminal"
            :aria-invalid="invalid"
            @keydown.stop
            @keydown.enter.prevent="finish(id, true)"
            @keydown.esc.prevent="finish(id, false)"
            @blur="editing = undefined"
          />
          <button
            type="button"
            class="terminal-tab-close"
            data-testid="terminal-remove"
            :disabled="closingTab"
            :aria-label="`Fechar ${label(id)}`"
            @click="removeTab(id)"
          >
            ×
          </button>
        </span>
      </div>
      <button
        type="button"
        aria-label="Novo terminal"
        data-testid="terminal-add"
        :disabled="!trusted || tabs.length >= 4"
        @click="addTab"
      >
        +
      </button>
    </div>
    <div
      v-for="id in tabs"
      :id="`${idPrefix}-terminal-panel-${id}`"
      :key="id"
      v-show="selected === id"
      role="tabpanel"
      :aria-labelledby="`${idPrefix}-terminal-tab-${id}`"
      class="terminal-tabpanel"
    >
      <TerminalSession
        :ref="
          (instance) => {
            if (instance && 'close' in instance)
              sessions.set(id, instance as InstanceType<typeof TerminalSession>)
            else sessions.delete(id)
          }
        "
        @folder="labels[id] = $event"
        :workspace-id="workspaceId"
        :trusted="trusted"
        :visible="visible && selected === id"
      />
    </div>
  </section>
</template>
<style scoped>
.terminals,
.terminal-tabpanel {
  display: flex;
  flex-direction: column;
  min-block-size: 0;
  min-inline-size: 0;
}
.terminals {
  block-size: 100%;
}
.terminal-tabpanel {
  flex: 1;
}
.terminal-tabs,
.terminal-tabs [role='tablist'] {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.2rem;
}
.terminal-tabs {
  margin-block-end: 0.25rem;
}
.terminal-tab {
  display: inline-flex;
  align-items: center;
  border: 1px solid #38444f;
  border-radius: 5px;
  background: #252c34;
}
.terminal-tab.selected {
  border-color: #559486;
  color: #b8eae0;
}
.terminal-tab button {
  border: 0;
  background: transparent;
}
.terminal-tab-close {
  padding-inline: 4px 8px;
  opacity: 0.75;
}
.terminal-tab-close:hover:enabled {
  opacity: 1;
}
</style>
