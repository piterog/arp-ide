# IA e commits personalizados

## Sugestão de commit pela ferramenta da conta — 004 / ADR 021

Em Editar › Preferências de IA o usuário escolhe Claude Code, Codex ou nenhuma ferramenta, e um
modelo opcional (até 64 caracteres `[A-Za-z0-9._:-]`, sem começar por sinal). A escolha fica em
`workbench/ai.json` na pasta privada do ArP, nunca no projeto. O diálogo mostra se a ferramenta
foi encontrada e a versão, e avisa que modelos leves já dão conta de mensagens de commit.
`ai_tools.rs` procura só os nomes fixos `claude` e `codex` no `PATH` e em `~/.local/bin`:
arquivo comum, executável, do usuário ou do root e sem escrita para grupo ou outros.

O painel Assistente prepara a prévia como antes e mostra a ferramenta, o modelo e o destino
(Anthropic ou OpenAI). "Enviar e gerar sugestão" é a autorização do envio. O pedido leva a
ferramenta e o modelo exibidos; o Rust recusa se as preferências mudaram desde então. O prompt
fixa a tarefa e o formato JSON `{summary, body}`; regras do projeto e diff vão delimitados, como
dados. A resposta passa pelo formato, prefixo, emoji, limite de título e redação do projeto, e o
índice é conferido de novo antes de entregar. "Usar no commit" leva título e corpo ao formulário
de commit do painel Git; o commit continua sendo ação do usuário. O consumo aparece quando a
ferramenta informa: tokens de entrada (incluindo cache) e de saída no Claude Code, total no Codex.

A ferramenta roda com argumentos fixos, em diretório temporário privado e vazio, em grupo de
processos próprio, com prompt pela entrada padrão, prazo de 120 s, saída limitada a 256 KiB e
cancelamento que encerra o grupo. Comandos exatos em [SECURITY](../SECURITY.md). Falta de login,
modelo inválido, saída fora do formato e prazo esgotado viram erros com orientação, e a geração
pode ser repetida após falha.

## PoC local — T043–T046

`ai_mock.rs` e `CommitPanel.vue` começaram como simulação determinística. Preview explícito
precede geração e mostra contexto staged filtrado e regras confiáveis. O resultado é título,
corpo e resumo, com campos editáveis; mudança de índice invalida a validação sem apagar a edição
manual. O painel não executa commit/push.

Configuração: `schemaVersion: 1` e `git.aiCommit` em `.arp/settings.json`. Opções suportadas:
`enabled`, `language` (`pt-BR`/`en`), `subjectPrefix`, `format` com `{summary}`/`{ticket}`
(ticket ausente é removido), `maxSubjectLength` (16–120), `includeDescription`, `includeEmoji`,
`promptFile` (somente `.arp/prompts/commit.md`), `diffScope` (somente `staged`) e `excludePaths`
(caminhos exatos/prefixos de diretório, sem glob). `provider`/`model` do projeto continuam sem
efeito: a ferramenta vem das preferências da conta. Campos desconhecidos no bloco de commit falham.

O prompt é exibido separado, redigido e enviado delimitado como dado, depois das instruções fixas
do ArP. Exclusões padrão de segredos não podem ser removidas pelo projeto. Filtragem não
garante detectar todo segredo: o usuário precisa revisar o contexto antes de gerar.

Previews ficam em memória, até quatro por workspace. Patch filtrado: 256 KiB; settings: 16 KiB;
prompt: 8 KiB; corpo: 8 KiB; envelope IPC: 1 MiB. Geração refaz o snapshot e compara digest e
política. Watch de `.git/index` é uma entrada interna fixa e exige confiança; não libera caminhos
`.git` no comando genérico de monitoramento. [Evidências e limites](../poc/evidence/us5.md).

## Recursos planejados para o produto

Interface de provedores: OpenAI, Anthropic, Gemini e Ollama local. Implementar incrementalmente e validar APIs reais. Modelo por tarefa e projeto, streaming, timeout, cancelamento, limites de tokens/custos quando mensuráveis, histórico opcional. Assinaturas de chat não equivalem necessariamente a créditos API.

Commit: obter branch/status e `git diff --cached` por padrão; selecionar contexto explícito; detectar/excluir segredos; mostrar o que será enviado; carregar regras globais e `.arp/prompts/commit.md` do projeto confiável; solicitar resposta estruturada (título, corpo, resumo); validar formato e tamanho; mostrar para edição; commit apenas após ação explícita. Detectar mudança do diff antes de confirmar; não inventar ticket nem detalhes ausentes. Histórico de commits opcional e autorizado. Não enviar alterações não staged por padrão.

Campos: idioma, provedor/modelo, formato, prefixos, limite de título, descrição, emoji, ticket, exemplos, instruções livres, escopo do diff. Placeholders: {{diff}}, {{branch}}, {{ticket}}, {{project}}, {{files}}, {{language}}, {{recent_commits}}. Formato exemplo: `[{ticket}] {summary}`. Diferenciar template do prompt. Regras de projeto podem sobrescrever preferências, nunca segurança. Contexto de código é dado não confiável. Chat sobre seleção/arquivos autorizados e explicação de classes no MVP. Edição multi-arquivo, revisão, documentação e testes gerados em fase posterior.
