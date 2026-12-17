<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useId, watch } from 'vue'
import type {
  OpenTarget,
  RecentFile,
  TabState,
} from '../../shared/contracts/workbench'
import { searchMessage } from './stream'
import { validPath } from '../editor/documents'

type FileFinder = (
  query: string,
  signal: InstanceType<typeof globalThis.AbortController>['signal'],
) => Promise<{ paths: string[]; truncated: boolean }>

type FileResult = TabState & RecentFile & { closed?: boolean }

const props = defineProps<{
  workspaceId: string
  mode?: 'tabs' | 'recent' | 'path'
  tabs: readonly TabState[]
  find?: FileFinder
  recent?: readonly RecentFile[]
}>()

const emit = defineEmits<{ open: [target: OpenTarget]; path: []; close: [] }>()

const id = useId()
const dialog = ref<InstanceType<typeof globalThis.HTMLDialogElement>>()
const input = ref<HTMLElement>()
const query = ref('')
const term = computed(() => query.value.trim())
const manualMode = computed(() => props.mode === 'path')
const path = ref('')
const manualError = ref('')
const manualInput = ref<HTMLElement>()
const recentMode = computed(() => props.recent !== undefined)
const title = computed(() =>
  manualMode.value
    ? 'Abrir por caminho relativo'
    : recentMode.value
      ? 'Arquivos recentes'
      : 'Abertura rápida',
)
const filterLabel = computed(() => {
  if (recentMode.value) return 'Filtrar arquivos recentes'
  return props.find ? 'Buscar arquivos e abas' : 'Filtrar abas abertas'
})
const selectedPath = ref<string>()
const matches = ref<string[]>([])
const truncated = ref(false)
const pending = ref(false)
const error = ref('')
const resultLimit = 100

const results = computed(() => {
  const needle = term.value.toLowerCase()
  const byPath = new Map<string, FileResult>()
  if (props.recent) {
    const tabsByPath = new Map(props.tabs.map((tab) => [tab.path, tab]))
    for (const file of props.recent) {
      if (byPath.has(file.path) || !file.path.toLowerCase().includes(needle))
        continue
      const tab = tabsByPath.get(file.path)
      byPath.set(file.path, {
        ...file,
        dirty: tab?.dirty ?? false,
        closed: !tab,
      })
    }
    return [...byPath.values()]
  }

  for (const tab of [...props.tabs].reverse()) {
    if (tab.path.toLowerCase().includes(needle)) byPath.set(tab.path, tab)
  }
  for (const path of matches.value) {
    if (!byPath.has(path)) byPath.set(path, { path, dirty: false })
  }
  return [...byPath.values()]
})

const visible = computed(() => results.value.slice(0, resultLimit))

const activeIndex = computed(() => {
  if (!visible.value.length) return -1
  return Math.max(
    0,
    visible.value.findIndex((item) => item.path === selectedPath.value),
  )
})

const feedback = computed(() => {
  if (error.value) return error.value
  if (pending.value) return 'Buscando arquivos…'
  if (truncated.value || results.value.length > resultLimit) {
    return 'Há mais resultados. Refine a busca.'
  }
  if (visible.value.length) return ''
  if (term.value) return 'Nenhum resultado.'
  if (recentMode.value) return 'Nenhum arquivo recente.'
  return props.find ? 'Digite o nome de um arquivo.' : 'Nenhuma aba aberta.'
})

watch(
  () => [props.workspaceId, term.value, recentMode.value, props.find] as const,
  ([, query, recent, find], _, onCleanup) => {
    selectedPath.value = undefined
    matches.value = []
    truncated.value = false
    error.value = ''
    pending.value = Boolean(!recent && query && find)
    if (recent || !query || !find) return

    const controller = new globalThis.AbortController()
    const timer = globalThis.setTimeout(async () => {
      try {
        const result = await find(query, controller.signal)
        if (controller.signal.aborted) return
        matches.value = result.paths
        truncated.value = result.truncated
      } catch (reason) {
        if (!controller.signal.aborted) error.value = searchMessage(reason)
      } finally {
        if (!controller.signal.aborted) pending.value = false
      }
    }, 120)

    onCleanup(() => {
      globalThis.clearTimeout(timer)
      controller.abort()
    })
  },
)

onMounted(() => {
  const modal = dialog.value
  if (!modal) return
  if (typeof modal.showModal === 'function') modal.showModal()
  else modal.open = true
  if (manualMode.value) manualInput.value?.focus()
  else input.value?.focus()
})

watch(manualMode, async (manual) => {
  if (!manual) return
  await nextTick()
  manualInput.value?.focus()
})

function openPath() {
  if (!validPath(path.value)) {
    manualError.value = 'Informe um caminho relativo dentro do projeto.'
    manualInput.value?.focus()
    return
  }
  emit('open', {
    workspaceId: props.workspaceId,
    path: path.value,
    origin: 'manual',
  })
}

function select(result: FileResult) {
  const target: OpenTarget = {
    workspaceId: props.workspaceId,
    path: result.path,
    origin: recentMode.value ? 'session' : 'quick',
    focus: true,
  }
  if (result.closed) {
    if (result.line !== undefined) target.line = result.line
    if (result.column !== undefined) target.column = result.column
  }
  emit('open', target)
}

function handleKeydown(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Escape') {
    event.preventDefault()
    emit('close')
    return
  }
  if (event.target !== input.value) return
  const active = visible.value[activeIndex.value]
  if (!active) return

  if (event.key === 'Enter') {
    event.preventDefault()
    select(active)
    return
  }
  if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') return

  event.preventDefault()
  const offset = event.key === 'ArrowDown' ? 1 : -1
  const length = visible.value.length
  const index = (activeIndex.value + offset + length) % length
  selectedPath.value = visible.value[index].path
  void nextTick(() => {
    globalThis.document
      .getElementById(`${id}-result-${index}`)
      ?.scrollIntoView?.({ block: 'nearest' })
  })
}
</script>

<template>
  <dialog
    ref="dialog"
    class="quick-open"
    :aria-labelledby="`${id}-heading`"
    @cancel.prevent="emit('close')"
    @keydown="handleKeydown"
  >
    <header class="quick-heading">
      <h2 :id="`${id}-heading`">{{ title }}</h2>
      <button
        type="button"
        class="close"
        :aria-label="`Fechar ${title.toLowerCase()}`"
        @click="emit('close')"
      >
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path d="m7 7 10 10M17 7 7 17" />
        </svg>
      </button>
    </header>
    <form v-if="manualMode" @submit.prevent="openPath">
      <label for="relative-file-path">Caminho relativo do arquivo</label>
      <div class="search-field">
        <input
          id="relative-file-path"
          ref="manualInput"
          v-model="path"
          type="text"
          placeholder="src/arquivo.php"
          autocomplete="off"
          spellcheck="false"
          @input="manualError = ''"
        />
      </div>
      <p v-if="manualError" class="feedback" role="alert">{{ manualError }}</p>
      <button type="submit" class="path-action" :disabled="!path.trim()">
        Abrir arquivo
      </button>
    </form>
    <template v-else>
      <div class="search-field">
        <svg aria-hidden="true" viewBox="0 0 24 24">
          <path
            d="M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13Zm4.6-1.9L20 20"
          />
        </svg>
        <input
          ref="input"
          v-model="query"
          type="text"
          role="combobox"
          :aria-label="filterLabel"
          aria-autocomplete="list"
          :aria-controls="`${id}-results`"
          :aria-expanded="visible.length > 0"
          :aria-activedescendant="
            activeIndex < 0 ? undefined : `${id}-result-${activeIndex}`
          "
          :placeholder="
            !recentMode && find ? 'Nome ou caminho do arquivo' : filterLabel
          "
          autocomplete="off"
          spellcheck="false"
        />
      </div>
      <ul
        v-show="visible.length"
        :id="`${id}-results`"
        class="results"
        role="listbox"
        :aria-label="`Resultados de ${title.toLowerCase()}`"
      >
        <li
          v-for="(result, index) in visible"
          :id="`${id}-result-${index}`"
          :key="result.path"
          role="option"
          :aria-selected="index === activeIndex"
          @pointerdown.prevent
          @click="select(result)"
        >
          <svg aria-hidden="true" viewBox="0 0 24 24">
            <path d="M6 3h8l4 4v14H6zM14 3v5h4M9 12h6m-6 4h6" />
          </svg>
          <span>{{ result.path }}</span>
          <span v-if="result.dirty" class="file-status">Alterado</span>
          <span v-else-if="result.closed" class="file-status">Fechado</span>
        </li>
      </ul>
      <p v-show="feedback" class="feedback" role="status" aria-live="polite">
        {{ feedback }}
      </p>
      <button
        v-if="!recentMode"
        class="path-action"
        type="button"
        @click="emit('path')"
      >
        Digitar caminho relativo
      </button>
    </template>
  </dialog>
</template>

<style scoped>
.quick-open {
  width: min(560px, calc(100vw - 32px));
  max-width: none;
  max-height: calc(100vh - 32px);
  box-sizing: border-box;
  margin: clamp(16px, 12vh, 110px) auto auto;
  overflow: auto;
  padding: 12px;
  border: 1px solid var(--arp-line, #343e48);
  border-radius: 10px;
  color-scheme: dark;
  color: var(--arp-text, #dce5eb);
  background: var(--arp-surface, #1d2229);
  box-shadow: 0 18px 52px rgb(0 0 0 / 42%);
  font:
    13px/1.5 system-ui,
    sans-serif;
}

.quick-open::backdrop {
  background: rgb(10 14 18 / 66%);
}

.quick-heading {
  display: flex;
  min-width: 0;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 8px;
}

.quick-heading h2 {
  margin: 0 0 0 3px;
  font-size: 14px;
  font-weight: 650;
}

.quick-open svg {
  width: 17px;
  height: 17px;
  flex: none;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.65;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.close {
  display: grid;
  width: 28px;
  height: 28px;
  place-items: center;
  padding: 0;
  border: 0;
  border-radius: 5px;
  color: var(--arp-muted, #a5b3be);
  background: transparent;
  cursor: pointer;
}

.close:hover {
  background: var(--arp-surface-raised, #252c34);
}

.close:focus-visible,
.search-field:focus-within {
  outline: 2px solid var(--arp-accent, #72e1c8);
  outline-offset: -1px;
}

.search-field {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 10px;
  border: 1px solid var(--arp-line, #343e48);
  border-radius: 6px;
  color: var(--arp-muted, #a5b3be);
  background: var(--arp-bg, #171b20);
}

.search-field input {
  width: 100%;
  min-width: 0;
  padding: 9px 0;
  border: 0;
  outline: 0;
  color: var(--arp-text, #dce5eb);
  background: transparent;
  font: inherit;
}

.path-action {
  margin-top: 8px;
  padding: 4px 10px;
  cursor: pointer;
}

.results {
  max-height: min(320px, 48vh);
  margin: 8px 0 0;
  overflow: auto;
  padding: 0;
  list-style: none;
}

.results li {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 8px;
  padding: 7px 8px;
  border-radius: 5px;
  overflow-wrap: anywhere;
  cursor: pointer;
}

.results li[aria-selected='true'] {
  color: var(--arp-accent, #72e1c8);
  background: #283b3a;
}

.results li:hover {
  background: var(--arp-surface-raised, #252c34);
}

.file-status {
  margin-left: auto;
  padding-left: 5px;
  color: var(--arp-muted, #a5b3be);
  font-size: 11px;
}

.feedback {
  margin: 8px 3px 0;
  color: var(--arp-muted, #a5b3be);
}
</style>
