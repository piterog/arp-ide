---
description: 'Tarefas da PoC desktop do ArP, organizadas por história e dependência'
---

# Tasks: PoC do ArP no Fedora

**Input**: [plano](plan.md), [especificação](spec.md), [pesquisa](research.md),
[modelo](data-model.md), [contratos](contracts/ipc.md) e [guia](quickstart.md).
Incrementos posteriores de terminal, comparação e Git têm aceite adicional em
[plano terminal/diff/Git](../../docs/tasks/001-terminal-diff-git.md); essa lista não substitui
as tarefas T047–T050 da conclusão da PoC.
**Tests**: exigidos pela especificação; testes específicos precedem a implementação da história.
**Organization**: preparação/base mínima do protótipo → histórias P1 → P2 → validação completa.
Os checkboxes desta lista registram a execução de cada tarefa.

## Format: `[ID] [P?] [Story] Description`

`[P]` permite trabalho independente em arquivos distintos após os pré-requisitos indicados.
Rótulos US mantêm a numeração da especificação, mesmo com a ordem por prioridade. Caminhos são
relativos à raiz do repositório. Citações `data-model.md: Entity.field` apontam aos campos
canônicos; as tarefas não redefinem seus limites.

## Path Conventions

Frontend `src/`; Rust `src-tauri/`; fixtures `fixtures/`; testes Rust `src-tauri/tests/`,
frontend/desktop `tests/`; ferramentas de validação `scripts/poc/`; evidências `docs/poc/`.

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: preparar o ambiente e as ferramentas sem afetar PHP/configurações profissionais.

- [x] T001 Criar `scripts/poc/inventory.py` e registrar `docs/poc/environment.json`/`.md` com os pré-requisitos reais, versões e proposta concreta de instalação; citar data-model.md: `EnvironmentSnapshot.fingerprint`, `EnvironmentSnapshot.versions`; obter autorização antes de instalar ferramentas. (FR-001)
- [x] T002 Após autorização de T001, preparar dependências Fedora/Rust, fixar versões/hashes e criar scaffold Tauri 2/Vue 3/TS/Pinia em `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` e lockfiles; definir binário privado `arp-poc` e registrar falhas de resolução. (FR-001, FR-020)
- [x] T003 Configurar scripts typecheck/lint/format:check/test:unit/test:desktop em `package.json`, `vitest.config.ts` e `tests/desktop/wdio.conf.ts`, mantendo tauri-driver/WebKitWebDriver e auditorias previstas no guia. (FR-018)
- [x] T004 Declarar matriz de 20 alvos, IDs e expectativas sem resultados em `fixtures/manifest.json`, incluindo casos dinâmicos exploratórios, e documentar preparação offline/Composer sem scripts em `fixtures/README.md`. (FR-005, FR-007, FR-016)

**Checkpoint**: ferramentas disponíveis e versões fixadas; falta de autorização ou dependência
fica como impedimento, não tarefa concluída. Não inicializar/publicar Git por consequência.

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: fronteira segura mínima e evidências do protótipo; não é a fundação do MVP.

- [x] T005 Implementar workspace por janela e tipos correspondentes em `src-tauri/src/core/workspace.rs` e `src/shared/contracts/poc.ts`, conforme data-model.md: `Workspace.id`, `Workspace.root`, `Workspace.trust`, `Workspace.phpTarget`, `Workspace.laravelMajor`. (FR-001, FR-005, FR-011)
- [x] T006 Implementar validação de caminho por handles e proteção contra escape/troca de symlinks em `src-tauri/src/security/paths.rs`, respeitando data-model.md: `Workspace.root`, `FileRevision.path` e o contrato IPC. (FR-011)
- [x] T007 Implementar registro de operações, orçamentos, cancelamento e coleta de filhos em `src-tauri/src/core/operation.rs`, conforme data-model.md: `Operation.id`, `Operation.workspaceId`, `Operation.state`, `Operation.budget`. (FR-015)
- [x] T008 Implementar erros estruturados e redação em `src-tauri/src/core/error.rs` e `src-tauri/src/security/redaction.rs`, sem logs de env/segredos nem falhas convertidas em sucesso. (FR-011, FR-018)
- [x] T009 Restringir comandos próprios e assets locais em `src-tauri/build.rs`, `src-tauri/permissions/poc.toml`, `src-tauri/capabilities/poc.json`, `src-tauri/tauri.conf.json` e `src-tauri/src/ipc/mod.rs`; configurar CSP e vínculo à janela conforme `contracts/ipc.md`. (FR-011, FR-016)
- [x] T010 Criar testes negativos de contratos, IDs cruzados e máquina de estados em `src-tauri/tests/ipc.rs` e `tests/unit/contracts.spec.ts`, incluindo limites e callback tardio; registrar comportamento antes/depois da implementação. (FR-011, FR-015)
- [x] T011 Implementar abertura/fechamento de uma e duas janelas com teardown em `src-tauri/src/lib.rs` e shell de painéis mínimos em `src/App.vue`; nenhum registro completo de plugins/módulos. (FR-015, FR-017)
- [x] T012 Implementar registros tipados de resultados em `src-tauri/src/core/evidence.rs`, conforme data-model.md: `ValidationResult.status`, `ValidationResult.classification`, `ValidationResult.evidence`, `ValidationResult.measurements`; impedir falhas exploratórias de mascarar incidentes de segurança. (FR-018)

**Checkpoint**: todos os testes da base passam; entradas sem autorização falham explicitamente.
Histórias só começam depois de T001–T012 concluídas, respeitando cada dependência real.

## Phase 3: User Story 1 - Editar arquivos sem perder conteúdo (Priority: P1)

**Goal**: abrir/editar/salvar/comparar e recuperar buffers sem perda silenciosa.
**Independent Test**: fixture de arquivos, sem linguagem, Git, terminal ou IA; seis cenários US1.

- [x] T013 [P] [US1] Criar fixtures Unicode/BOM/EOL, conflitos externos, permissões e recuperação e testes em `src-tauri/tests/filesystem.rs` e `fixtures/editor/`; registrar a baseline ausente de save/conflict/recovery antes das correções T015/T017. (FR-002, FR-004)
- [x] T014 [P] [US1] Criar testes de edição/foco/clipboard/revisão em `tests/unit/editor.spec.ts`, separando clipboard/IME/atalhos nativos para a sessão gráfica real T018. (FR-003)
- [x] T015 [US1] Implementar leitura e escrita segura com verificação de revisão em `src-tauri/src/services/filesystem.rs`, conforme data-model.md: `FileRevision.path`, `FileRevision.digest`, `FileRevision.encoding`; ligar comandos tipados sem aumentar escopo. (FR-002, FR-004)
- [x] T016 [US1] Implementar editor/diff, versões de buffer e workers ESM locais em `src/modules/editor/EditorPanel.vue` e `src/modules/editor/workers.ts`, preservando conteúdo e recursos offline no build. (FR-002, FR-003, FR-016)
- [x] T017 [US1] Implementar persistência/recuperação privada e tratamento de conflito em `src-tauri/src/services/recovery.rs` e `src/modules/editor/EditorPanel.vue`, revalidando revisão antes de salvar buffer recuperado. (FR-004)
- [x] T018 [US1] Executar cenários US1, IME/Unicode/clipboard/atalhos e arquivo grande na sessão real e registrar `docs/poc/evidence/us1.md`; manter não executados explícitos. (FR-002, FR-003, FR-004)

Estado em 2026-12-08: rodada online concluída com conflito/diff, recuperação e arquivo grande;
edição, navegação LSP, busca e ferramentas locais passaram offline. Seletor offline foi simulado;
o seletor real foi exercitado em sessão anterior. IME de conversão CJK não foi exercitado e não
é coberto por esse resultado. Ver `docs/poc/evidence/desktop.md` e `us1.md`.

**Checkpoint**: primeiro incremento demonstrável da PoC; ainda não é aceite do MVP.

## Phase 4: User Story 2 - Trabalhar com PHP 7 e posteriores (Priority: P1)

**Goal**: quatro recursos básicos por alvo e avaliação exploratória de Laravel dinâmico.
**Independent Test**: serviço por stdio sobre fixture conhecida; editor pode ser substituído por
harness de teste sem alterar esperado/observado. Integração visual depende de US1.

- [x] T019 [US2] Preparar dependências legítimas e expectativas por versão em `fixtures/php/`, `fixtures/laravel/` e `fixtures/manifest.json`, com locks/hashes, Composer sem scripts/plugins e erros de plataforma/auditoria visíveis; não gerar stubs ou executar Artisan. (FR-005, FR-007)
- [x] T020 [US2] Criar testes de lifecycle/posição/encoding/cancelamento e recursos esperados em `src-tauri/tests/language.rs`, incluindo PHP 7.0, ferramentas ausentes, callbacks obsoletos e casos dinâmicos classificados. (FR-006, FR-007, FR-015)
- [x] T021 [US2] Implementar instalação isolada configurável do analisador e stdio LSP em `src-tauri/src/services/language.rs`, validando URI/método e separando runtime e alvo conforme data-model.md: `Workspace.phpTarget`, `Workspace.laravelMajor`, `Operation.budget`. (FR-005, FR-006)
- [x] T022 [US2] Integrar completion/definition/references/diagnostics ao Monaco em `src/modules/language/lsp.ts`, com posições negociadas, versão de documento e cancelamento. (FR-006, FR-015)
- [x] T023 [US2] Executar os quatro casos básicos das 20 linhas e os casos Eloquent/Facades previstos em `fixtures/manifest.json`, registrando `docs/poc/evidence/us2.md` com limitações, expected/actual e status por caso, sem exigir cobertura dinâmica completa. (FR-005, FR-006, FR-007)

**Checkpoint**: comportamento básico demonstrado ou falhas/impedimentos explícitos; não declarar
suporte às versões só porque a configuração permite selecioná-las.

## Phase 5: User Story 4 - Verificar limites de acesso e segredos (Priority: P1)

**Goal**: comprovar autorização, integridade dos sentinelas e falha segura do cofre.
**Independent Test**: chamadas negativas e segredos fictícios, sem serviços de linguagem ou IA.

- [x] T024 [P] [US4] Criar regressões para traversal, symlink trocado durante acesso, permissões e isolamento de janela em `src-tauri/tests/security.rs` e `fixtures/security/`, sem depender apenas de canonicalização ou mock frontend. (FR-011)
- [x] T025 [P] [US4] Criar testes de cofre disponível/indisponível, redação e falha de cleanup em `src-tauri/tests/credentials.rs`, com valor exclusivamente fictício. (FR-012)
- [x] T026 [US4] Implementar probe Secret Service via crate `secret-service` em `src-tauri/src/services/credentials.rs`, conforme data-model.md: `CredentialProbe.reference`; expor somente status e remover o item de teste. (FR-012)
- [x] T027 [US4] Integrar restrições/erros ao IPC e corrigir regressões observadas em `src-tauri/src/ipc/mod.rs`, `src-tauri/src/security/paths.rs` e `src-tauri/tauri.conf.json`; verificar CSP/workers no build, sem ampliar permissões para contornar falhas. (FR-011, FR-012, FR-016)
- [x] T028 [US4] Executar cenários negativos e de cofre na sessão real e registrar `docs/poc/evidence/us4.md`, com sentinelas intactos e zero segredos fictícios nos canais inspecionados. (FR-011, FR-012)

**Checkpoint**: incidente de segurança/integridade é bloqueante, inclusive em cenário exploratório.

## Phase 6: User Story 6 - Decidir com evidências se a base deve avançar (Priority: P1)

**Goal**: preparar instrumentos e relatório reproduzível; coleta completa ocorre na fase final.
**Independent Test**: coletores podem ser testados com processos controlados e dados sintéticos
identificados como teste; esses dados nunca entram como benchmark real do ArP.

- [x] T029 [US6] Criar testes de identidade de execução, árvore de processos, unidades PSS/RSS, ausência de dados e classificação em `tests/integration/measurement_test.py`; incluir falha exploratory versus falha required. (FR-017, FR-018)
- [x] T030 [US6] Implementar agregação/validação dos resultados em `scripts/poc/validate.py`, conforme data-model.md: `ValidationResult.status`, `ValidationResult.classification`, `ValidationResult.evidence`, `ValidationResult.measurements`, `EnvironmentSnapshot.fingerprint`; respeitar os códigos de saída do guia. (FR-018)
- [x] T031 [US6] Implementar coleta repetida de memória/CPU/startup/latência e filhos em `scripts/poc/measure.py`, incluindo processos controlados do baseline e cenário sem projeto, frio/quente, repouso, edição, busca, duas janelas e fechamento; não alterar cache global nem processos de trabalho. (FR-017)
- [x] T032 [US6] Implementar geração de `docs/poc/results.md` a partir de dados reais em `scripts/poc/validate.py` e preparar `docs/poc/decision.md` com estado aguardando proprietário; preservar falhas, limitações de versões e não executados sem recomendar avanço automático. (FR-018, FR-019, FR-020)

**Checkpoint**: instrumentos testados; o relatório de aceite só será preenchido com coleta real
após todas as histórias, em T048. A prioridade P1 da instrumentação não muda essa dependência.

## Phase 7: User Story 3 - Validar ferramentas locais (Priority: P2)

**Goal**: terminal autorizado, ciclo Git com remoto local, busca e alterações externas.
**Independent Test**: repos/diretórios temporários com expectativas, sem IA ou linguagem.

- [x] T033 [P] [US3] Criar testes de PTY/resize/saída intensa/cancelamento/fechamento em `src-tauri/tests/processes.rs`. (FR-008, FR-015)
- [x] T034 [P] [US3] Criar fixtures de repo/remote bare e testes de status/diff/stage/unstage/commit/pull/push, conflito e sucesso parcial em `src-tauri/tests/git.rs` e `fixtures/git/README.md`. (FR-009)
- [x] T035 [P] [US3] Criar testes de busca/exclusões/regex/cancelamento e mudança externa em `src-tauri/tests/search.rs`. (FR-010, FR-015)
- [x] T036 [P] [US3] Implementar PTY por sessão e encerramento da árvore de filhos em `src-tauri/src/services/terminal.rs`, respeitando o contrato IPC e a autorização de workspace. (FR-008, FR-015)
- [x] T037 [P] [US3] Implementar comandos Git permitidos, argumentos separados e serialização por repo em `src-tauri/src/services/git.rs`, sem autenticação externa ou rollback presumido no cancelamento. (FR-009)
- [x] T038 [P] [US3] Implementar ripgrep incremental e monitoramento notify em `src-tauri/src/services/search.rs`, preservando revisão de buffers e limites/cancelamento. (FR-010, FR-015)
- [x] T039 [US3] Integrar xterm.js e comandos tipados em `src/modules/terminal/TerminalPanel.vue` e `src-tauri/src/ipc/mod.rs`, sem plugin shell genérico. (FR-008)
- [x] T040 [US3] Integrar status/diff/staging e operações explícitas em `src/modules/git/GitPanel.vue` e `src-tauri/src/ipc/mod.rs`, com mensagens de erro e sucesso parcial. (FR-009)
- [x] T041 [US3] Integrar busca/cancelamento e sinalização de mudanças externas em `src/modules/search/SearchPanel.vue`, `src/modules/editor/EditorPanel.vue` e `src-tauri/src/ipc/mod.rs`. (FR-010)
- [x] T042 [US3] Executar cenários de ferramentas locais, falhas e fechamento e registrar `docs/poc/evidence/us3.md`, sem operar repositório profissional. (FR-008, FR-009, FR-010, FR-015)

**Checkpoint**: ciclo local reproduzível e nenhum processo de sessão residual nos cenários testados.

## Phase 8: User Story 5 - Avaliar sugestão de commit sem envio externo (Priority: P2)

**Goal**: preview autorizado e mensagem mock revisável, sem ações automáticas.
**Independent Test**: diff sintético com mock; não depende da UI Git. Integração real usa serviço Git
após T037; os testes do contexto podem usar entrada controlada antes disso.

- [x] T043 [US5] Criar regressões de staged/unstaged, exclusão de segredos, prompt não confiável, instrução maliciosa, diff alterado, erro e cancelamento em `src-tauri/tests/ai_mock.rs` e `tests/unit/commit.spec.ts`. (FR-013, FR-014)
- [x] T044 [US5] Implementar contexto filtrado e mock determinístico em `src-tauri/src/services/ai_mock.rs`, conforme data-model.md: `SuggestionContext.diffDigest`, `SuggestionContext.promptTrusted`, `SuggestionContext.state`; reutilizar Git/redação sem expor segredos ou abrir rede. (FR-013, FR-014)
- [x] T045 [US5] Integrar preview, edição da resposta, mudança do diff e cancelamento em `src/modules/ai/CommitPanel.vue` e `src-tauri/src/ipc/mod.rs`, sem botão que execute ação automática de IA. (FR-013, FR-014)
- [x] T046 [US5] Executar os cinco cenários US5 e registrar `docs/poc/evidence/us5.md`, verificando que nenhum arquivo, commit, push ou envio externo foi causado pelo mock. (FR-013, FR-014)

**Checkpoint**: fluxo demonstrável com regras de projeto e controle explícito, sem provedor real.

## Phase 9: Polish & Cross-Cutting Concerns

- [x] T047 Implementar e executar o smoke desktop de todas as superfícies em `tests/desktop/` (smokes por superfície e integrado), cobrindo duas janelas, teardown e drivers disponíveis; registrar não executados explicitamente em `docs/poc/evidence/desktop.md`. Execuções Fedora novas em 2026-12-11 para comparação Git e encerramento abrupto, mais suíte desktop padrão (13 specs, 5 casos passaram, 8 condicionais ignorados). (FR-015, FR-018)
- [x] T048 Após T018, T023, T028, T032, T042, T046 e T047, consolidar matriz/offline, evidências e medições disponíveis em `docs/poc/results.json`, `docs/poc/results.md` e `docs/poc/evidence/`. O agregado preserva as tentativas e falhas exploratórias; limitações de desktop, isolamento e medições estão discriminadas. Por decisão do proprietário em 2026-12-08, comparação com PhpStorm deixou de ser requisito. (FR-001–FR-018)
- [x] T049 Executar checks Rust/frontend/auditorias definidos em `quickstart.md` e registrar saídas redigidas em `docs/poc/evidence/quality.md`; corrigir regressões ou expor impedimentos, sem ignorar falhas. (FR-011, FR-018)
- [x] T050 Entregar recomendação fundamentada e obter decisão do proprietário em `docs/poc/decision.md`; atualizar `docs/ROADMAP.md` e `CHANGELOG.md` com resultados reais, mantendo o avanço incremental sujeito aos limites aprovados e sem prometer Linux universal. O proprietário aceitou a PoC em 2026-12-14 e autorizou avançar para a fundação incrementalmente. (FR-019, FR-020)

## Dependencies & Execution Order

### Phase Dependencies

Setup T001 → T002 → T003/T004 → base T005–T012. Nenhuma instalação ocorre antes da autorização
obtida em T001. Na base: workspace precede caminhos; operações/erros precedem IPC, testes e shell;
T012 pode ser implementada após os tipos/erros. Depois executar histórias em pequenos incrementos.

### User Story Dependencies

| História | Dependências         | Independência / integração                                                 |
| -------- | -------------------- | -------------------------------------------------------------------------- |
| US1      | base                 | arquivos; não usa outras histórias                                         |
| US2      | base e fixtures T019 | harness independente; integração Monaco T022 após T016                     |
| US4      | base                 | sentinelas/cofre, sem linguagem ou IA                                      |
| US6      | base                 | instrumentos testáveis isolados; coleta final T048 após todas as histórias |
| US3      | base                 | serviços testáveis isolados; UI diff/watch após US1                        |
| US5      | base                 | contexto testável com mock; integração Git T044 após T037                  |

Dentro de cada história, registrar a falha esperada dos testes novos antes da implementação e
exigir que passem depois; modelo/serviço precedem UI. US6 não depende da execução completa de
P2 para instrumentar; T048 depende de P1 e P2 para preencher o relatório real.

### Parallel Opportunities

US1: T013 e T014. US4: T024 e T025. US3: T033/T034/T035; depois T036/T037/T038.
Cada grupo opera em arquivos distintos com pré-requisitos satisfeitos. T039–T041 não são
paralelas porque alteram IPC compartilhado. Não paralelizar medições de desempenho.

## Parallel Examples by Story

| História | Exemplo seguro depois dos pré-requisitos                                                 |
| -------- | ---------------------------------------------------------------------------------------- |
| US1      | T013 filesystem e T014 frontend em arquivos distintos                                    |
| US2      | preparar fixtures T019 antes dos testes; execução sequencial para resultados comparáveis |
| US4      | T024 caminhos e T025 cofre independentes                                                 |
| US6      | medições sequenciais; não paralelizar baseline e aplicação                               |
| US3      | T033/T034/T035 e, após testes, T036/T037/T038                                            |
| US5      | sequência T043 → T044 → T045 → T046; sem paralelismo que altere o digest                 |

## Implementation Strategy

Primeiro incremento: Setup + base + US1. Demonstrar edição segura e validar antes de ampliar.
Isso não é o MVP R01–R10 nem autoriza publicação. Seguir com PHP, segurança e instrumentação,
acrescentar ferramentas locais e mock, e só então coletar o relatório completo. Não substituir
falhas required por sucesso exploratório, não instalar IDE Helper automaticamente e não executar
projetos reais. Novas dúvidas de escopo são devolvidas ao proprietário; mudanças relevantes
exigem ADR e aprovação. Nenhuma tarefa da fundação do produto é executada por este documento.

## Requirement Coverage

| Requisito | Tarefas principais                                         |
| --------- | ---------------------------------------------------------- |
| FR-001    | T001, T002, T048                                           |
| FR-002    | T013, T015, T016, T018                                     |
| FR-003    | T014, T016, T018                                           |
| FR-004    | T013, T015, T017, T018                                     |
| FR-005    | T004, T005, T019, T021, T023                               |
| FR-006    | T020, T021, T022, T023                                     |
| FR-007    | T004, T019, T020, T023                                     |
| FR-008    | T033, T036, T039, T042                                     |
| FR-009    | T034, T037, T040, T042                                     |
| FR-010    | T035, T038, T041, T042                                     |
| FR-011    | T005, T006, T008, T009, T010, T024, T027, T028, T049       |
| FR-012    | T025, T026, T027, T028                                     |
| FR-013    | T043, T044, T045, T046                                     |
| FR-014    | T043, T044, T045, T046                                     |
| FR-015    | T007, T010, T011, T020, T022, T033, T036, T038, T042, T047 |
| FR-016    | T004, T009, T016, T027, T048                               |
| FR-017    | T011, T029, T031, T048                                     |
| FR-018    | T003, T008, T012, T030, T032, T047, T048, T049             |
| FR-019    | T032, T050                                                 |
| FR-020    | T002, T032, T050                                           |
| SC-001    | T012, T030, T032, T048                                     |
| SC-002    | T013, T015, T017, T018                                     |
| SC-003    | T004, T019, T020, T023                                     |
| SC-004    | T033–T042                                                  |
| SC-005    | T024–T028, T043, T046                                      |
| SC-006    | T007, T029, T031, T048                                     |
| SC-007    | T032, T048, T050                                           |

## Notes

50 tarefas: preparação 4, base 8, US1 6, US2 5, US4 5, US6 4, US3 10, US5 4, finalização 4.
A checklist de requisitos está em 16/16; isso revisa qualidade documental, não execução destas
tarefas. Git não foi inicializado; commits e publicação não são consequência automática do fluxo.
