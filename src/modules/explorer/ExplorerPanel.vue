<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { isAppError } from '../../shared/contracts/poc'
import { fileIcon } from './fileIcons'
import type {
  Entry,
  EntryList,
  OpenTarget,
} from '../../shared/contracts/workbench'

const props = defineProps<{
  workspaceId: string
  activePath: string | null
  trusted?: boolean
  openPaths?: string[]
  list?: (path?: string) => Promise<EntryList>
  create?: (
    parent: string | undefined,
    name: string,
    kind: Entry['kind'],
  ) => Promise<Entry>
}>()
const emit = defineEmits<{
  open: [target: OpenTarget]
  compare: [left: string, right: string]
}>()

type Folder = {
  result?: EntryList
  loading: boolean
  error?: string
}
type TreeRow =
  | {
      kind: 'entry'
      entry: Entry
      level: number
      position: number
      size: number
    }
  | {
      kind: 'status'
      path: string
      level: number
      message: string
      error: boolean
    }

const root = ''
const folders = ref(new Map<string, Folder>())
const expanded = ref(new Set<string>())
const selected = ref<string>()
const comparison = ref<string>()
const tree = ref<HTMLElement>()
const refreshButton = ref<globalThis.HTMLButtonElement>()
const panel = ref<HTMLElement>()
const nameInput = ref<globalThis.HTMLInputElement>()
const creation = ref<{
  kind: Entry['kind']
  folder: string
  parent: string
  name: string
}>()
const creating = ref(false)
const creationError = ref('')
const creationNotice = ref('')
let generation = 0

function parent(path: string) {
  return path.slice(0, Math.max(0, path.lastIndexOf('/')))
}

function name(path: string) {
  return path.slice(path.lastIndexOf('/') + 1)
}

const rows = computed(() => {
  const result: TreeRow[] = []
  if (!props.list && props.openPaths) {
    for (const [index, path] of props.openPaths.entries())
      result.push({
        kind: 'entry',
        entry: { path, kind: 'file' },
        level: 1,
        position: index + 1,
        size: props.openPaths.length,
      })
    return result
  }
  function addFolder(path: string, level: number) {
    const folder = folders.value.get(path)
    if (!folder) return
    const entries = folder.result?.entries ?? []
    for (const [index, entry] of entries.entries()) {
      result.push({
        kind: 'entry',
        entry,
        level,
        position: index + 1,
        size: entries.length,
      })
      if (entry.kind === 'directory' && expanded.value.has(entry.path))
        addFolder(entry.path, level + 1)
    }
    function status(message: string, error = false) {
      result.push({ kind: 'status', path, level, message, error })
    }
    if (folder.loading) status('Carregando…')
    if (folder.error) status(folder.error, true)
    if (folder.result?.truncated)
      status('Limite atingido. A lista está incompleta.')
    else if (
      folder.result &&
      !entries.length &&
      !folder.loading &&
      !folder.error
    )
      status(path ? 'Pasta vazia.' : 'Projeto vazio.')
  }
  addFolder(root, 1)
  return result
})
const visibleEntries = computed(() =>
  rows.value.flatMap((row) => (row.kind === 'entry' ? [row.entry] : [])),
)
const selectedEntry = computed(() =>
  visibleEntries.value.find((entry) => entry.path === selected.value),
)
const refreshPath = computed(() =>
  selectedEntry.value?.kind === 'directory'
    ? selectedEntry.value.path
    : parent(selectedEntry.value?.path ?? root),
)

async function load(path: string, replacePending = false) {
  const list = props.list
  if (!list || (!replacePending && folders.value.get(path)?.loading)) return
  const epoch = generation
  const previous = folders.value.get(path)?.result
  folders.value.set(path, { loading: true, result: previous })
  const pending = folders.value.get(path)
  try {
    const result = await list(path || undefined)
    if (epoch !== generation || folders.value.get(path) !== pending) return
    if (previous && !result.truncated) {
      const current = new Map(
        result.entries.map((entry) => [entry.path, entry.kind]),
      )
      for (const entry of previous.entries) {
        if (current.get(entry.path) === entry.kind) continue
        for (const cached of folders.value.keys()) {
          if (cached === entry.path || cached.startsWith(`${entry.path}/`)) {
            folders.value.delete(cached)
            expanded.value.delete(cached)
          }
        }
        if (
          comparison.value === entry.path ||
          comparison.value?.startsWith(`${entry.path}/`)
        )
          comparison.value = undefined
      }
    }
    folders.value.set(path, { loading: false, result })
  } catch (error) {
    if (epoch !== generation || folders.value.get(path) !== pending) return
    folders.value.set(path, {
      loading: false,
      result: previous,
      error:
        isAppError(error) || error instanceof Error
          ? error.message
          : 'Falha ao listar a pasta.',
    })
  }
}

async function beginCreation(kind: Entry['kind']) {
  if (!props.trusted || !props.create || creating.value) return
  const folder = refreshPath.value
  creation.value = { kind, folder, parent: folder, name: '' }
  creationNotice.value = ''
  creationError.value = ''
  await nextTick()
  nameInput.value?.focus()
}

function cancelCreation() {
  if (creating.value) return
  creation.value = undefined
  creationError.value = ''
}

async function submitCreation() {
  const input = creation.value
  const create = props.create
  if (!input?.name || !create || !props.trusted || creating.value) return
  const { kind, parent, name } = input
  const epoch = generation
  creating.value = true
  creationNotice.value = ''
  creationError.value = ''
  try {
    const entry = await create(parent || undefined, name, kind)
    if (epoch !== generation) return
    creation.value = undefined
    creationNotice.value =
      entry.kind === 'directory'
        ? `Pasta criada: ${entry.path}`
        : `Arquivo criado: ${entry.path}`
    if (parent) expanded.value.add(parent)
    await load(parent, true)
    if (epoch !== generation || !props.trusted) return
    if (entry.kind === 'file') activate(entry)
    else selected.value = entry.path
  } catch (error) {
    if (epoch === generation)
      creationError.value =
        isAppError(error) || error instanceof Error
          ? error.message
          : 'Falha ao criar a entrada.'
  } finally {
    if (epoch === generation) creating.value = false
  }
}

function changeExpansion(path: string, open: boolean) {
  if (!open) {
    expanded.value.delete(path)
    return
  }
  expanded.value.add(path)
  const folder = folders.value.get(path)
  if (!folder?.result || folder.error) void load(path)
}

function refresh(path: string) {
  // Expand the target so the refreshed contents or error are visible.
  if (path) expanded.value.add(path)
  void load(path)
}

function activate(entry: Entry) {
  selected.value = entry.path
  if (entry.kind === 'directory')
    changeExpansion(entry.path, !expanded.value.has(entry.path))
  else
    emit('open', {
      workspaceId: props.workspaceId,
      path: entry.path,
      origin: 'explorer',
      focus: true,
    })
}

function compare(entry: Entry) {
  if (entry.kind !== 'file') return
  if (comparison.value && comparison.value !== entry.path) {
    emit('compare', comparison.value, entry.path)
    comparison.value = undefined
  } else {
    comparison.value = comparison.value ? undefined : entry.path
  }
}

async function focus(path = selected.value) {
  selected.value = path
  await nextTick()
  const item = Array.from(
    tree.value?.querySelectorAll<HTMLElement>('[role="treeitem"]') ?? [],
  ).find((element) => element.dataset.path === path)
  const target = item ?? refreshButton.value ?? panel.value
  target?.focus()
}
defineExpose({ focus })

function onKey(event: KeyboardEvent, entry: Entry) {
  if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return
  const entries = visibleEntries.value
  const index = entries.indexOf(entry)
  let target: Entry | undefined
  switch (event.key) {
    case 'ArrowDown':
      target = entries[index + 1]
      break
    case 'ArrowUp':
      target = entries[index - 1]
      break
    case 'Home':
      target = entries[0]
      break
    case 'End':
      target = entries.at(-1)
      break
    case 'ArrowRight':
      if (entry.kind === 'directory') {
        if (!expanded.value.has(entry.path)) changeExpansion(entry.path, true)
        else if (parent(entries[index + 1]?.path ?? root) === entry.path)
          target = entries[index + 1]
      }
      break
    case 'ArrowLeft':
      if (entry.kind === 'directory' && expanded.value.has(entry.path))
        changeExpansion(entry.path, false)
      else
        target = entries.find(
          (candidate) => candidate.path === parent(entry.path),
        )
      break
    case 'Enter':
      activate(entry)
      break
    case 'F5':
      refresh(refreshPath.value)
      break
    case ' ':
      if (entry.kind === 'file') compare(entry)
      else activate(entry)
      break
    default:
      return
  }
  event.preventDefault()
  if (target) void focus(target.path)
}

watch(
  visibleEntries,
  (entries) => {
    if (
      !props.list &&
      comparison.value &&
      !props.openPaths?.includes(comparison.value)
    )
      comparison.value = undefined
    if (entries.some((entry) => entry.path === selected.value)) return
    const focused = tree.value?.contains(globalThis.document.activeElement)
    selected.value = focused ? entries[0]?.path : undefined
    if (focused) void focus()
  },
  { immediate: true },
)
watch(
  [() => props.workspaceId, () => Boolean(props.list)],
  () => {
    generation++
    folders.value.clear()
    expanded.value.clear()
    selected.value = props.list ? undefined : props.openPaths?.[0]
    comparison.value = undefined
    creation.value = undefined
    creating.value = false
    creationNotice.value = ''
    creationError.value = ''
    if (props.list) void load(root)
  },
  { immediate: true },
)
watch(
  () => props.trusted,
  (trusted) => {
    if (!trusted) creation.value = undefined
  },
)
onBeforeUnmount(() => {
  generation++
})
</script>

<template>
  <section
    ref="panel"
    class="explorer"
    aria-label="Explorador do projeto"
    tabindex="-1"
  >
    <header class="explorer-toolbar">
      <h2>{{ !list && openPaths ? 'Arquivos abertos' : 'Explorador' }}</h2>
      <div v-if="list" class="explorer-actions">
        <button
          v-if="trusted && create"
          type="button"
          aria-label="Novo arquivo"
          title="Novo arquivo"
          :disabled="creating"
          @click="beginCreation('file')"
        >
          <svg
            aria-hidden="true"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M8 13.5H2.5v-12h6.2L12 4.8v3M8.5 1.5V5H12m.5 4v6m-3-3h6" />
          </svg>
        </button>
        <button
          v-if="trusted && create"
          type="button"
          aria-label="Nova pasta"
          title="Nova pasta"
          :disabled="creating"
          @click="beginCreation('directory')"
        >
          <svg
            aria-hidden="true"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path
              d="M8 13.5H2.5a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h3.7l1.5 1.7h5.8a1 1 0 0 1 1 1V8m-2 1v6m-3-3h6"
            />
          </svg>
        </button>
        <button
          ref="refreshButton"
          type="button"
          aria-label="Atualizar projeto"
          title="Atualizar projeto"
          :aria-disabled="folders.get(root)?.loading || undefined"
          @click="refresh(root)"
        >
          <svg
            aria-hidden="true"
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <path d="M13.5 6a5.8 5.8 0 1 0-.6 5M13.5 2.7v3.5H10" />
          </svg>
        </button>
      </div>
    </header>
    <form
      v-if="creation && trusted && create"
      class="explorer-form"
      @submit.prevent="submitCreation"
      @keydown.esc.stop.prevent="cancelCreation"
    >
      <label>
        Nome da entrada
        <input
          ref="nameInput"
          v-model="creation.name"
          type="text"
          required
          :disabled="creating"
        />
      </label>
      <label>
        Local de criação
        <select v-model="creation.parent" :disabled="creating">
          <option value="">Raiz do projeto</option>
          <option v-if="creation.folder" :value="creation.folder">
            {{ creation.folder }}
          </option>
        </select>
      </label>
      <div class="explorer-actions">
        <button type="submit" :disabled="creating || !creation.name">
          {{ creation.kind === 'directory' ? 'Criar pasta' : 'Criar arquivo' }}
        </button>
        <button type="button" :disabled="creating" @click="cancelCreation">
          Cancelar
        </button>
      </div>
    </form>
    <p v-if="creationError" role="alert" class="explorer-status">
      {{ creationError }}
    </p>
    <p v-if="creationNotice" role="status" class="explorer-status">
      {{ creationNotice }}
    </p>
    <p v-if="!list && !openPaths" class="explorer-status">
      Árvore de arquivos indisponível.
    </p>
    <p v-else-if="!list && !openPaths?.length" class="explorer-status">
      Use a busca ou digite um caminho para abrir o primeiro arquivo.
    </p>
    <template v-else>
      <div
        ref="tree"
        role="tree"
        aria-label="Arquivos do projeto"
        aria-keyshortcuts="F5"
        class="explorer-tree"
      >
        <template
          v-for="row in rows"
          :key="
            row.kind === 'entry'
              ? row.entry.path
              : `status:${row.path}:${row.message}`
          "
        >
          <div
            v-if="row.kind === 'entry'"
            role="treeitem"
            :aria-level="row.level"
            :aria-posinset="row.position"
            :aria-setsize="row.size"
            :aria-expanded="
              row.entry.kind === 'directory'
                ? expanded.has(row.entry.path)
                : undefined
            "
            :aria-selected="selected === row.entry.path"
            :aria-current="activePath === row.entry.path ? 'true' : undefined"
            :data-path="row.entry.path"
            :data-comparison="comparison === row.entry.path || undefined"
            :tabindex="
              (selected ?? visibleEntries[0]?.path) === row.entry.path ? 0 : -1
            "
            :title="row.entry.path"
            :style="{
              paddingInlineStart: `calc(0.5rem + min(${row.level - 1}, 16) * 0.75rem)`,
            }"
            class="explorer-entry"
            :class="{ ignored: row.entry.ignored }"
            @focus="selected = row.entry.path"
            @click="activate(row.entry)"
            @keydown="onKey($event, row.entry)"
          >
            <svg
              class="explorer-chevron"
              aria-hidden="true"
              viewBox="0 0 16 16"
              fill="none"
              stroke="currentColor"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path
                v-if="row.entry.kind === 'directory'"
                :d="
                  expanded.has(row.entry.path) ? 'M4 6l4 4 4-4' : 'M6 4l4 4-4 4'
                "
              />
            </svg>
            <img
              class="explorer-icon"
              :src="
                fileIcon(
                  row.entry.path,
                  row.entry.kind,
                  expanded.has(row.entry.path),
                )
              "
              alt=""
            />
            <span class="explorer-name"
              >{{ list ? name(row.entry.path) : row.entry.path
              }}<span v-if="row.entry.ignored" class="explorer-hidden-text"
                >, ignorado</span
              ></span
            >
            <span
              v-if="comparison === row.entry.path"
              class="explorer-mark"
              aria-label="Selecionado para comparar"
            />
          </div>
          <p
            v-else
            :role="row.error ? 'alert' : 'status'"
            class="explorer-status"
            :style="{
              paddingInlineStart: `calc(1rem + min(${row.level - 1}, 16) * 0.75rem)`,
            }"
          >
            {{ row.message }}
          </p>
        </template>
      </div>
      <div class="explorer-comparison">
        <button
          v-if="selectedEntry?.kind === 'file'"
          type="button"
          @click="compare(selectedEntry)"
        >
          {{
            comparison && comparison !== selectedEntry.path
              ? 'Comparar arquivos'
              : comparison
                ? 'Desmarcar arquivo'
                : 'Selecionar para comparar'
          }}
        </button>
        <button
          v-if="comparison && comparison !== selectedEntry?.path"
          type="button"
          @click="comparison = undefined"
        >
          Limpar seleção
        </button>
        <p v-if="comparison" role="status" :title="comparison">
          Comparar com {{ comparison }}
        </p>
      </div>
    </template>
  </section>
</template>

<style scoped>
.explorer {
  color: #cbd5dc;
  min-width: 0;
}
.explorer-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.35rem 0.5rem 0.35rem 0.75rem;
}
.explorer-toolbar h2 {
  margin: 0;
  color: #e0e8ec;
  font-size: 0.78rem;
  font-weight: 650;
}
.explorer-actions {
  display: flex;
  gap: 0.2rem;
}
.explorer-form {
  display: grid;
  gap: 0.4rem;
  margin: 0.2rem 0.6rem 0.45rem;
  min-width: 0;
}
.explorer-form label {
  display: grid;
  gap: 0.16rem;
  min-width: 0;
  font-size: 0.75rem;
}
.explorer-form input,
.explorer-form select {
  min-width: 0;
  padding: 0.24rem;
  border: 1px solid #3e565d;
  border-radius: 4px;
  background: #192529;
  color: #dce7ec;
  font: inherit;
}
.explorer button {
  margin: 0;
  padding: 0.25rem;
  border: 1px solid transparent;
  border-radius: 4px;
  background: transparent;
  color: #bfd2dc;
  font: inherit;
  font-size: 0.75rem;
  cursor: pointer;
}
.explorer button:hover {
  color: #e8f4f4;
  background: #203236;
}
.explorer button[aria-disabled='true'] {
  opacity: 0.6;
  cursor: wait;
}
.explorer-toolbar button svg,
.explorer-icon,
.explorer-chevron {
  display: block;
  flex: 0 0 auto;
  width: 0.92rem;
  height: 0.92rem;
}
.explorer-entry {
  display: flex;
  align-items: center;
  gap: 0.3rem;
  min-height: 1.56rem;
  padding-inline-end: 0.65rem;
  font-size: 0.82rem;
  cursor: pointer;
}
.explorer-entry:hover,
.explorer-entry[aria-selected='true'] {
  background: #1a292e;
}
.explorer-entry[aria-current='true'] {
  background: #1a3738;
  color: #c2f5e9;
}
.explorer button:focus-visible,
.explorer-form input:focus-visible,
.explorer-form select:focus-visible,
.explorer-entry:focus-visible {
  outline: 1px solid #69c9b7;
  outline-offset: -1px;
}
.explorer-entry.ignored .explorer-icon,
.explorer-entry.ignored .explorer-name {
  opacity: 0.5;
}
.explorer-hidden-text {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
.explorer-chevron {
  width: 0.78rem;
  color: #91a6b0;
}
.explorer-name,
.explorer-comparison p {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.explorer-mark {
  flex: 0 0 auto;
  width: 0.37rem;
  height: 0.37rem;
  margin-inline-start: auto;
  border-radius: 50%;
  background: #69c9b7;
}
.explorer-comparison {
  position: sticky;
  bottom: 0;
  background: var(--arp-surface);
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 0 0.4rem;
  padding-inline: 0.5rem;
}
.explorer-comparison p {
  flex-basis: 100%;
  margin: 0.15rem 0.25rem 0.25rem;
  color: #8fd7c9;
  font-size: 0.75rem;
}
.explorer-status {
  margin: 0.25rem 0.75rem;
  color: #9aafba;
  font-size: 0.75rem;
}
.explorer-status[role='alert'] {
  color: #f5ad9f;
}
</style>
