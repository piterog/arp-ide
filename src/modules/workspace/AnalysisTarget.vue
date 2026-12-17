<script setup lang="ts">
import { ref, watch } from 'vue'
import type { Analysis, WorkspaceTarget } from '../../shared/contracts/poc'

const props = defineProps<{
  analysis: Analysis
  targets: readonly WorkspaceTarget[]
  busy: boolean
}>()
const emit = defineEmits<{ apply: [target: WorkspaceTarget] }>()
const editing = ref(false)
const deferred = ref(false)
const selected = ref(0)
const reasons = {
  missing: 'Versão PHP não declarada',
  invalid: 'Manifesto inválido',
  ambiguous: 'Restrição de versão ambígua',
  incompatible: 'Versões incompatíveis',
  unavailable: 'Manifesto indisponível',
  limit: 'Manifesto excede o limite',
}
const sources = {
  platform: 'plataforma',
  minimum: 'mínimo',
  exact: 'requisito exato',
  manual: 'manual',
}
function defer() {
  deferred.value = true
  editing.value = false
}
function choose() {
  const decision = props.analysis
  const index = props.targets.findIndex((target) =>
    decision.state === 'defined'
      ? target.phpTarget === decision.target.phpTarget &&
        target.laravelMajor === decision.target.laravelMajor
      : target.phpTarget === decision.suggestion &&
        target.laravelMajor === null,
  )
  selected.value = Math.max(0, index)
  editing.value = true
}
watch(
  () => props.analysis.generation,
  () => {
    editing.value = false
  },
)
</script>

<template>
  <span v-if="analysis.state === 'defined'"
    >PHP {{ analysis.target.phpTarget
    }}<template v-if="analysis.target.laravelMajor">
      · Laravel {{ analysis.target.laravelMajor }}</template
    >
    ({{ sources[analysis.source] }})</span
  >
  <span v-else-if="!deferred"
    >{{ reasons[analysis.reason]
    }}<template v-if="analysis.suggestion">
      · Sugestão PHP {{ analysis.suggestion }}</template
    ></span
  >
  <button
    v-if="!editing"
    data-testid="analysis-choose"
    :disabled="busy"
    @click="choose"
  >
    Escolher versão
  </button>
  <template v-else>
    <select
      v-model.number="selected"
      aria-label="Versão de análise"
      data-testid="analysis-target"
      :disabled="busy"
    >
      <option v-for="(target, index) in targets" :key="index" :value="index">
        PHP {{ target.phpTarget
        }}{{ target.laravelMajor ? ' · Laravel ' + target.laravelMajor : '' }}
      </option>
    </select>
    <button
      data-testid="analysis-apply"
      :disabled="busy"
      @click="emit('apply', targets[selected]!)"
    >
      Aplicar
    </button>
  </template>
  <button
    v-if="editing || (analysis.state === 'pending' && !deferred)"
    data-testid="analysis-later"
    :disabled="busy"
    @click="defer"
  >
    Depois
  </button>
</template>
