<script setup lang="ts">
import {
  computed,
  onBeforeUnmount,
  onMounted,
  ref,
  shallowRef,
  watch,
} from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { isAppError } from '../../shared/contracts/poc'
import { watchFile } from '../search/watch'
import type { FileReadResult } from '../../shared/contracts/poc'
import {
  connectLanguageDocument,
  type LanguageConnection,
} from '../language/lsp'
import type {
  FileRevision,
  LineEnding,
  RecoverySnapshot,
} from '../../shared/contracts/poc'
import { createEditorSession, type EditorSession } from './monaco'
import type { OpenTarget } from '../../shared/contracts/workbench'
import type { EditorSettings } from '../settings/editor'

const props = defineProps<{
  workspaceId: string
  revision: FileRevision
  eol: LineEnding
  text: string
  readOnly: boolean
  analysisGeneration?: number
  trusted?: boolean
  recovery?: RecoverySnapshot
  line?: number
  suspended?: boolean
  active?: boolean
  settings?: EditorSettings
  groupedWatch?: boolean
}>()

const emit = defineEmits<{
  cursorChanged: []
  saved: [revision: FileRevision]
  dirty: [dirty: boolean]
  recoveryCleared: []
  compare: [path: string]
  navigate: [target: OpenTarget]
  changed: []
}>()

const host = ref<HTMLElement>()
const session = shallowRef<EditorSession>()
const revision = ref<FileRevision>(props.revision)
const busy = ref(false)
const compare = ref(false)
const restored = ref(false)
const awaitingRecovery = computed(() => !!props.recovery && !restored.value)
let snapshotText = props.recovery?.text
const feedback = ref('')
const version = ref(0)
const recoveryReadOnly = ref(false)
let savedText = props.text
let contentSubscription: { dispose(): void } | undefined
let recoveryTimer: ReturnType<typeof globalThis.setTimeout> | undefined
let recoveryWrite: Promise<void> = Promise.resolve()
let languageConnection: LanguageConnection | undefined
let languageChangeTimer: ReturnType<typeof globalThis.setTimeout> | undefined
let languageGeneration = 0
const diagnosticCount = ref<number>()
const externalChanged = ref(false)
const diskText = ref<string>()
const watchProblem = ref('')
let stopWatching: (() => void) | undefined
let externalTimer: ReturnType<typeof globalThis.setTimeout> | undefined
let externalGeneration = 0
let disposed = false

async function checkExternal() {
  const epoch = ++externalGeneration
  try {
    const current = await invoke<FileReadResult>('file_read', {
      workspaceId: props.workspaceId,
      path: revision.value.path,
    })
    if (disposed || epoch !== externalGeneration) return
    watchProblem.value = ''
    externalChanged.value = current.revision.digest !== revision.value.digest
    diskText.value = externalChanged.value ? current.text : undefined
  } catch (error) {
    if (!disposed && epoch === externalGeneration) {
      externalChanged.value = true
      diskText.value = undefined
      watchProblem.value = isAppError(error)
        ? error.message
        : 'O arquivo está indisponível; o buffer foi preservado.'
    }
  }
}
function scheduleCheck() {
  if (externalTimer) globalThis.clearTimeout(externalTimer)
  externalTimer = globalThis.setTimeout(() => {
    externalTimer = undefined
    void checkExternal()
  }, 150)
}
function startWatching() {
  if (props.groupedWatch) return
  stopWatching?.()
  watchProblem.value = ''
  stopWatching = watchFile(
    props.workspaceId,
    revision.value.path,
    scheduleCheck,
    (message) => {
      if (!disposed) watchProblem.value = message
    },
  )
}
function compareExternal() {
  if (diskText.value === undefined || !session.value) return
  session.value.markSaved(diskText.value)
  compare.value = true
  session.value.setDiffEnabled(true)
}

const dirty = computed(() => {
  const currentVersion = version.value
  if (!session.value || currentVersion < 0 || recoveryReadOnly.value)
    return false
  return busy.value || session.value.getValue() !== savedText
})

const languageForPath: Readonly<Record<string, string>> = {
  php: 'php',
  phtml: 'php',
  html: 'html',
  htm: 'html',
  css: 'css',
  js: 'javascript',
  ts: 'typescript',
  json: 'json',
  sql: 'sql',
}

function languageId(path: string): string {
  const extension = path.split('.').at(-1)?.toLowerCase() ?? ''
  return languageForPath[extension] ?? 'plaintext'
}

function errorMessage(error: unknown): string {
  return isAppError(error)
    ? error.message
    : 'O arquivo não pôde ser salvo. O buffer continua aberto.'
}

function saveUnavailable() {
  if (props.suspended || busy.value) return 'Aguarde a operação atual.'
  if (props.readOnly || recoveryReadOnly.value)
    return 'Arquivo somente leitura.'
  if (awaitingRecovery.value) return 'Resolva a recuperação antes de salvar.'
  if (!session.value || !dirty.value) return 'Nenhuma alteração para salvar.'
}

function captureSelection(origin: HTMLElement, active: () => boolean) {
  const capturedRevision = revision.value
  return session.value?.captureSelection(
    origin,
    () =>
      !disposed &&
      !props.suspended &&
      !busy.value &&
      revision.value === capturedRevision &&
      active(),
  )
}

async function save() {
  if (!session.value || saveUnavailable()) return
  busy.value = true
  if (recoveryTimer) {
    globalThis.clearTimeout(recoveryTimer)
    recoveryTimer = undefined
  }
  feedback.value = ''
  const text = session.value.getValue().replace(/\r\n?/g, '\n')
  let written = false
  externalGeneration++
  try {
    const nextRevision = await invoke<FileRevision>('file_save', {
      workspaceId: props.workspaceId,
      revision: revision.value,
      eol: props.eol,
      text,
    })
    if (disposed) return
    revision.value = nextRevision
    written = true
    externalGeneration++
    externalChanged.value = false
    diskText.value = undefined
    savedText = text
    session.value.markSaved(text)
    feedback.value = 'Arquivo salvo.'
    void languageConnection?.save(text).catch(() => {
      feedback.value =
        'Arquivo salvo; o analisador não recebeu a notificação de salvamento.'
    })
    emit('saved', nextRevision)
    if (recoveryTimer) {
      globalThis.clearTimeout(recoveryTimer)
      recoveryTimer = undefined
    }
    await recoveryWrite
    if (snapshotText !== undefined) {
      const cleared = await invoke<boolean>('file_recovery_clear', {
        workspaceId: props.workspaceId,
        revision: nextRevision,
        expectedText: snapshotText,
      })
      if (!cleared)
        feedback.value = 'Arquivo salvo. A recuperação local já mudou.'
      snapshotText = undefined
    }
    emit('recoveryCleared')
  } catch (error) {
    feedback.value = written
      ? 'Arquivo salvo, mas a recuperação local não foi limpa.'
      : errorMessage(error)
    if (isAppError(error) && error.code === 'CONFLICT') scheduleCheck()
  } finally {
    version.value += 1
    busy.value = false
    if (!disposed && dirty.value) scheduleRecovery()
  }
}

function restoreRecovery() {
  const recovery = props.recovery
  if (!recovery || !session.value || dirty.value || props.suspended) return
  restored.value = true
  recoveryReadOnly.value = recovery.conflict
  session.value.setValue(recovery.text)
  session.value.setReadOnly(
    props.readOnly || Boolean(props.suspended) || recovery.conflict,
  )
  feedback.value = recovery.conflict
    ? 'Buffer recuperado de outra revisão. Compare e copie o conteúdo; salvar está bloqueado.'
    : 'Buffer recuperado. Revise e salve quando estiver pronto.'
  scheduleRecovery()
}

async function discardRecovery() {
  const recovery = props.recovery
  if (!recovery) return
  try {
    const cleared = await invoke<boolean>('file_recovery_clear', {
      workspaceId: props.workspaceId,
      revision: props.revision,
      expectedText: recovery.text,
    })
    if (!cleared) {
      feedback.value = 'A recuperação mudou. Reabra o arquivo para verificar.'
      return
    }
    snapshotText = undefined
    emit('recoveryCleared')
    feedback.value = 'Recuperação descartada.'
  } catch (error) {
    feedback.value = isAppError(error)
      ? error.message
      : 'A recuperação não pôde ser descartada.'
  }
}

function scheduleRecovery() {
  if (recoveryTimer) globalThis.clearTimeout(recoveryTimer)
  if (
    !session.value ||
    props.readOnly ||
    recoveryReadOnly.value ||
    busy.value ||
    !dirty.value
  )
    return
  recoveryTimer = globalThis.setTimeout(() => {
    const text = session.value?.getValue().replace(/\r\n?/g, '\n')
    if (text === undefined || !session.value) return
    recoveryWrite = recoveryWrite
      .then(async () => {
        await invoke<void>('file_recovery_write', {
          workspaceId: props.workspaceId,
          revision: revision.value,
          eol: props.eol,
          text,
        })
        snapshotText = text
      })
      .catch((error: unknown) => {
        feedback.value = isAppError(error)
          ? `Buffer continua aberto; recuperação local falhou: ${error.message}`
          : 'Buffer continua aberto; recuperação local falhou.'
      })
  }, 1000)
}

function closeLanguageDocument() {
  languageGeneration += 1
  if (languageChangeTimer) {
    globalThis.clearTimeout(languageChangeTimer)
    languageChangeTimer = undefined
  }
  const current = languageConnection
  languageConnection = undefined
  diagnosticCount.value = undefined
  if (current) {
    session.value?.cancelNavigation()
    void current.close().catch(() => {
      if (!disposed) feedback.value = 'Falha ao encerrar o documento PHP.'
    })
  }
}

async function connectPhpLanguage() {
  if (
    !props.trusted ||
    !session.value ||
    languageId(revision.value.path) !== 'php' ||
    languageConnection
  )
    return
  const generation = ++languageGeneration
  try {
    const connection = await connectLanguageDocument({
      workspaceId: props.workspaceId,
      model: session.value.getModel(),
      onDiagnostics: (count) => {
        diagnosticCount.value = count
      },
      onError: (message) => {
        feedback.value = `Análise PHP indisponível: ${message}`
      },
    })
    if (generation !== languageGeneration || !props.trusted) {
      await connection.close()
      return
    }
    languageConnection = connection
    feedback.value = 'Análise PHP conectada.'
    await connection.change()
  } catch (error) {
    if (generation === languageGeneration) {
      feedback.value = isAppError(error)
        ? `Edição disponível; análise PHP indisponível: ${error.message}`
        : 'Edição disponível; análise PHP indisponível.'
    }
  }
}

function toggleCompare() {
  compare.value = !compare.value
  session.value?.markSaved(savedText)
  session.value?.setDiffEnabled(compare.value)
}

watch(
  () =>
    [
      props.readOnly,
      props.suspended,
      recoveryReadOnly.value,
      awaitingRecovery.value,
    ] as const,
  ([readOnly, suspended, recoveredReadOnly, pending]) =>
    session.value?.setReadOnly(
      readOnly || Boolean(suspended) || recoveredReadOnly || pending,
    ),
)

watch(dirty, (value) => emit('dirty', value), {
  immediate: true,
  flush: 'sync',
})
watch(
  () => props.active,
  (active) => session.value?.setActive(active),
  { flush: 'post' },
)
watch(
  () => props.settings,
  (settings) => session.value?.updateSettings(settings),
  { deep: true },
)
defineExpose({
  save,
  saveUnavailable,
  captureSelection,
  locations: (kind: 'definition' | 'references') => {
    if (!languageConnection) {
      feedback.value =
        'Análise PHP indisponível. Verifique a confiança e o analisador.'
      return
    }
    return session.value?.locations(kind)
  },
  scheduleCheck,
  checkExternal,
  focus: () => session.value?.focus(),
  reveal: (line: number, column?: number) =>
    session.value?.revealLine(line, column),
  view: () => session.value?.view(),
  restore: (state: Parameters<EditorSession['restore']>[0]) =>
    session.value?.restore(state),
})
watch(
  () => props.line,
  (line) => {
    if (line !== undefined) session.value?.revealLine(line)
  },
)
watch(
  () => [props.trusted, props.analysisGeneration] as const,
  ([trusted]) => {
    closeLanguageDocument()
    if (trusted) void connectPhpLanguage()
  },
)

onMounted(() => {
  if (!host.value) return
  session.value = createEditorSession(host.value, {
    workspaceId: props.workspaceId,
    path: revision.value.path,
    text: props.text,
    language: languageId(revision.value.path),
    readOnly:
      props.readOnly || Boolean(props.suspended) || awaitingRecovery.value,
    active: props.groupedWatch ? props.active : true,
    settings: props.settings,
    cursorChanged: () => emit('cursorChanged'),
    navigate: (target) => {
      if (props.trusted && props.active) emit('navigate', target)
    },
  })
  contentSubscription = session.value.onChange(() => {
    version.value += 1
    scheduleRecovery()
    emit('changed')
    if (languageConnection) {
      session.value?.cancelNavigation()
      if (diagnosticCount.value !== undefined) {
        session.value?.clearDiagnostics()
        diagnosticCount.value = undefined
      }
      if (languageChangeTimer) globalThis.clearTimeout(languageChangeTimer)
      languageChangeTimer = globalThis.setTimeout(() => {
        languageChangeTimer = undefined
        void languageConnection?.change().catch(() => {
          feedback.value = 'O analisador PHP não recebeu a última edição.'
        })
      }, 180)
    }
  })
  if (props.line) session.value.revealLine(props.line)
  startWatching()
  void connectPhpLanguage()
})

onBeforeUnmount(() => {
  disposed = true
  externalGeneration++
  stopWatching?.()
  if (externalTimer) globalThis.clearTimeout(externalTimer)
  contentSubscription?.dispose()
  closeLanguageDocument()
  if (recoveryTimer) globalThis.clearTimeout(recoveryTimer)
  session.value?.dispose()
})
</script>

<template>
  <section class="editor-panel" aria-label="Editor de arquivo">
    <header class="editor-toolbar">
      <span class="path" :title="revision.path" data-testid="editor-path">{{
        revision.path
      }}</span>
      <span
        v-if="diagnosticCount !== undefined"
        data-testid="php-diagnostics"
        aria-live="polite"
      >
        {{ diagnosticCount }} diagnóstico(s)
      </span>
      <button
        data-testid="editor-compare"
        type="button"
        :aria-pressed="compare"
        @click="toggleCompare"
      >
        {{ compare ? 'Fechar comparação' : 'Comparar salvo' }}
      </button>
      <button type="button" @click="emit('compare', revision.path)">
        Comparar dois arquivos
      </button>
      <button
        v-if="!readOnly"
        data-testid="editor-save"
        type="button"
        :disabled="Boolean(saveUnavailable())"
        @click="save"
      >
        Salvar
      </button>
    </header>
    <aside
      v-if="awaitingRecovery && recovery"
      class="recovery-notice"
      role="alert"
    >
      <span>{{
        recovery.conflict
          ? 'Há uma recuperação de outra revisão.'
          : 'Há um buffer não salvo recuperável.'
      }}</span>
      <button
        data-testid="recovery-restore"
        type="button"
        @click="restoreRecovery"
      >
        {{
          recovery.conflict ? 'Abrir em somente leitura' : 'Recuperar buffer'
        }}
      </button>
      <button type="button" @click="discardRecovery">
        Descartar recuperação
      </button>
    </aside>
    <p v-if="recoveryReadOnly" role="note">
      Conflito: o arquivo atual e o snapshot são preservados. A gravação está
      bloqueada.
    </p>
    <p v-if="readOnly" role="note">
      Arquivo somente leitura{{
        props.eol === 'mixed' ? ': finais de linha mistos.' : '.'
      }}
    </p>
    <aside v-if="externalChanged" role="alert" data-testid="external-change">
      O arquivo mudou no disco. Seu buffer foi preservado; compare antes de
      salvar.
      <button
        v-if="diskText !== undefined"
        type="button"
        @click="compareExternal"
      >
        Comparar com disco
      </button>
    </aside>
    <aside v-if="watchProblem" role="alert">
      {{ watchProblem }}
      <button type="button" @click="checkExternal">
        Verificar arquivo no disco
      </button>
      <button v-if="!groupedWatch" type="button" @click="startWatching">
        Reativar monitoramento
      </button>
    </aside>
    <div
      ref="host"
      class="monaco-host"
      data-testid="editor-buffer"
      tabindex="0"
      @focus.self="session?.focus()"
    />
    <p v-if="feedback" role="status" aria-live="polite">{{ feedback }}</p>
  </section>
</template>

<style scoped>
.editor-panel {
  display: flex;
  flex-direction: column;
  min-height: 0;
  flex: 1;
  color: var(--arp-text);
  background: var(--arp-surface);
  font-size: 12px;
}
.editor-toolbar,
aside,
p {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  padding: 4px 10px;
  margin: 0;
  border-bottom: 1px solid var(--arp-line);
}
aside {
  color: #f6c886;
}
p,
.path {
  color: var(--arp-muted);
}
.path {
  flex: 1 1 90px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
button {
  font: inherit;
}
.monaco-host {
  min-height: 0;
  flex: 1;
  overflow: hidden;
  outline-offset: -2px;
}
</style>
