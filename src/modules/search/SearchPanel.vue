<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { SearchMatch, SearchQuery } from '../../shared/contracts/poc'
import { closeSearch, consumeSearch, searchMessage } from './stream'
const props = defineProps<{ workspaceId: string }>()
const emit = defineEmits<{ open: [result: SearchMatch] }>()
const pattern = ref('')
const regex = ref(false)
const extensions = ref('')
const excludes = ref('')
const results = ref<SearchMatch[]>([])
const page = ref(0)
const visible = computed(() =>
  results.value.slice(page.value * 200, (page.value + 1) * 200),
)
const feedback = ref('')
const busy = ref(false)
let current: string | undefined
let disposed = false
let controller: InstanceType<typeof globalThis.AbortController> | undefined
const split = (value: string) =>
  value
    .split(',')
    .map((v) => v.trim())
    .filter(Boolean)
async function cancel() {
  if (current) {
    try {
      await invoke('search_cancel', {
        workspaceId: props.workspaceId,
        searchId: current,
      })
    } catch (error) {
      feedback.value = searchMessage(error)
    }
  }
}
async function search() {
  if (busy.value || !pattern.value.trim()) return
  busy.value = true
  results.value = []
  page.value = 0
  feedback.value = ''
  controller = new globalThis.AbortController()
  const query: SearchQuery = {
    pattern: pattern.value,
    regex: regex.value,
    extensions: split(extensions.value),
    excludes: split(excludes.value),
  }
  let bytes = 0
  try {
    current = await invoke<string>('search_start', {
      workspaceId: props.workspaceId,
      query,
    })
    if (disposed) return
    await consumeSearch(
      props.workspaceId,
      current,
      controller.signal,
      async (payload) => {
        if (payload.type === 'match') {
          bytes +=
            new globalThis.TextEncoder().encode(payload.result.text).length +
            payload.result.path.length
          if (bytes > 4 * 1024 * 1024)
            throw new Error(
              'A lista atingiu 4 MiB. Resultados parciais preservados; refine a busca.',
            )
          results.value.push(payload.result)
          await nextTick()
        }
        if (payload.type === 'finished')
          feedback.value =
            payload.status === 'succeeded'
              ? `${payload.count} ocorrência(s).`
              : `${searchMessage(payload.error)}${payload.diagnostic ? ` ${payload.diagnostic}` : ''}`
      },
    )
  } catch (error) {
    if (!disposed) feedback.value = searchMessage(error)
  } finally {
    if (current) {
      try {
        await closeSearch(props.workspaceId, current)
      } catch (error) {
        if (!disposed) feedback.value = searchMessage(error)
      }
    }
    current = undefined
    busy.value = false
  }
}
onBeforeUnmount(() => {
  disposed = true
  controller?.abort()
  if (current)
    void closeSearch(props.workspaceId, current).catch((error: unknown) =>
      globalThis.console.error(searchMessage(error)),
    )
})
</script>
<template>
  <section aria-label="Busca">
    <h2>Busca no workspace</h2>
    <form @submit.prevent="search">
      <label
        >Texto
        <input v-model="pattern" data-testid="search-query" :disabled="busy"
      /></label>
      <label
        ><input v-model="regex" type="checkbox" :disabled="busy" /> Expressão
        regular</label
      >
      <label
        >Extensões
        <input v-model="extensions" placeholder="php, js" :disabled="busy"
      /></label>
      <label
        >Excluir
        <input
          v-model="excludes"
          placeholder="vendor/**, **/generated.php"
          :disabled="busy"
      /></label>
      <button data-testid="search-start" :disabled="busy || !pattern.trim()">
        Pesquisar
      </button>
      <button v-if="busy" type="button" @click="cancel">Cancelar busca</button>
    </form>
    <p role="status">{{ feedback }}</p>
    <p v-if="results.length">
      {{ results.length }} linha(s) encontrada(s). Página {{ page + 1 }}.
    </p>
    <button v-if="page > 0" @click="page--">Anterior</button>
    <button v-if="(page + 1) * 200 < results.length" @click="page++">
      Próxima
    </button>
    <ul class="search-results">
      <li
        v-for="(result, index) in visible"
        :key="`${result.path}:${result.line}:${index}`"
      >
        <button @click="emit('open', result)">
          {{ result.path }}:{{ result.line }}
        </button>
        <pre>{{ result.text }}</pre>
      </li>
    </ul>
  </section>
</template>
<style scoped>
.search-results {
  max-height: 350px;
  overflow: auto;
}
pre {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
