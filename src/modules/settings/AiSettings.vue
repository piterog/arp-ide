<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import {
  aiProviders,
  isAppError,
  type AiProvider,
  type AiToolsStatus,
} from '../../shared/contracts/poc'

const props = defineProps<{ workspaceId: string }>()
const emit = defineEmits<{ close: [] }>()
const dialog = ref<globalThis.HTMLDialogElement>()
const status = ref<AiToolsStatus>()
const provider = ref<AiProvider>('none')
const model = ref('')
const feedback = ref('')
const saving = ref(false)
const tool = computed(() =>
  status.value?.tools.find((t) => t.provider === provider.value),
)
function report(error: unknown) {
  feedback.value = isAppError(error)
    ? error.message
    : 'Não foi possível ler ou salvar as preferências de IA.'
}
onMounted(async () => {
  dialog.value?.showModal()
  try {
    status.value = await invoke<AiToolsStatus>('ai_tools_status', {
      workspaceId: props.workspaceId,
    })
    provider.value = status.value.settings.provider
    model.value = status.value.settings.model
  } catch (error) {
    report(error)
  }
})
async function save() {
  saving.value = true
  feedback.value = ''
  try {
    await invoke('ai_settings_write', {
      workspaceId: props.workspaceId,
      settings: {
        provider: provider.value,
        model: provider.value === 'none' ? '' : model.value.trim(),
      },
    })
    dialog.value?.close()
  } catch (error) {
    report(error)
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <dialog
    ref="dialog"
    class="preferences"
    aria-labelledby="ai-preferences"
    @close="emit('close')"
  >
    <h2 id="ai-preferences">Preferências de IA</h2>
    <p>
      O ArP usa a ferramenta de IA já instalada e logada nesta conta para
      sugerir mensagens de commit. Nada é enviado sem a sua revisão.
    </p>
    <label>
      Ferramenta
      <select v-model="provider" data-testid="ai-provider" :disabled="!status">
        <option value="none">Nenhuma</option>
        <option
          v-for="item in status?.tools ?? []"
          :key="item.provider"
          :value="item.provider"
        >
          {{ aiProviders[item.provider].label
          }}{{
            !item.available
              ? ' (não encontrado)'
              : !item.validated
                ? ' (não validado)'
                : ''
          }}
        </option>
      </select>
    </label>
    <p v-if="tool" data-testid="ai-tool-status">
      <template v-if="tool.available">
        Encontrado{{ tool.version ? `: ${tool.version}` : '' }}.
        <template v-if="tool.validated">
          O contexto vai para a {{ aiProviders[tool.provider].destination }}.
        </template>
        <template v-else-if="tool.blockedReason === 'notPrepared'">
          Prepare e revise o contexto para autorizar uma geração.
        </template>
        <template v-else>
          Geração indisponível: a versão e a identidade da ferramenta ainda não
          foram validadas.
        </template>
      </template>
      <template v-else>
        Não encontrado no PATH nem em ~/.local/bin. Instale e faça login pelo
        terminal.
      </template>
    </p>
    <template v-if="provider !== 'none'">
      <label>
        Modelo
        <input
          v-model="model"
          data-testid="ai-model"
          maxlength="64"
          :placeholder="
            provider === 'claude' ? 'Ex.: haiku' : 'Padrão da ferramenta'
          "
        />
      </label>
      <p class="hint" data-testid="ai-light-model">
        Modelos leves já dão conta do recado para mensagens de commit: respondem
        mais rápido e gastam menos da sua cota. Deixe em branco para usar o
        modelo padrão da ferramenta.
      </p>
    </template>
    <p v-if="feedback" role="alert">{{ feedback }}</p>
    <footer>
      <button @click="dialog?.close()">Cancelar</button>
      <button
        class="primary-action"
        data-testid="ai-save"
        :disabled="!status || saving"
        @click="save"
      >
        Salvar
      </button>
    </footer>
  </dialog>
</template>

<style scoped>
.preferences {
  color-scheme: dark;
  background: #1d2229;
  color: #dce5eb;
  width: min(420px, 80vw);
  padding: 24px;
  border: 1px solid #424f5d;
  border-radius: 10px;
  font: 14px system-ui;
}
.preferences::backdrop {
  background: #080d1499;
}
label {
  display: grid;
  gap: 4px;
  margin-top: 12px;
}
.hint {
  color: #9fb0bf;
}
footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 20px;
}
</style>
