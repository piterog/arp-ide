<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { isAppError, type FileReadResult } from '../../shared/contracts/poc'
import { createReadOnlyComparison } from './monaco'

const props = defineProps<{
  workspaceId: string
  initialPath: string
  secondPath?: string
  dirtyPaths?: string[]
}>()
const first = ref(props.initialPath)
const second = ref(props.secondPath ?? '')
const host = ref<HTMLElement>()
const paths = ref<[string, string]>()
const errorMessage = ref('')
const loading = ref(false)
let generation = 0
let comparison: { dispose(): void } | undefined

async function compareFiles() {
  const left = first.value
  const right = second.value
  if (!left || !right) return
  const current = ++generation
  loading.value = true
  errorMessage.value = ''
  try {
    const [a, b] = await Promise.all(
      [left, right].map((path) =>
        invoke<FileReadResult>('file_read', {
          workspaceId: props.workspaceId,
          path,
        }),
      ),
    )
    if (current !== generation) return
    comparison?.dispose()
    comparison = undefined
    paths.value = [a.revision.path, b.revision.path]
    await nextTick()
    if (current !== generation || !host.value) return
    comparison = createReadOnlyComparison(host.value, a.text, b.text)
  } catch (error) {
    if (current !== generation) return
    comparison?.dispose()
    comparison = undefined
    paths.value = undefined
    errorMessage.value = isAppError(error)
      ? error.message
      : 'Não foi possível ler os arquivos para comparação.'
  } finally {
    if (current === generation) loading.value = false
  }
}

function close() {
  generation++
  comparison?.dispose()
  comparison = undefined
  paths.value = undefined
  loading.value = false
  errorMessage.value = ''
}
onMounted(() => {
  if (props.secondPath) void compareFiles()
})
onBeforeUnmount(close)
</script>

<template>
  <section aria-label="Comparar dois arquivos" class="file-comparison">
    <form @submit.prevent="compareFiles">
      <label
        >Primeiro arquivo <input v-model="first" data-testid="compare-first"
      /></label>
      <label
        >Segundo arquivo <input v-model="second" data-testid="compare-second"
      /></label>
      <button type="submit" :disabled="!first || !second">
        Comparar arquivos
      </button>
      <button type="button" @click="close">Limpar comparação</button>
    </form>
    <p v-if="loading" role="status">Lendo arquivos…</p>
    <p v-if="errorMessage" role="alert">{{ errorMessage }}</p>
    <template v-if="paths">
      <p v-if="paths.some((path) => dirtyPaths?.includes(path))" role="note">
        Há edições não salvas. A comparação mostra as versões em disco.
      </p>
      <p>
        {{ paths[0] }} ↔ {{ paths[1] }} — somente leitura, conteúdo salvo no
        disco
      </p>
      <div ref="host" class="comparison-host" data-testid="file-comparison" />
    </template>
  </section>
</template>

<style scoped>
.file-comparison form {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}
.comparison-host {
  height: clamp(210px, 48vh, 720px);
  min-width: 0;
  border: 1px solid #777;
}
</style>
