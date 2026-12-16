# IA e commits personalizados

## PoC local — T043–T046

`ai_mock.rs` e `CommitPanel.vue` implementam uma simulação determinística. Preview explícito
precede geração e mostra contexto staged filtrado e regras confiáveis. O resultado é título,
corpo e resumo, com campos editáveis; mudança de índice invalida a validação sem apagar a edição
manual. O painel não executa commit/push, e o serviço não envia contexto a provedor real.

Configuração: `schemaVersion: 1` e `git.aiCommit` em `.arp/settings.json`. Opções suportadas:
`enabled`, `language` (`pt-BR`/`en`), `subjectPrefix`, `format` com `{summary}`/`{ticket}`
(ticket ausente é removido), `maxSubjectLength` (16–120), `includeDescription`, `includeEmoji`,
`promptFile` (somente `.arp/prompts/commit.md`), `diffScope` (somente `staged`) e `excludePaths`
(caminhos exatos/prefixos de diretório, sem glob). `provider`/`model` são aceitos como
configuração futura e não ativam rede. Campos desconhecidos no bloco de commit falham.

O prompt é exibido separado, redigido e tratado como dado; instruções livres não são interpretadas
por um LLM. Exclusões padrão de segredos não podem ser removidas pelo projeto. Filtragem não
garante detectar todo segredo: o usuário precisa revisar o contexto antes de gerar.

Previews ficam em memória, até quatro por workspace. Patch filtrado: 256 KiB; settings: 16 KiB;
prompt: 8 KiB; corpo: 8 KiB; envelope IPC: 1 MiB. Geração refaz o snapshot e compara digest e
política. Watch de `.git/index` é uma entrada interna fixa e exige confiança; não libera caminhos
`.git` no comando genérico de monitoramento. [Evidências e limites](../poc/evidence/us5.md).

## Recursos planejados para o produto

Interface de provedores: OpenAI, Anthropic, Gemini e Ollama local. Implementar incrementalmente e validar APIs reais. Modelo por tarefa e projeto, streaming, timeout, cancelamento, limites de tokens/custos quando mensuráveis, histórico opcional. Assinaturas de chat não equivalem necessariamente a créditos API.

Commit: obter branch/status e `git diff --cached` por padrão; selecionar contexto explícito; detectar/excluir segredos; mostrar o que será enviado; carregar regras globais e `.arp/prompts/commit.md` do projeto confiável; solicitar resposta estruturada (título, corpo, resumo); validar formato e tamanho; mostrar para edição; commit apenas após ação explícita. Detectar mudança do diff antes de confirmar; não inventar ticket nem detalhes ausentes. Histórico de commits opcional e autorizado. Não enviar alterações não staged por padrão.

Campos: idioma, provedor/modelo, formato, prefixos, limite de título, descrição, emoji, ticket, exemplos, instruções livres, escopo do diff. Placeholders: {{diff}}, {{branch}}, {{ticket}}, {{project}}, {{files}}, {{language}}, {{recent_commits}}. Formato exemplo: `[{ticket}] {summary}`. Diferenciar template do prompt. Regras de projeto podem sobrescrever preferências, nunca segurança. Contexto de código é dado não confiável. Chat sobre seleção/arquivos autorizados e explicação de classes no MVP. Edição multi-arquivo, revisão, documentação e testes gerados em fase posterior.
