<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, useId } from 'vue'
import {
  ignoreShortcut,
  type CommandId,
  type CommandRegistry,
} from '../shared/commands/registry'

const props = defineProps<{ registry: CommandRegistry; mainWindow?: boolean }>()
const emit = defineEmits<{
  origin: [element: HTMLElement | null]
  dismissed: []
}>()

const groups = computed((): { label: string; items: CommandId[] }[] => [
  {
    label: 'Arquivo',
    items: [
      'project.open',
      'files.quickOpen',
      'files.openPath',
      'files.recent',
      'files.clearRecent',
      'editor.save',
      'editor.close',
      'project.close',
      ...(props.mainWindow ? ['window.new' as const] : []),
    ],
  },
  {
    label: 'Editar',
    items: [
      'edit.copy',
      'edit.cut',
      'edit.paste',
      'settings.open',
      'settings.ai',
    ],
  },
  {
    label: 'Exibir',
    items: [
      'git.toggle',
      'terminal.toggle',
      'git.openCommit',
      'search.workspace',
      'ai.toggle',
    ],
  },
  { label: 'Sobre', items: [] },
])

const id = useId()
const root = ref<HTMLElement>()
const top = ref(0)
const opened = ref<number>()
let origin: HTMLElement | null = null
const entries = computed(() =>
  opened.value === undefined
    ? []
    : groups.value[opened.value].items.map((command) => ({
        command,
        ...props.registry.describe(command),
      })),
)
const about = computed(() => props.registry.describe('about.open'))

function inside(target: EventTarget | null): target is HTMLElement {
  return (
    target instanceof globalThis.HTMLElement &&
    Boolean(root.value?.contains(target))
  )
}

function remember(target: EventTarget | null) {
  if (inside(target)) return
  origin = target instanceof globalThis.HTMLElement ? target : null
  emit('origin', origin)
}

function trigger(index: number) {
  return root.value?.querySelector<HTMLElement>(`[data-menu="${index}"]`)
}

function itemButtons() {
  return Array.from(
    root.value?.querySelectorAll<HTMLElement>('[data-command]') ?? [],
  )
}

function focusTop(index: number) {
  top.value = index
  trigger(index)?.focus()
}

function expand(index: number, end = false) {
  top.value = index
  opened.value = index
  void nextTick(() =>
    itemButtons()
      .at(end ? -1 : 0)
      ?.focus(),
  )
}

function focusFromWorkbench() {
  remember(globalThis.document.activeElement)
  expand(0)
}

defineExpose({ focusFromWorkbench })

function dismiss(restore = false) {
  if (restore) {
    if (origin?.isConnected) origin.focus()
    else focusTop(top.value)
  }
  opened.value = undefined
  origin = null
  emit('dismissed')
}

function closeOnBlur() {
  dismiss()
}
function closeOnPointer(event: PointerEvent) {
  if (!inside(event.target)) dismiss()
}

onMounted(() => {
  globalThis.window.addEventListener('blur', closeOnBlur)
  globalThis.document.addEventListener('pointerdown', closeOnPointer, true)
})
onBeforeUnmount(() => {
  globalThis.window.removeEventListener('blur', closeOnBlur)
  globalThis.document.removeEventListener('pointerdown', closeOnPointer, true)
})

function activate(command: CommandId) {
  if (!props.registry.canExecute(command)) return
  const edit = command.startsWith('edit.')
  if (edit && origin?.isConnected) origin.focus()
  else focusTop(top.value)
  opened.value = undefined
  props.registry.execute(command)
  origin = null
  emit('dismissed')
}

function onFocusIn(event: FocusEvent) {
  if (opened.value === undefined && event.relatedTarget)
    remember(event.relatedTarget)
}

function onFocusOut(event: FocusEvent) {
  if (!inside(event.relatedTarget)) {
    // A command may restore focus synchronously before consuming the selection.
    void nextTick(() => {
      if (!inside(globalThis.document.activeElement)) dismiss()
    })
  }
}

function openMenu(index: number) {
  if (!origin) remember(globalThis.document.activeElement)
  top.value = index
  if (!groups.value[index].items.length) activate('about.open')
  else if (opened.value === index) dismiss(true)
  else expand(index)
}

function onKey(event: KeyboardEvent) {
  if (ignoreShortcut(event)) return
  const group = top.value
  const fromItem = (event.target as Element).hasAttribute('data-command')
  const buttons = itemButtons()
  switch (event.key) {
    case 'ArrowLeft':
    case 'ArrowRight': {
      const direction = event.key === 'ArrowLeft' ? -1 : 1
      const count = groups.value.length
      const index = (group + direction + count) % count
      if (opened.value !== undefined && groups.value[index].items.length)
        expand(index)
      else {
        opened.value = undefined
        focusTop(index)
      }
      break
    }
    case 'ArrowUp':
    case 'ArrowDown': {
      const up = event.key === 'ArrowUp'
      if (!groups.value[group].items.length) return
      if (!fromItem) expand(group, up)
      else {
        const direction = up ? -1 : 1
        const index = buttons.findIndex((button) => button === event.target)
        buttons[(index + direction + buttons.length) % buttons.length]?.focus()
      }
      break
    }
    case 'Home':
    case 'End': {
      const end = event.key === 'End'
      if (fromItem) buttons.at(end ? -1 : 0)?.focus()
      else focusTop(end ? groups.value.length - 1 : 0)
      break
    }
    case 'Escape':
      if (opened.value === undefined) return
      dismiss(true)
      break
    case 'Tab':
      if (!fromItem) return
      // Return to the menubar so Tab continues in document order.
      opened.value = undefined
      focusTop(group)
      return
    default:
      return
  }
  event.preventDefault()
  event.stopPropagation()
}
</script>

<template>
  <div
    ref="root"
    class="menu-bar"
    role="menubar"
    aria-label="Menu do ArP"
    @focusin="onFocusIn"
    @focusout="onFocusOut"
    @keydown="onKey"
  >
    <div
      v-for="(group, index) in groups"
      :key="group.label"
      class="menu-group"
      role="none"
    >
      <button
        type="button"
        role="menuitem"
        :data-menu="index"
        :aria-label="group.label"
        :tabindex="index === top ? 0 : -1"
        :aria-haspopup="group.items.length ? 'menu' : undefined"
        :aria-expanded="group.items.length ? opened === index : undefined"
        :aria-controls="
          group.items.length && opened === index ? `${id}-${index}` : undefined
        "
        :aria-disabled="!group.items.length && about.reason ? true : undefined"
        :title="
          !group.items.length
            ? registry.describe('about.open').reason
            : undefined
        "
        @pointerdown="remember(root?.ownerDocument.activeElement ?? null)"
        @mousedown.prevent
        @focus="top = index"
        @click="openMenu(index)"
      >
        {{ group.label }}
      </button>
      <div
        v-if="group.items.length && opened === index"
        :id="`${id}-${index}`"
        class="menu-items"
        role="menu"
        :aria-label="group.label"
      >
        <button
          v-for="{ command, label, shortcut, reason } in entries"
          :key="command"
          type="button"
          role="menuitem"
          tabindex="-1"
          :data-command="command"
          :aria-disabled="Boolean(reason) || undefined"
          :aria-keyshortcuts="shortcut"
          :aria-describedby="reason ? `${id}-${command}-reason` : undefined"
          @mousedown.prevent
          @click="activate(command)"
        >
          <span>{{ label }}</span>
          <kbd v-if="shortcut">{{ shortcut }}</kbd>
          <span
            v-if="reason"
            :id="`${id}-${command}-reason`"
            class="menu-reason"
            >{{ reason }}</span
          >
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.menu-bar,
.menu-group {
  display: flex;
  flex: none;
}
.menu-group {
  position: relative;
}
.menu-bar button {
  background: transparent;
  border-color: transparent;
  white-space: nowrap;
}
.menu-bar [aria-expanded='true'] {
  background: var(--arp-surface-raised);
}
.menu-items {
  position: absolute;
  z-index: 5;
  top: 100%;
  inset-inline-start: 0;
  display: grid;
  width: max-content;
  max-height: calc(100vh - 52px);
  overflow-y: auto;
  padding: 4px;
  border: 1px solid var(--arp-line);
  border-radius: 6px;
  background: var(--arp-surface);
  box-shadow: 0 8px 24px #0008;
}
.menu-items button {
  display: grid;
  grid-template-columns: 1fr auto;
  gap: 2px 24px;
  text-align: start;
}
.menu-items [aria-disabled='true'] {
  color: var(--arp-muted);
  cursor: default;
}
.menu-items kbd {
  color: var(--arp-muted);
  font-size: 11px;
}
.menu-reason {
  grid-column: 1 / -1;
  font-size: 11px;
}
</style>
