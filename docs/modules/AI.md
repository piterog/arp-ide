# IA e commits personalizados

## Sugestão de commit pela ferramenta da conta — 004 / ADR 021

Em Editar › Preferências de IA o usuário escolhe Claude Code, Codex ou nenhuma ferramenta, e um
modelo opcional (até 64 caracteres `[A-Za-z0-9._:-]`, sem começar por sinal). A escolha fica em
`workbench/ai.json` na pasta privada do ArP, nunca no projeto. O diálogo mostra se a ferramenta
foi encontrada e seu estado de validação, e avisa que modelos leves já dão conta de mensagens de commit.
`ai_tools.rs` procura só os nomes fixos `claude` e `codex` no `PATH` e em `~/.local/bin`:
arquivo comum, executável, do usuário ou do root e sem escrita para grupo ou outros.

Pela [ADR 035](../decisions/035-versoes-ferramentas-ia.md), a geração está temporariamente
bloqueada para ferramentas reais: registros de produção continuam vazios até qualificação
e aceite por provedor. G1 foi aprovado e o mecanismo de identidade está integrado, com provas
sintéticas privadas; isso não valida versões instaladas. Status só descobre presença e não
executa `--version` de candidato não aprovado. Prévia, texto manual e Git continuam disponíveis.

Quando houver ferramenta validada, o painel Assistente prepara a prévia e mostra a ferramenta, a versão, o modelo e o destino
(Anthropic ou OpenAI). "Enviar e gerar sugestão" é a autorização do envio. O pedido leva o
token opaco da preparação, ferramenta e modelo exibidos; o Rust consome a tentativa e recusa
se preferências, contexto, confiança ou política divergirem. O prompt
fixa a tarefa e o formato JSON `{summary, body}`; regras do projeto e diff vão delimitados, como
dados. A resposta passa pelo formato, prefixo, emoji, limite de título e redação do projeto, e o
índice é conferido de novo antes de entregar. "Usar no commit" leva título e corpo ao formulário
de commit do painel Git; o commit continua sendo ação do usuário. O consumo aparece quando a
ferramenta informa: tokens de entrada (incluindo cache) e de saída no Claude Code, total no Codex.

A ferramenta roda com argumentos fixos, em diretório temporário privado e vazio, em grupo de
processos próprio, com prompt pela entrada padrão, prazo de 120 s, saída limitada a 256 KiB e
cancelamento que encerra o grupo. Comandos exatos em [SECURITY](../SECURITY.md). Falta de login,
modelo inválido, saída fora do formato e prazo esgotado viram erros com orientação, e a geração
pode ser repetida após nova preparação/revisão, inclusive depois de falha.

## Identidade e custódia integradas · G1 · 31/12/2026

`ai_tools/identity.rs` resolve instalação por descritores, valida pais/links/permissões
e captura com cópia limitada em arquivo anônimo de disco `O_TMPFILE|O_EXCL`. Worker
interno do ArP habilita fs-verity; política verifica identidade/origem/runtime/perfil
e versão antes de disponibilizar autorização. Consulta e geração usam o mesmo arquivo,
sem reabrir o pathname original. Sem suporte, recusa sem fallback para memfd/caminho.

Até um artefato de 384 MiB por processo, admissão de 400 MiB por st_blocks quando
reportável, buffers até 4 MiB, preparo 5 s, consulta 5 s e retenção ociosa 60 s.
Expiração fecha a custódia por timer cancelável; consumo transfere o arquivo à operação
até coleta, preservando geração 120 s. Cancelamento de descarte/revogação/fechamento
é o mesmo do OperationRegistry. Tetos não são quota física universal nem memória
total da CLI/cache do kernel; interrupção instantânea de syscall não foi demonstrada.

`ContextPreview.generation` pode ser nulo; status não autoriza envio. Token obrigatório
e metadados não expõem caminho, digest de executável ou FD ao frontend. Seleção é
confirmada; contexto/regras/confiança conferidos antes/depois e entrega tardia revalidada.
Código legado de mocks não é rota IPC. Fixtures de política/locator atuais existem só
em `cfg(test)`, ausentes dos apps. Teste do comando completo/interface depende da
separação T093–T096, sem ser qualificação real ou conclusão da US5.
[Contrato](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/contracts/interface.md) ·
[evidência](../evidence/012-fedora-1-0.md) ·
[desenho desktop para aceite](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/fixture-desktop.md).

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
O título, o corpo e o resumo retornados também passam pela redação existente antes do IPC;
essa filtragem não garante detectar todos os segredos na resposta.

Se o índice ou as regras do projeto mudarem durante a geração, o backend recusa a resposta como
obsoleta. A interface preserva a edição de uma sugestão anterior, mas impede transferi-la ao
formulário de commit até preparar contexto e gerar novamente; rascunho inteiramente manual
continua utilizável. Revogar confiança também desabilita o uso. A validação desta rodada usou
ferramentas simuladas; limites e resultados constam na [evidência 012](../evidence/012-fedora-1-0.md).

Previews ficam em memória, até quatro por workspace. Patch filtrado: 256 KiB; settings: 16 KiB;
prompt: 8 KiB; corpo: 8 KiB; envelope IPC: 1 MiB. Geração refaz o snapshot e compara digest e
política. Watch de `.git/index` é uma entrada interna fixa e exige confiança; não libera caminhos
`.git` no comando genérico de monitoramento. [Evidências e limites](../poc/evidence/us5.md).

## Recursos planejados para o produto

Interface de provedores: OpenAI, Anthropic, Gemini e Ollama local. Implementar incrementalmente e validar APIs reais. Modelo por tarefa e projeto, streaming, timeout, cancelamento, limites de tokens/custos quando mensuráveis, histórico opcional. Assinaturas de chat não equivalem necessariamente a créditos API.

Commit: obter branch/status e `git diff --cached` por padrão; selecionar contexto explícito; detectar/excluir segredos; mostrar o que será enviado; carregar regras globais e `.arp/prompts/commit.md` do projeto confiável; solicitar resposta estruturada (título, corpo, resumo); validar formato e tamanho; mostrar para edição; commit apenas após ação explícita. Detectar mudança do diff antes de confirmar; não inventar ticket nem detalhes ausentes. Histórico de commits opcional e autorizado. Não enviar alterações não staged por padrão.

Campos: idioma, provedor/modelo, formato, prefixos, limite de título, descrição, emoji, ticket, exemplos, instruções livres, escopo do diff. Placeholders: {{diff}}, {{branch}}, {{ticket}}, {{project}}, {{files}}, {{language}}, {{recent_commits}}. Formato exemplo: `[{ticket}] {summary}`. Diferenciar template do prompt. Regras de projeto podem sobrescrever preferências, nunca segurança. Contexto de código é dado não confiável. Chat sobre seleção/arquivos autorizados e explicação de classes no MVP. Edição multi-arquivo, revisão, documentação e testes gerados em fase posterior.

## Inventário para a 1.0 Fedora · 009

Levantamento estático do código e da documentação, sem nova chamada aos provedores:

| Capacidade | Estado observado | Limite para 1.0 |
| --- | --- | --- |
| Preferências Codex/Claude Code | Seleção, modelo e detecção disponíveis nas preferências; persistência em novo processo exercitada em fixture | Direção da configuração inicial aprovada na ADR 033; componente e leitura interna parciais ainda não estão integrados. Adiamento entre reinícios e proteção contra escolha obsoleta permanecem pendentes. Detectar executável não comprova login. |
| Mensagem de commit | Prévia, consentimento, ferramentas da conta, validação de índice e edição documentados na ADR 021 | Revisar regressões e resultados com os critérios atuais da 1.0. |
| Chat contextual e explicação | Planejados; não há fluxo de conversa correspondente no contrato atual | Necessitam interface, seleção e prévia do contexto, contenção, consentimento e testes. |

As [chamadas reais anteriores com conteúdo sintético](../evidence/004-ia-e-git-rapido.md) têm escopo restrito e não validam chat. Não se pressupõe instalação, login ou envio automático.


## Preferências ampliadas · melhoria planejada P2 · 31/12/2026

O proprietário pediu substituir modelo digitado por select e adicionar preferências
de sugestão: remoção de coautoria de IA, Português/Inglês, identificação branch/tarefa,
descrição, emojis, Conventional Commits e limite do título. Planejamento em
[preferencias.md](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/preferencias.md),
subfila T108–T120. As opções de usar commits anteriores foram retiradas; staged atual
permanece a base. Controles ainda não implementados: os prints anteriores mostram o
estado existente com modelo digitado, não o novo desenho. Nenhuma CLI real habilitada.


## Validação desktop offline · G2 · 31/12/2026

Build dedicado `us5-desktop-fixture`, debug-only, identificador/badge e binário próprios,
executa somente ELF sintéticos embutidos e política compilada da fixture. Release
normal mantém política vazia e não inclui esse código. AiTool/draft/generate por
pathname existem apenas nos testes internos; suas regressões foram preservadas.

T085/T092/T094–T096 concluídas: revisão/edição pelo frontend, 32 verificações do ai_start
real nos dois provedores falsos e fechamento nativo/coleta em duas janelas. Teste
bloqueado/manual do release passou separadamente. G2 não qualifica CLI real; origem,
runtime, opções e autorização específica G3 ainda faltam. Scripts/limites/evidências
em [quickstart US5](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/quickstart.md).
