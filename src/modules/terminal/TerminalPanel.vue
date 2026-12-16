<script setup lang="ts">
import { nextTick, ref, useId } from 'vue'
import TerminalSession from './TerminalSession.vue'

const props = withDefaults(
  defineProps<{ workspaceId: string; trusted: boolean; visible?: boolean }>(),
  { visible: true },
)
const idPrefix = useId()
const tabs = ref([1])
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
  await focus()
}
async function removeTab(id: number) {
  const index = tabs.value.indexOf(id)
  if (index < 0 || tabs.value.length === 1 || closingTab.value) return
  closingTab.value = true
  try {
    if (!(await sessions.get(id)?.close())) return
  } finally {
    closingTab.value = false
  }
  tabs.value.splice(index, 1)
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
        <button
          v-for="id in tabs"
          :id="`${idPrefix}-terminal-tab-${id}`"
          :key="id"
          type="button"
          role="tab"
          :aria-selected="selected === id"
          :aria-controls="`${idPrefix}-terminal-panel-${id}`"
          :tabindex="selected === id ? 0 : -1"
          @click="selectTab(id)"
          @keydown="onTabKey($event, id)"
        >
          Terminal {{ id }}
        </button>
      </div>
      <button
        type="button"
        data-testid="terminal-add"
        :disabled="!trusted || tabs.length >= 4"
        @click="addTab"
      >
        Novo terminal
      </button>
      <button
        v-if="tabs.length > 1"
        type="button"
        data-testid="terminal-remove"
        :disabled="closingTab"
        @click="removeTab(selected)"
      >
        Fechar aba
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
.terminal-tabs [aria-selected='true'] {
  border-color: #559486;
  color: #b8eae0;
}
</style>
