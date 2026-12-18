<script setup lang="ts">
import { onMounted, ref } from 'vue'

defineProps<{ project: string }>()
const emit = defineEmits<{ trust: []; close: [] }>()
const dialog = ref<globalThis.HTMLDialogElement>()
onMounted(() => dialog.value?.showModal())
function trust() {
  emit('trust')
  dialog.value?.close()
}
</script>

<template>
  <!-- Escape and "Agora não" keep restricted mode; only the explicit button grants trust. -->
  <dialog
    ref="dialog"
    class="preferences"
    data-testid="trust-dialog"
    aria-labelledby="trust-title"
    aria-describedby="trust-risk"
    @close="emit('close')"
  >
    <h2 id="trust-title">Confiar em {{ project }}?</h2>
    <p id="trust-risk">
      Confiar habilita Git, terminal, análise PHP e regras de IA deste projeto.
      Essas ferramentas podem executar código definido pelo próprio projeto,
      como hooks e configurações do Git.
    </p>
    <p>
      Confie só em projetos seus ou de autores conhecidos. Sem confiança, você
      abre, lê e edita os arquivos em modo restrito e pode confiar depois pelo
      botão Confiar no projeto.
    </p>
    <footer>
      <button data-testid="trust-later" autofocus @click="dialog?.close()">
        Agora não
      </button>
      <button class="primary-action" data-testid="trust-accept" @click="trust">
        Confiar no projeto
      </button>
    </footer>
  </dialog>
</template>

<style scoped>
.preferences {
  color-scheme: dark;
  background: #1d2229;
  color: #dce5eb;
  width: min(440px, 80vw);
  padding: 24px;
  border: 1px solid #424f5d;
  border-radius: 10px;
  font: 14px system-ui;
}
.preferences::backdrop {
  background: #080d1499;
}
h2 {
  margin-top: 0;
  overflow-wrap: anywhere;
}
footer {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 20px;
}
</style>
