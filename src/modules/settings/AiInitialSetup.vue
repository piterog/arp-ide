<script setup lang="ts">
import { ref } from 'vue'
import {
  aiProviders,
  type AiSettings,
  type AiToolsStatus,
} from '../../shared/contracts/poc'

defineProps<{
  tools: AiToolsStatus['tools']
  saving?: boolean
  error?: string
}>()
const emit = defineEmits<{ later: []; save: [settings: AiSettings] }>()
const configuring = ref(false)
const provider = ref<'claude' | 'codex'>('claude')
const model = ref('')
</script>

<template>
  <section aria-labelledby="ai-setup-title">
    <h2 id="ai-setup-title">Configurar ferramenta de IA</h2>
    <p>
      Você pode configurar uma ferramenta agora ou continuar usando o editor e
      decidir depois.
    </p>
    <p>
      Encontrar uma ferramenta não confirma que você fez login. Instale e
      autentique pelo terminal quando necessário.
    </p>
    <ul v-if="tools.length" aria-label="Ferramentas encontradas">
      <li v-for="tool in tools" :key="tool.provider">
        {{ aiProviders[tool.provider].label }}:
        {{ tool.available ? 'encontrada' : 'não encontrada'
        }}{{ tool.version ? ` (${tool.version})` : '' }}
        <template v-if="tool.available && !tool.validated">
          — versão não validada para geração</template
        >
      </li>
    </ul>
    <p v-if="error" role="alert">{{ error }}</p>
    <template v-if="configuring">
      <label>
        Ferramenta
        <select
          v-model="provider"
          data-testid="ai-setup-provider"
          :disabled="saving"
        >
          <option value="claude">Claude Code</option>
          <option value="codex">Codex</option>
        </select>
      </label>
      <label>
        Modelo opcional
        <input
          v-model="model"
          maxlength="64"
          data-testid="ai-setup-model"
          :disabled="saving"
        />
      </label>
      <button
        data-testid="ai-setup-save"
        :disabled="saving"
        @click="emit('save', { provider, model: model.trim() })"
      >
        Salvar
      </button>
    </template>
    <button
      v-else
      data-testid="ai-setup-configure"
      :disabled="saving"
      @click="configuring = true"
    >
      Configurar
    </button>
    <button
      data-testid="ai-setup-none"
      :disabled="saving"
      @click="emit('save', { provider: 'none', model: '' })"
    >
      Nenhuma ferramenta
    </button>
    <button
      data-testid="ai-setup-later"
      :disabled="saving"
      @click="emit('later')"
    >
      Depois
    </button>
  </section>
</template>
