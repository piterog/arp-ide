<script setup lang="ts">
defineProps<{ state: 'loading' | 'success' | 'leaving' }>()
</script>

<template>
  <svg
    v-if="state === 'loading'"
    class="git-sync-feedback git-sync-loading"
    data-testid="git-sync-loading"
    viewBox="0 0 24 24"
    aria-hidden="true"
  >
    <circle cx="12" cy="12" r="8" />
  </svg>
  <svg
    v-else
    class="git-sync-feedback git-sync-success"
    :class="{ 'git-sync-leaving': state === 'leaving' }"
    data-testid="git-sync-success"
    viewBox="0 0 24 24"
    aria-hidden="true"
  >
    <path d="m5 12 4.5 4.5L19 7" />
  </svg>
</template>

<style scoped>
.git-sync-feedback {
  display: inline-block;
  width: 1em;
  height: 1em;
  flex: none;
  fill: none;
  stroke: currentColor;
  stroke-width: 2.5;
  stroke-linecap: round;
  stroke-linejoin: round;
  vertical-align: -0.15em;
}
.git-sync-loading {
  stroke-dasharray: 36 15;
  animation: git-sync-spin 0.8s linear infinite;
}
.git-sync-success {
  color: #2eaf68;
}
.git-sync-leaving {
  animation: git-sync-exit 0.3s ease-in forwards;
}
@keyframes git-sync-spin {
  to {
    transform: rotate(360deg);
  }
}
@keyframes git-sync-exit {
  to {
    opacity: 0;
    transform: scale(0.7);
  }
}
@media (prefers-reduced-motion: reduce) {
  .git-sync-loading,
  .git-sync-leaving {
    animation: none;
  }
  .git-sync-leaving {
    opacity: 0;
  }
}
</style>
