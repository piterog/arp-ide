# Fila 002 — candidata pessoal do ArP

[Plano](plan.md) · [Pacotes por agente](agentes.md) · [Interfaces](contracts/integracao.md) · [Demonstrações](quickstart.md)

ADRs 014 a 016 aprovadas. Ver [evidências](../../docs/evidence/002-ide-diaria.md). IDs locais à especificação 002. [P] indica arquivos independentes depois dos pré-requisitos. A, B e C são posições reutilizáveis por rodada. O coordenador é o único a marcar caixas, integrar arquivos centrais e registrar evidências. Cada agente inclui na própria entrega a regressão pertinente e reporta o resultado real.

## Fase 1 · Preparação

- [x] T001 Coordenador · Confirmar os pontos de integração em `src/App.vue` e `src-tauri/src/ipc/mod.rs`. Preparar a proposta D1 em `docs/decisions/014-workspace-discovery.md` conforme [contrato](contracts/integracao.md). Encaminhar para decisão sem bloquear layout e abas.

## Fase 2 · Base compartilhada

- [x] T002 Coordenador · Publicar tipos mínimos de alvo, entrada, estado de aba e eventos em `src/shared/contracts/workbench.ts`. Fixar assinaturas e exemplos de uso de [data-model.md](data-model.md) para `Document.key`, `Entry.path`, `Entry.kind` e `Window.active`. Liberar os três pacotes da rodada 1.

## Fase 3 · US1 · Editor de projeto · P1

Aceite independente pela demonstração 1. A e B podem entregar o editor com abertura manual e por busca enquanto C completa a árvore.

- [x] T003 [P] [US1] A · Montar `src/layouts/WorkbenchLayout.vue` com explorer à esquerda, abas e editor no centro, ferramentas inferiores, acesso à IA, barra de status e boas-vindas sem projeto. Tratar janela estreita e foco visível.
- [x] T004 [US1] A · Em `src/layouts/WorkbenchLayout.vue` e `src/shared/commands/registry.ts`, adicionar redimensionamento, recolhimento e comandos contextuais sem iniciar ferramentas. Depois de T003.
- [x] T005 [P] [US1] B · Em `src/modules/editor/documents.ts` e `src/modules/editor/monaco.ts`, separar modelo e superfície, preservar desfazer e posição e consolidar aberturas concorrentes conforme [data-model.md](data-model.md) para `Document.key`, `Document.revision`, `Document.view` e `Window.active`.
- [x] T006 [US1] B · Após T005, compor abas e salvamento em `src/modules/editor/EditorWorkspace.vue` e `src/modules/editor/EditorPanel.vue`. Agregar alterações conforme [data-model.md](data-model.md) para `Document.dirty` e `Window.dirty`. Agrupar watch, manter recuperação por documento, proteger fechamento e liberar recursos.
- [x] T007 [P] [US1] C · Implementar `src/modules/explorer/ExplorerPanel.vue` com navegação por teclado, expansão sob demanda, atualização, estado vazio, limite e erro. Emitir abertura por caminho. Desenvolver com entradas de demonstração isoladas enquanto D1 estiver pendente.
- [x] T008 [US1] C · Após aprovação de D1, implementar listagem por descritor em `src-tauri/src/services/explorer.rs` e adaptador em `src/modules/explorer/client.ts` conforme [data-model.md](data-model.md) para `Entry.path` e `Entry.kind`. Conectar a T007 e verificar recusa de caminho externo e janela indevida.
- [x] T009 [US1] Coordenador · Integrar T004, T006 e T007 em `src/App.vue`, incluindo o salto da busca, salvamento ativo e proteção de fechamento nativo. Registrar T008 nas fronteiras centrais indicadas em [agentes.md](agentes.md) assim que disponível. Entregar o percurso com duas abas e registrar separadamente a disponibilidade da árvore em `docs/evidence/002-ide-diaria.md`.

## Fase 4 · US2 · Navegação PHP · P1

Execução em paralelo com US3. A busca por nome e a navegação PHP têm entradas independentes. Aceite pela demonstração 2 de PHP.

- [x] T010 [P] [US2] A · Criar seleção rápida em `src/modules/search/QuickOpen.vue`, com teclado, caminhos completos relativos e resultados recentes das abas. Preservar filtros, regex e cancelamento de `src/modules/search/SearchPanel.vue`.
- [x] T011 [US2] A · Após D1 e T010, conectar busca por nome ao mecanismo limitado de descoberta em `src-tauri/src/services/search.rs` e `src/modules/search/QuickOpen.vue`. Descartar consultas antigas, indicar limites e respeitar ignores.
- [x] T012 [P] [US2] B · Em `src/modules/language/lsp.ts`, `src/modules/language/session.ts` e `src-tauri/src/services/language.rs`, vincular destinos e diagnósticos ao workspace e à versão correta. Manter uma sessão por workspace confiável e indicar analisador indisponível.
- [x] T013 [US2] B · Após T012, conectar definição, referências e retorno a `src/modules/editor/EditorWorkspace.vue` e `src/modules/editor/monaco.ts`. Preservar seleção e posição conforme [data-model.md](data-model.md) para `Document.view`. Expor também o ponto de entrada da comparação de dois caminhos para US3.
- [x] T014 [US2] Coordenador · Integrar T011 e T013 em `src/App.vue` e `src/shared/commands/registry.ts`. Registrar o comando de busca por nome conforme D1. Verificar definição e retorno em uma amostra Composer e registrar limitações em `docs/evidence/002-ide-diaria.md`.

## Fase 5 · US3 · Terminal, comparação e Git · P1

C avança junto com A e B da fase 4. Aceite pela demonstração 2 de terminal e Git, mesmo sem Phpactor.

- [x] T015 [P] [US3] C · Ajustar `src/modules/terminal/TerminalPanel.vue` e `src/modules/terminal/TerminalSession.vue` ao painel recolhível, com foco, redimensionamento ao reaparecer e sessões preservadas. Manter início explícito e encerramento na revogação.
- [x] T016 [US3] C · Em `src/modules/explorer/ExplorerPanel.vue` permitir selecionar dois arquivos para comparação e emitir o par. Em `src/modules/git/GitPanel.vue` emitir abertura de arquivo existente e tratar ausências. Depende da interface de T007.
- [x] T017 [US3] C · Em `src/modules/git/GitPanel.vue` integrar estado da seleção, diff staged/unstaged, atualização após stage e revisão de commit local. Sinalizar estado obsoleto e mudanças ainda em memória. Preservar acesso ao histórico, branches e recuperação atual.
- [x] T018 [US3] Coordenador · Ligar T015–T017 e a entrada de comparação de T013 em `src/App.vue`, `src/modules/editor/FileComparison.vue` e `src/shared/commands/registry.ts`. Integrar após os demais editores desses arquivos. Demonstrar alternância, comparação e commit em repositório descartável.

## Fase 6 · US4 · Criação e continuidade · P2

A retomada de projeto usa a ADR 016. Ctrl+E lista os recentes da abertura atual.

Antecipar T019 durante a segunda rodada. Após os contratos pertinentes, A, B e C trabalham em arquivos distintos. Aceite pela demonstração 3.

- [x] T019 Coordenador · Preparar D2 em `docs/decisions/015-create-entry.md` e D3 em `docs/decisions/016-private-session.md`, obter as decisões pertinentes e fixar interfaces em `src/shared/contracts/workbench.ts`. Separar o que pode funcionar só em memória.
- [x] T020 [P] [US4] A · Em `src/modules/workspace/session.ts` e, após D3, `src-tauri/src/services/session.rs`, guardar e restaurar [data-model.md](data-model.md) para `Session.layout`. Revalidar a raiz após nova escolha, abrir sob demanda, pular ausências com aviso e oferecer recuperação separadamente.
- [x] T021 [P] [US4] B · Criar `src/modules/settings/EditorSettings.vue` e, após D3, `src-tauri/src/services/settings.rs` conforme [data-model.md](data-model.md) para `Preferences.editor`. Aplicar alterações no Monaco, validar limites, restaurar padrões e manter preferências separadas do texto.
- [x] T022 [P] [US4] C · Após D2 e T008, criar arquivo vazio ou diretório via `src-tauri/src/services/explorer.rs` e `src/modules/explorer/ExplorerPanel.vue`. Verificar colisão, nome e pai. Atualizar apenas a pasta afetada e abrir o arquivo criado.
- [x] T023 [US4] Coordenador · Integrar T020–T022 em `src/App.vue` e nas fronteiras centrais. Demonstrar criação e reabertura em duas pastas distintas, registrando isolamento e limites em `docs/evidence/002-ide-diaria.md`.

## Fase 7 · Candidata privada

- [x] T024 Coordenador · Após os marcos, consolidar verificações comuns, auditorias de release e uma demonstração integrada pelo [quickstart.md](quickstart.md). Gerar o binário local usando `src-tauri/tauri.conf.json`. Registrar localização, reprodução, falhas e integridade em `docs/evidence/002-ide-diaria.md`.
- [x] T025 Coordenador · Atualizar `docs/ROADMAP.md`, `CHANGELOG.md` e `START-HERE.md` com o estado real. Preparar em `docs/evidence/002-ide-diaria.md` o roteiro do piloto pessoal e a lista de bloqueios por frequência e impacto. Só registrar o dia de uso após o relato real.

## Dependências e ordem de integração

T001 → T002 → US1 → (US2 e US3 em paralelo) → US4 → candidata. O núcleo de T009 com abas libera a segunda rodada. A listagem pode seguir pendente de D1. T014 e T018 têm o mesmo dono e são integradas em sequência. US3 precisa apenas do método de comparação de T013, sem depender de análise PHP ativa. T019 pode correr junto com US2 e US3. D2 libera criação e D3 libera persistência independentemente. Não marcar histórias parciais como completas.

**25 tarefas** — 2 de preparação, 7 de US1, 5 de US2, 4 de US3, 5 de US4 e 2 de entrega. A primeira fração utilizável é US1. O [roteiro de despacho](agentes.md) detalha a divisão por arquivo.
