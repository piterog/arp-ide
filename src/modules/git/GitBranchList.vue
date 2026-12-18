<script setup lang="ts">
import type { GitBranch } from '../../shared/contracts/poc'

defineProps<{
  branches: readonly GitBranch[]
  loading: boolean
  error: string
  disabled: boolean
}>()
const emit = defineEmits<{ pick: [name: string] }>()
</script>

<template>
  <nav
    aria-label="Branches locais"
    data-testid="git-branch-list"
    class="git-branch-list"
  >
    <h3>Local</h3>
    <p v-if="loading" role="status">Carregando branches…</p>
    <p v-else-if="error" role="alert">{{ error }}</p>
    <p v-else-if="!branches.length">Nenhuma branch local carregada.</p>
    <ul>
      <li v-for="branch in branches" :key="branch.id">
        <button
          type="button"
          :disabled="disabled"
          :aria-current="branch.isHead ? 'true' : undefined"
          :title="
            branch.isHead
              ? `${branch.name}: branch atual`
              : `Comparar ou trocar para ${branch.name}`
          "
          @click="emit('pick', branch.name)"
        >
          <svg aria-hidden="true" viewBox="0 0 24 24">
            <path
              d="M6 4v10m0 0a3 3 0 1 0 0 6 3 3 0 0 0 0-6Zm12-4a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm0 0c0 4-6 4-9.5 6.5"
            />
          </svg>
          <span class="git-branch-name">{{ branch.name }}</span>
          <span v-if="branch.isHead" class="git-branch-current">atual</span>
        </button>
      </li>
    </ul>
  </nav>
</template>

<style scoped>
.git-branch-list h3 {
  margin: 0 0 6px;
  color: var(--arp-muted, #a5b3be);
  font-size: 11px;
  font-weight: 650;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}
.git-branch-list ul {
  margin: 0;
  padding: 0;
  list-style: none;
}
.git-branch-list button {
  display: flex;
  width: 100%;
  align-items: center;
  gap: 6px;
  padding: 3px 6px;
  border: 0;
  border-radius: 4px;
  background: transparent;
  color: inherit;
  text-align: start;
}
.git-branch-list button:hover:not(:disabled) {
  background: #252c34;
}
.git-branch-list button[aria-current='true'] {
  color: #b8eae0;
  font-weight: 650;
}
.git-branch-list svg {
  flex: none;
  width: 14px;
  height: 14px;
  fill: none;
  stroke: currentColor;
  stroke-width: 1.8;
  stroke-linecap: round;
}
.git-branch-name {
  min-width: 0;
  overflow-wrap: anywhere;
}
.git-branch-current {
  margin-inline-start: auto;
  padding: 0 5px;
  border: 1px solid #559486;
  border-radius: 8px;
  font-size: 10px;
}
</style>
