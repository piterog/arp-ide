<script setup lang="ts">
import { onMounted, ref } from 'vue'
import {
  defaultEditorSettings,
  fontFamilies,
  fontSizes,
  tabSizes,
  type EditorSettings,
} from './editor'

const settings = defineModel<EditorSettings>({ required: true })
defineProps<{ forgotten?: boolean; warning?: string }>()
const emit = defineEmits<{ close: []; forget: [] }>()
const dialog = ref<globalThis.HTMLDialogElement>()
onMounted(() => dialog.value?.showModal())
</script>

<template>
  <dialog
    ref="dialog"
    class="preferences"
    aria-labelledby="editor-preferences"
    @close="emit('close')"
  >
    <h2 id="editor-preferences">Preferências do editor</h2>
    <p>Estas preferências também serão usadas nos próximos projetos.</p>
    <label>
      Fonte
      <select
        :value="settings.fontFamily"
        @change="
          settings = {
            ...settings,
            fontFamily: ($event.target as HTMLSelectElement).value,
          }
        "
      >
        <option v-for="font in fontFamilies" :key="font" :value="font">
          {{ font === 'monospace' ? 'Padrão do sistema' : font }}
        </option>
      </select>
    </label>
    <label>
      Tamanho da fonte
      <select
        :value="settings.fontSize"
        @change="
          settings = {
            ...settings,
            fontSize: Number(($event.target as HTMLSelectElement).value),
          }
        "
      >
        <option v-for="size in fontSizes" :key="size" :value="size">
          {{ size }} px
        </option>
      </select>
    </label>
    <label>
      Largura da indentação
      <select
        :value="settings.tabSize"
        @change="
          settings = {
            ...settings,
            tabSize: Number(($event.target as HTMLSelectElement).value),
          }
        "
      >
        <option v-for="width in tabSizes" :key="width" :value="width">
          {{ width }}
        </option>
      </select>
    </label>
    <label>
      Inserir espaços ao pressionar Tab
      <input
        type="checkbox"
        :checked="settings.insertSpaces"
        @change="
          settings = { ...settings, insertSpaces: !settings.insertSpaces }
        "
      />
    </label>
    <section>
      <h3>Sessão deste projeto</h3>
      <p v-if="forgotten">
        Sessão apagada. As abas atuais continuam abertas e não serão guardadas
        ao sair.
      </p>
      <template v-else>
        <p>
          Ao escolher esta pasta novamente, retome até 32 abas e as posições dos
          painéis.
        </p>
        <button data-testid="forget-session" @click="emit('forget')">
          Esquecer sessão deste projeto
        </button>
      </template>
      <p v-if="warning" role="alert">{{ warning }}</p>
    </section>
    <footer>
      <button @click="settings = { ...defaultEditorSettings }">
        Restaurar padrões
      </button>
      <button class="primary-action" @click="dialog?.close()">Concluir</button>
    </footer>
  </dialog>
</template>

<style scoped>
.preferences {
  color-scheme: dark;
  background: #1d2229;
  color: #dce5eb;
  width: min(360px, 80vw);
  padding: 24px;
  border: 1px solid #424f5d;
  border-radius: 10px;
  font: 14px system-ui;
}
.preferences::backdrop {
  background: #080d1499;
}
h2 {
  font-size: 18px;
  margin: 0;
}
p {
  color: #a5b3be;
}
label,
footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 18px;
  gap: 12px;
}
footer {
  border-top: 1px solid #343e48;
  padding-top: 16px;
}
input {
  accent-color: #72e1c8;
}
</style>
