<script setup lang="ts">
import { onMounted, ref, useId } from 'vue'

const emit = defineEmits<{ close: [] }>()
const id = useId()
const version = import.meta.env.ARP_APP_VERSION
const dialog = ref<globalThis.HTMLDialogElement>()
const close = ref<HTMLElement>()

onMounted(() => {
  const modal = dialog.value
  if (modal?.showModal) modal.showModal()
  else if (modal) modal.open = true
  close.value?.focus()
})
</script>

<template>
  <dialog
    ref="dialog"
    class="about"
    :aria-labelledby="id"
    @cancel.prevent="emit('close')"
    @keydown.esc.prevent="emit('close')"
  >
    <img class="brand-mark" src="../assets/arpia.svg" alt="ArP" />
    <h2 :id="id">ArP — Artisan PHP</h2>
    <p>Versão {{ version }}</p>
    <button ref="close" type="button" @click="emit('close')">Fechar</button>
  </dialog>
</template>

<style scoped>
.about {
  width: min(280px, calc(100vw - 72px));
  padding: 24px;
  border: 1px solid #343e48;
  border-radius: 10px;
  color-scheme: dark;
  color: #dce5eb;
  background: #1d2229;
  text-align: center;
  font:
    13px/1.5 system-ui,
    sans-serif;
}
.about::backdrop {
  background: rgb(10 14 18 / 66%);
}
.about h2 {
  margin: 8px 0 4px;
}
.about .brand-mark {
  width: 52px;
  color: #72e1c8;
}
.about button {
  padding: 5px 14px;
  cursor: pointer;
}
</style>
