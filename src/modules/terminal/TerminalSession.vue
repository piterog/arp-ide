<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { Channel, invoke } from '@tauri-apps/api/core'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import '@xterm/xterm/css/xterm.css'
import {
  isAppError,
  type TerminalFrame,
  type TerminalInfo,
} from '../../shared/contracts/poc'

const props = withDefaults(
  defineProps<{ workspaceId: string; trusted: boolean; visible?: boolean }>(),
  { visible: true },
)
const emit = defineEmits<{ folder: [name: string] }>()
const fallback = ref(false)
const folderUnavailable = ref(false)
const shell = ref<TerminalInfo['shell']>()
const origins = {
  account: 'conta',
  environment: 'ambiente',
  fallback: 'alternativa',
}
const host = ref<HTMLElement>()
const control = ref<globalThis.HTMLButtonElement>()
const panel = ref<HTMLElement>()
const active = ref(false)
const busy = ref(false)
const message = ref('')
let terminal: Terminal | undefined
let observer: ResizeObserver | undefined
type Session = TerminalInfo & { workspaceId: string }
let session: Session | undefined
let resizeView: (() => void) | undefined
let generation = 0
let disposed = false
let releaseOutput: (() => void) | undefined
let closing: Promise<boolean> | undefined
let inputPending = 0
let inputTail: Promise<void> = Promise.resolve()
const encoder = new TextEncoder()
function report(error: unknown) {
  message.value = isAppError(error)
    ? error.message
    : error instanceof Error
      ? error.message
      : 'O terminal falhou.'
}
function close(): Promise<boolean> {
  if (closing) return closing
  closing = closeSession().finally(() => {
    closing = undefined
  })
  return closing
}
async function closeSession(): Promise<boolean> {
  generation++
  releaseOutput?.()
  active.value = false
  resizeView = undefined
  observer?.disconnect()
  observer = undefined
  const previous = session
  const wasBusy = busy.value
  busy.value = true
  if (previous) {
    try {
      await invoke('terminal_close', {
        workspaceId: previous.workspaceId,
        terminalId: previous.id,
      })
      session = undefined
    } catch (error) {
      if (!isAppError(error) || error.code !== 'UNAUTHORIZED') {
        report(error)
        if (!wasBusy) busy.value = false
        return false
      }
      session = undefined
    }
  }
  terminal?.dispose()
  terminal = undefined
  if (!wasBusy) busy.value = false
  return true
}
function focus() {
  if (!props.visible) return
  if (terminal && active.value) {
    resizeView?.()
    terminal.focus()
  } else if (control.value && !control.value.disabled) {
    control.value.focus()
  } else {
    panel.value?.focus()
  }
}
let starting: Promise<void> | undefined
function start(confirmFallback = false) {
  if (!starting)
    starting = open(confirmFallback).finally(() => {
      starting = undefined
    })
  return starting
}
async function closeTab() {
  await starting
  return close()
}
defineExpose({ close: closeTab, focus, open: start })
function input(data: string) {
  const current = session
  if (!current || !active.value) return
  const bytes = encoder.encode(data)
  if (bytes.length > 65536 || inputPending + bytes.length > 65536) {
    message.value = 'Entrada do terminal excedeu 64 KiB. Cole um trecho menor.'
    return
  }
  inputPending += bytes.length
  const epoch = generation
  inputTail = inputTail
    .then(async () => {
      if (generation !== epoch || !active.value) return
      await invoke('terminal_input', {
        workspaceId: current.workspaceId,
        terminalId: current.id,
        bytes: Array.from(bytes),
      })
    })
    .catch(report)
    .finally(() => {
      inputPending -= bytes.length
    })
}
async function output(epoch: number, current: Session, view: Terminal) {
  let sequence = 0
  let streamClosed = false
  let shellExited = false
  try {
    while (epoch === generation && active.value) {
      const channel = new Channel<TerminalFrame>()
      let complete: (() => void) | undefined
      const rendered = new Promise<void>((resolve) => {
        complete = resolve
      })
      releaseOutput = complete
      channel.onmessage = (frame) => {
        if (epoch !== generation) {
          complete?.()
          return
        }
        if (frame.id !== current.id || frame.sequence !== sequence++) {
          report(new Error('Sequência de saída do terminal inválida.'))
          active.value = false
          complete?.()
          return
        }
        if (frame.folder !== undefined) {
          folderUnavailable.value = frame.folder === null
          if (frame.folder !== null) emit('folder', frame.folder)
        }
        if (frame.event.type === 'data')
          view.write(new Uint8Array(frame.event.data), () => complete?.())
        else {
          if (frame.event.type === 'exited') {
            shellExited = true
            message.value = `Shell encerrado (código ${frame.event.data.code ?? 'indisponível'}).`
          }
          if (frame.event.type === 'closed') streamClosed = true
          if (streamClosed && shellExited) active.value = false
          if (frame.event.type === 'failed') {
            message.value = 'Falha ao ler a saída do terminal.'
            active.value = false
          }
          complete?.()
        }
      }
      const sent = await invoke<boolean>('terminal_output', {
        workspaceId: current.workspaceId,
        terminalId: current.id,
        onEvent: channel,
      })
      if (sent) await rendered
    }
  } catch (error) {
    if (epoch === generation) report(error)
  }
  if (epoch === generation) await close()
}
async function open(confirmFallback: boolean) {
  if (!props.trusted || busy.value || active.value || disposed) return
  const workspaceId = props.workspaceId
  busy.value = true
  message.value = ''
  fallback.value = false
  shell.value = undefined
  folderUnavailable.value = false
  await close()
  if (
    session ||
    !props.trusted ||
    disposed ||
    workspaceId !== props.workspaceId
  ) {
    busy.value = false
    return
  }
  const epoch = ++generation
  try {
    const created = await invoke<TerminalInfo>('terminal_open', {
      workspaceId,
      ...(confirmFallback ? { confirmFallback: true } : {}),
      rows: 24,
      columns: 80,
    })
    if (
      disposed ||
      epoch !== generation ||
      !props.trusted ||
      workspaceId !== props.workspaceId
    ) {
      await invoke('terminal_close', {
        workspaceId,
        terminalId: created.id,
      })
      return
    }
    const current = { ...created, workspaceId }
    shell.value = current.shell
    emit('folder', current.folder)
    session = current
    active.value = true
    await nextTick()
    if (disposed || epoch !== generation) return
    if (!host.value) throw new Error('Painel do terminal indisponível.')
    const view = new Terminal({
      scrollback: 5000,
      fontSize: 14,
      theme: { background: '#161b22' },
    })
    terminal = view
    const fit = new FitAddon()
    view.loadAddon(fit)
    view.open(host.value)
    view.onData(input)
    let applied = { rows: created.rows, columns: created.columns }
    let desired = applied
    let resizing = false
    const available = () =>
      epoch === generation && active.value && props.visible
    async function sendSize() {
      if (resizing) return
      resizing = true
      try {
        while (
          available() &&
          (applied.rows !== desired.rows || applied.columns !== desired.columns)
        ) {
          const size = desired
          await invoke('terminal_resize', {
            workspaceId,
            terminalId: created.id,
            ...size,
          })
          applied = size
        }
      } catch (error) {
        if (epoch === generation) report(error)
      } finally {
        resizing = false
      }
    }
    resizeView = () => {
      if (!available() || !host.value?.clientWidth || !host.value.clientHeight)
        return
      fit.fit()
      desired = {
        rows: Math.min(500, Math.max(1, view.rows)),
        columns: Math.min(500, Math.max(1, view.cols)),
      }
      void sendSize()
    }
    observer = new ResizeObserver(resizeView)
    observer.observe(host.value)
    focus()
    void output(epoch, current, view)
  } catch (error) {
    if (epoch !== generation) return
    fallback.value =
      !confirmFallback &&
      isAppError(error) &&
      error.code === 'TOOL_MISSING' &&
      error.retryable
    report(error)
    await close()
  } finally {
    busy.value = false
  }
}
watch(
  () => props.trusted,
  (trusted) => {
    if (!trusted) void close()
  },
)
watch(
  () => props.visible,
  (visible) => {
    if (visible) resizeView?.()
  },
  { flush: 'post' },
)
watch(
  () => props.workspaceId,
  () => {
    void close()
  },
)
onBeforeUnmount(() => {
  disposed = true
  void close()
})
</script>
<template>
  <section
    ref="panel"
    aria-label="Terminal"
    class="terminal-panel"
    tabindex="-1"
  >
    <p v-if="!trusted">
      Marque o workspace como confiável para abrir um terminal.
    </p>
    <button
      v-if="!active"
      ref="control"
      type="button"
      data-testid="terminal-open"
      :disabled="!trusted || busy"
      @click="start()"
    >
      Abrir terminal
    </button>
    <button v-else type="button" data-testid="terminal-close" @click="close">
      Encerrar terminal
    </button>
    <button
      v-if="fallback && trusted"
      type="button"
      data-testid="terminal-fallback"
      @click="start(true)"
    >
      Confirmar /bin/sh
    </button>
    <p v-if="shell && active">{{ shell.name }} ({{ origins[shell.origin] }})</p>
    <p v-if="folderUnavailable" role="status">Pasta atual indisponível.</p>
    <p v-if="message" role="status">{{ message }}</p>
    <div
      v-show="active"
      ref="host"
      class="terminal-host"
      data-testid="terminal-host"
    />
  </section>
</template>
<style scoped>
.terminal-host {
  flex: 1;
  min-block-size: 3.2rem;
  width: 100%;
  padding: 8px;
  background: #161b22;
  box-sizing: border-box;
}
.terminal-panel {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: flex-start;
  min-block-size: 0;
}
.terminal-panel > p {
  margin: 0.2rem 0;
}
</style>
