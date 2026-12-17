# Tarefas 003 · Melhorias do piloto do ArP

[Plano](plan.md) · [Histórias](spec.md) · [Pesquisa](research.md) · [Modelo](data-model.md) · [Interface](contracts/interface.md) · [Validação](quickstart.md)

Concluída em 17/12/2026 com as [evidências da rodada](../../docs/evidence/003-melhorias-piloto.md). As caixas marcadas identificam tarefas concluídas. Caminhos a partir da raiz do repositório. [P] indica trabalho em arquivos distintos após os pré-requisitos. Uma tarefa de regressão prepara os casos antes do código e a integração da história exige demonstrá-los.

## Fase 1 · Preparação

- [X] T001 [P] Registrar em `docs/evidence/003-melhorias-piloto.md` o ambiente Fedora, versão, tempo de abertura de referência e comportamento anterior de cada cenário de `specs/003-melhorias-piloto/quickstart.md` em pastas descartáveis.
- [X] T002 [P] Conferir os seletores, atalhos, IPC e consumidores atuais de `specs/003-melhorias-piloto/contracts/interface.md`, registrando divergências e responsáveis por arquivos compartilhados no mesmo documento.

## Fase 2 · Base comum

- [X] T003 Após T001 e T002, consolidar em `specs/003-melhorias-piloto/contracts/interface.md` a matriz de disponibilidade sem pasta, com projeto, com confiança e durante fechamento. Conferir as fronteiras com `src/App.vue` e `src-tauri/src/ipc/mod.rs` e registrar os pontos que dependem das decisões D1–D3.

A base libera todas as histórias. Cada decisão bloqueia somente a respectiva mudança relevante.

## Fase 3 · US1 · P1 · Abertura e pasta atual

Meta e aceite independente — abrir as duas fixtures pelo seletor e pela CLI sem perguntar a versão quando detectável. Sem resposta segura, adiar e continuar editando. Identificar cada pasta no rodapé e não recuperar confiança.

- [X] T004 [P] [US1] Propor D1 em `docs/decisions/018-alvo-composer.md` com a revisão da ADR 017, leitura prévia, rótulo privado e mudança de IPC. Registrar aprovação do proprietário antes de T007.
- [X] T005 [P] [US1] Preparar regressões em `src-tauri/tests/workspace.rs` e `src-tauri/tests/language.rs` para a tabela da pesquisa, links, limite, cancelamento, escolha inválida, duas janelas, troca de alvo durante inicialização e confiança revogada.
- [X] T006 [P] [US1] Adaptar `tests/unit/workspace.spec.ts`, `tests/unit/contracts.spec.ts` e `tests/browser/editor-fixture.ts` para abertura sem alvo prévio, rótulos homônimos, adiamento, seleção posterior e restauração sem LSP indevido.
### Registro de execução · 17/12/2026

- O teste de ACL em `src-tauri/tests/ipc.rs` inclui `workspace_set_target` e passa. A suíte Rust completa passou com 209 testes, usando o `rg` do VS Code porque o ripgrep não está instalado.
- A regressão de limite do Composer em `src-tauri/tests/workspace.rs` foi ajustada ao Rust 1.100, que recusa largura de formatação acima de 65535.
- US1–US5 foram demonstradas no WebKit real. Adaptações, medições, auditorias e limitações estão nas [evidências](../../docs/evidence/003-melhorias-piloto.md).

- [X] T007 [US1] Após T004–T006, criar `src-tauri/src/services/composer.rs` e registrar em `src-tauri/src/services/mod.rs` a leitura limitada por descritor, precedência e validação pela matriz conforme [data-model.md](data-model.md) `Analysis.target`.
- [X] T008 [US1] Unificar abertura inicial e manual em `src-tauri/src/core/workspace.rs`, `src-tauri/src/main.rs` e `src-tauri/src/ipc/mod.rs`, isolando a detecção da UI. Implementar [data-model.md](data-model.md) `Workspace.label`, `Workspace.analysis` e `Analysis.generation`. Revalidar posse e vida do projeto ao concluir.
- [X] T009 [US1] Integrar `workspace_set_target` com `src-tauri/src/services/language.rs` e `src-tauri/src/ipc/mod.rs`. Sincronizar `src-tauri/build.rs`, `src-tauri/permissions/poc.toml`, `src-tauri/src/main.rs` e `src-tauri/tests/ipc.rs`. Garantir transição válida, parada confirmada e isolamento por janela.
- [X] T010 [US1] Migrar tipos e guardas em `src/shared/contracts/poc.ts`. Em `src/modules/language/session.ts` e `src/modules/editor/EditorPanel.vue`, suspender análise pendente, invalidar callbacks e reanexar documentos ao mudar geração mantendo buffers.
- [X] T011 [US1] Em `src/App.vue`, `src/workbench.css` e `src/modules/workspace/AnalysisTarget.vue` remover escolha antecipada, exibir aviso adiável, origem e ajuste posterior, nome e identificador de pasta no rodapé. Limpar estados ao fechar.
- [X] T012 [US1] Atualizar `tests/desktop/language-channel.spec.ts` e `tests/desktop/language-isolation.spec.ts`. Em `tests/desktop/startup.spec.ts` e `tests/desktop/wdio.conf.ts` usar pasta descartável como cwd e argumento ponto. Integrar ao portal de `scripts/poc/run-desktop-isolated.sh` para a reabertura manual. Demonstrar US1 e registrar em `docs/evidence/003-melhorias-piloto.md`.

## Fase 4 · US2 · P1 · Menus, versão e atalhos

Meta e aceite independente — operar Arquivo, Editar, Exibir e Sobre por teclado, voltar ao controle correto, preservar edições e alternar os painéis. Usar a marca atual se US5 ainda não estiver pronta.

- [X] T013 [P] [US2] Definir casos em `tests/unit/command-registry.spec.ts` e `tests/unit/workbench-menu.spec.ts` com e sem pasta, teclas duplicadas, disponibilidade, diálogos, IME, AltGraph e foco no xterm.
- [X] T014 [P] [US2] Preparar `tests/browser/editor-shortcuts.spec.ts` e `tests/browser/editor-layout.spec.ts` para menu por teclado, seleção, edição negada, arquivo somente leitura, falha de cópia e ausência do formulário fixo.
- [X] T015 [US2] Após T013–T014, separar catálogo e combinações em `src/shared/commands/registry.ts` conforme [data-model.md](data-model.md) `Command.id` e `Command.binding`. Implementar detecção de conflitos por contexto, atalho Git e exibição dos atalhos já existentes.
- [X] T016 [P] [US2] Expor fechamento ativo protegido e ações de edição em `src/modules/editor/EditorWorkspace.vue`, `src/modules/editor/EditorPanel.vue` e `src/modules/editor/monaco.ts` conforme [data-model.md](data-model.md) `Edit.selection`. Restaurar seleção, garantir desfazer e preservar texto em falha ou troca de foco.
- [X] T017 [P] [US2] Ler a versão da configuração Tauri no build em `vite.config.ts` e exibir em `src/layouts/AboutDialog.vue` conforme [data-model.md](data-model.md) `About.version`. Verificar foco e fechamento do diálogo.
- [X] T018 [US2] Após T015–T017, compor `src/layouts/WorkbenchMenu.vue` e `src/App.vue` com os itens do contrato, navegação acessível e estados desabilitados. Transferir o caminho manual para `src/modules/search/QuickOpen.vue` e conectar recentes, preferências, Git e terminal. Atualizar `tests/unit/workspace.spec.ts`.
- [X] T019 [US2] Migrar seletores em `tests/desktop/poc.spec.ts`, `tests/desktop/git-sync.spec.ts`, `tests/desktop/two-workspaces.spec.ts`, `tests/desktop/terminal-comparison.spec.ts`, `tests/desktop/language-channel.spec.ts`, `tests/desktop/language-crash.spec.ts` e `tests/desktop/language-server-request.spec.ts`. Demonstrar US2 no WebKit e registrar limitações em `docs/evidence/003-melhorias-piloto.md`.

## Fase 5 · US3 · P1 · Terminal da conta e abas

Meta e aceite independente — iniciar Fish e Bash conforme a conta. Verificar duas pastas, apelidos, criação e encerramento por ID incluindo a última aba, sem processos após revogação.

- [X] T020 [P] [US3] Propor D2 em `docs/decisions/019-terminal-usuario.md` com fontes do shell, configuração pessoal executada, fallback, privacidade do diretório e limites. Obter aprovação antes de T023.
- [X] T021 [P] [US3] Preparar `src-tauri/tests/terminal.rs` para conta e ambiente diferentes, shell inválido, confirmação, mudança de pasta, PID reaproveitado, saída contínua, rejeição entre janelas e fechamento concorrente.
- [X] T022 [P] [US3] Preparar `tests/unit/terminal-tabs.spec.ts` e `tests/unit/terminal.spec.ts` para renomear, limpar, cancelar, limite, duplo clique, falha de encerramento, aba inativa e zero abas.
- [X] T023 [US3] Após T020–T022, substituir o shell fixo de `src-tauri/src/ipc/mod.rs` pela resolução de [data-model.md](data-model.md) `Terminal.shell` em `src-tauri/src/services/terminal.rs`. Validar executável e confiança e manter início interativo por gesto.
- [X] T024 [US3] Integrar [data-model.md](data-model.md) `Terminal.folder` em `src-tauri/src/services/terminal.rs` e `src/shared/contracts/poc.ts`. Aproveitar os quadros de saída com amostragem limitada, preservar sequência, bytes e encerramento, sem enviar caminhos completos.
- [X] T025 [US3] Adaptar `src/modules/terminal/TerminalSession.vue` ao início explícito por +, confirmação de alternativa, retorno de nome e origem, atualização da pasta e erros estruturados. Descartar eventos de sessões encerradas.
- [X] T026 [US3] Em `src/modules/terminal/TerminalPanel.vue` implementar [data-model.md](data-model.md) `Terminal.alias` e `Terminal.state`. Incluir + e × acessíveis, duplo clique, F2, Enter, Esc, seleção após fechamento e painel vazio. Separar recolher de encerrar.
- [X] T027 [US3] Adaptar `tests/desktop/terminal-comparison.spec.ts`, `tests/desktop/two-workspaces.spec.ts` e `tests/desktop/poc.spec.ts`. Demonstrar as duas contas, mudança de pasta, fechamento e revogação em `docs/evidence/003-melhorias-piloto.md`, identificando perfis indisponíveis.

## Fase 6 · US4 · P2 · Altura do terminal

Meta e aceite independente — alcançar ao menos 90% da altura central, reduzir e restaurar em outra dimensão de janela. Pode usar a sessão de terminal atual.

- [X] T028 [P] [US4] Propor D3 em `docs/decisions/020-altura-terminal.md` com compatibilidade da sessão v1 e risco ao retornar à versão antiga. Obter aprovação antes de T030.
- [X] T029 [P] [US4] Preparar `tests/unit/workbench-layout.spec.ts` e `tests/unit/session.spec.ts` para 90%, painel estreito, assistente, troca de ferramenta, teclado, ARIA, dimensão anterior e restauração.
- [X] T030 [US4] Após T028–T029, implementar [data-model.md](data-model.md) `Dimensions.bottom` em `src-tauri/src/services/session.rs` e `src/modules/workspace/session.ts` com regressões de limites, registros antigos e valores inválidos.
- [X] T031 [US4] Unificar geometria do terminal no script e CSS de `src/layouts/WorkbenchLayout.vue` conforme [data-model.md](data-model.md) `Dock.height`. Sincronizar observação, divisor, teclado, ARIA e ajuste da grade em `src/modules/terminal/TerminalSession.vue`.
- [X] T032 [US4] Em `tests/desktop/session.spec.ts` medir a razão de altura após arraste e End e restaurar em janela menor. Conferir saída da PTY e retorno ao editor. Registrar em `docs/evidence/003-melhorias-piloto.md`.

## Fase 7 · US5 · P2 · Arpia neon

Meta e aceite independente — reconhecer a marca em tamanhos pequenos e grandes, na abertura e no lançador. Validar também Sobre após US2.

- [X] T033 [P] [US5] Preparar critérios e pranchas de comparação em `docs/evidence/003-marca.md` para tamanhos, contraste, fundos e identificação do ArP, sem alterar os ícones instalados.
- [X] T034 [P] [US5] Criar proposta original em `docs/evidence/003-arpia.svg` conforme [data-model.md](data-model.md) `Brand.asset`. Apresentar com T033 e registrar a escolha visual do proprietário antes de T035.
- [X] T035 [US5] Após aceite, integrar `src/assets/arpia.svg` na abertura em `src/App.vue` e gerar `src-tauri/icons/icon.png`. Verificar referências de `src-tauri/tauri.conf.json` e `scripts/install-local.sh` e documentar a prova no Fedora em `docs/evidence/003-marca.md`.

## Fase 8 · Integração e entrega

- [X] T036 Após T019 e T035, reutilizar a marca em `src/layouts/AboutDialog.vue`. Conferir nome, versão, foco e tamanhos das três superfícies em `docs/evidence/003-marca.md`.
- [X] T037 Após T012, T019, T027, T032 e T036, executar `specs/003-melhorias-piloto/quickstart.md`. Consolidar regressões, auditorias de release conforme `docs/TESTING.md`, medições, limitações e integridade do binário em `docs/evidence/003-melhorias-piloto.md`.
- [X] T038 Atualizar `README.md`, `START-HERE.md`, `docs/modules/LANGUAGE.md`, `docs/modules/EDITOR-WORKSPACE.md`, `docs/modules/TERMINAL-TOOLS.md`, `docs/modules/SETTINGS-MODULES.md`, `docs/ROADMAP.md` e `CHANGELOG.md` com o comportamento demonstrado. Revisar `specs/003-melhorias-piloto/tasks.md` e marcar apenas itens comprovados.

## Dependências e paralelismo

T001 + T002 → T003 → US1, US2, US3, US4 e US5. US2 + US5 → T036. Todas as histórias e T036 → T037 → T038. Dentro de cada história seguir a ordem numérica salvo os grupos abaixo.

| História | Exemplo de trabalho simultâneo após T003 | Integração |
| --- | --- | --- |
| US1 | T004, T005 e T006 | T007 → T012 em sequência |
| US2 | T013 com T014. Após T015, T016 com T017 | T018 → T019 |
| US3 | T020, T021 e T022 | T023 → T027 em sequência |
| US4 | T028 e T029 | T030 → T032 em sequência |
| US5 | T033 e a criação da proposta T034 | Revisão conjunta antes de T035 |

Coordenar em série alterações em `src/App.vue`, tipos de IPC, handlers Rust, sessão do terminal, roteiros desktop e evidências compartilhadas. Não sobrepor T012/T019, T019/T027 ou T025/T031 nos mesmos arquivos.

## Estratégia de implementação

Entregar T001–T012 primeiro como MVP. Demonstrar cada história antes da integração seguinte. Para entrega incremental, atualizar a documentação da fatia assim que validada e consolidar em T038. Interromper a função afetada diante de perda de dados, execução sem confiança ou falha de isolamento. Manter o piloto aberto até relato real. Total de 38 tarefas, cinco histórias e seis tarefas transversais.
