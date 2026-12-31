# Tarefas 009 · 1.0 Fedora: Git e IA

**Entrada:** [spec](spec.md), [plano](plan.md), [pesquisa](research.md), [modelo](data-model.md), [contrato](contracts/interface.md) e [validação](quickstart.md). Os itens marcados registram trabalho concluído; os demais permanecem pendentes. As ADRs e seus aceites precedem implementação dependente; proposta não equivale a implementação nem aprovação. Testes usam fixtures e mocks por padrão.

## Organização e prioridade

**Prioridade atual · 30/12/2026:** após o aceite da US1, o proprietário escolheu
priorizar **US5 · mensagens de commit com IA**. Objetivo corrente: T026. Estado em
31/12/2026: mecanismo G1 aprovado e pipeline offline G2 concluído; próximos itens
T097–T099 para preparar a qualificação das CLIs reais conforme ADR 035. Não depende de concluir US2/US3, chat ou toda a primeira abertura da US4;
usa as preferências atuais de provedor/modelo. Preservar portões de aprovação do
mecanismo e autorização de chamadas reais. A prioridade histórica de Fetch abaixo
permanece como registro da sequência já concluída.

O proprietário definiu **fetch (T006–T008) como primeira prioridade** e escolheu a direção
de Git e SSH do sistema em projeto confiável (ADR 045). A conclusão continua dependente
das validações aplicáveis; as demais histórias e a finalização permanecem na fila. A spec 009 define o núcleo da
1.0; requisitos originais não demonstrados devem ser avaliados individualmente, sem inclusão
automática. O piloto macOS mantém [fila separada](../008-piloto-macos-completo/tasks.md).

- [ ] T046 Inventariar por item os requisitos originais R01–R10 não demonstrados, associando
  evidências e tarefas existentes; apresentar ao proprietário a priorização dos itens sem
  cobertura, sem presumir inclusão na 1.0. Ver [triagem](../../docs/tasks/003-fila-e-jamirx.md).
- [ ] T047 Esclarecer com o proprietário a relação entre v0.1.0, 1.0 e distribuição RPM; registrar
  a decisão sem presumir RPM como condição de aceite.
- [ ] T048 Planejar o cliente externo JamirX e seu piloto de teste pela interface, conforme
  [plano inicial](../../docs/tasks/003-fila-e-jamirx.md) e [spec 010](../010-jamirx-avaliacao-interface/spec.md); verificar ferramentas e fluxo disponíveis
  antes de propor a funcionalidade piloto. Sua implementação completa não bloqueia
  automaticamente as outras entregas.

## Preparação e fundamentos

- [X] T001 Inventariar capacidades reais e lacunas de Git e IA em `docs/modules/GIT.md`, `docs/modules/AI.md` e `specs/009-fedora-git-ia-1-0/research.md`, distinguindo demonstração de suporte geral.
- [ ] T002 Detalhar matriz de operações Git, formatos, conflitos, tags/refs, remotos e limites em `specs/009-fedora-git-ia-1-0/spec.md`; revisar com proprietário o significado operacional de completo. Parcial: escopo de produto e matriz técnica propostos; decisões por incremento e revisão final permanecem pendentes.
- [X] T003 Registrar resolução da definição de MVP em `.specify/memory/constitution.md` e `docs/REQUIREMENTS.md`, com decisão aprovada na `docs/decisions/027-encerramento-marco-mvp.md`.
- [ ] T004 Definir protótipos, ADRs e condições de aceite para Git parcial, stash/descarte, histórico ampliado e chat em `docs/decisions/`, preservando ADRs 010, 011, 021 e 022; obter aprovação por mudança relevante antes de implementar a respectiva fatia.
- [ ] T005 Definir métricas, prazos, limites de saída, contexto e concorrência e roteiro de limpeza em `specs/009-fedora-git-ia-1-0/contracts/interface.md`, conforme `Operation` e `Workspace` em `data-model.md`; testar sem presumir que cancelamento reverte mutação. Parcial: limites existentes inventariados; faltam decisões e medições específicas das novas operações.

## US1 · Git diário e remoto

**Teste independente:** fluxo completo em repositório e remoto descartáveis; confirmar erros e revogação.

- [X] T006 [US1] Criar regressões de fetch, ausência de upstream, estado obsoleto, falhas e cancelamento em `src-tauri/tests/git.rs` e testes desktop conforme `GitView` e `Workspace` em `data-model.md`. Consolidação técnica T049–T063 concluída, incluindo serviço, falhas, obsolescência, cancelamento e desktop; provas sintéticas e SSH real vinculadas em `us1-git-diario/aceite.md`. Aceita pelo proprietário em 30/12/2026 na T064, com o escopo e limites de `us1-git-diario/aceite.md`.
- [X] T007 [US1] Implementar fetch com autenticação e limites em `src-tauri/src/services/git.rs` e `src-tauri/src/ipc/mod.rs`, preservando `Operation` e `Workspace`. Fetch implementado sob ADR 045 e validado conforme T055/T057/T060/T063; limites e riscos consolidados em `us1-git-diario/aceite.md`. Aceita pelo proprietário em 30/12/2026 na T064, nos limites registrados.
- [X] T008 [US1] Expor fetch, diagnóstico e progresso em `src/modules/git/GitPanel.vue` e testes pertinentes de `tests/unit/git.spec.ts`, preservando comportamento existente. Ação e feedback no painel/rodapé implementados, com testes de componentes, teclado e desktop em T056/T060/T063; aceite explícito do proprietário em 30/12/2026 na T064, conforme `us1-git-diario/aceite.md`.
- [X] T009 [US1] Validar SSH e HTTPS de demonstração, incluindo host desconhecido e falha de autenticação, com autorização específica, registrar resultados em `docs/evidence/012-fedora-1-0.md`.

### Subfila US1 · conclusão do Git diário e remoto

Esta subfila detalha T006–T009 sem substituí-las. O plano, o contrato e o roteiro
específicos estão em [us1-git-diario/plan.md](us1-git-diario/plan.md). O critério
independente é executar o fluxo US1 em repositório descartável no Fedora e demonstrar
os cenários da matriz, com resultados e limitações rastreáveis antes do aceite.

- [X] T049 [US1] Inventariar implementação, evidências e lacunas de cada operação, com prioridade para Fetch, em `docs/evidence/027-us1-git-inventario.md`; identificar a revisão e alterações locais sem presumir testes antigos na revisão atual.
- [X] T050 [US1] Executar as regressões existentes `fetch_upstream_` de `src-tauri/tests/git.rs` com fixtures, Cargo offline e HOME isolado; registrar comandos, resultados e testes ignorados em `docs/evidence/027-us1-git-inventario.md`.
- [X] T051 [US1] Conferir e executar, conforme necessário, regressões de status, comparação, stage/unstage e commit de `src-tauri/tests/git.rs`, inclusive identidade, concorrência e preservação de trabalho não selecionado; registrar cobertura e lacunas em `docs/evidence/027-us1-git-inventario.md`. Suíte de serviço passou e regressão adicional de índice bloqueado e preservação de outro arquivo passou separadamente; ver limites na evidência.
- [X] T052 [US1] Conferir e validar Pull e Push com remoto bare descartável, sem upstream, conflito e push rejeitado em `src-tauri/tests/git.rs` e registrar refs, índice e disco em `docs/evidence/027-us1-git-inventario.md`. Testes de upstream ampliados passaram e a matriz distingue estado observado e limites.
- [X] T053 [US1] Conferir quais cenários de serviço, IPC e desktop de Fetch nas evidências de `docs/evidence/012-fedora-1-0.md` correspondem à revisão candidata; registrar cobertura e necessidade justificada de repetição em `docs/evidence/027-us1-git-inventario.md`. A identidade exata da árvore anterior não foi estabelecida; serviço, IPC, componentes e desktop foram repetidos com os limites registrados.
- [X] T054 [US1] Validar o escopo de `GitView` e `Workspace` em `specs/009-fedora-git-ia-1-0/data-model.md`: janela, workspace, confiança, obsolescência e revalidação para status e mutações de US1 em `src-tauri/tests/git.rs` e `src-tauri/src/ipc/mod.rs`.
- [X] T055 [US1] Verificar cancelamento, timeout, serialização e coleta de `Operation` em `specs/009-fedora-git-ia-1-0/data-model.md` para Fetch, Pull e Push, com fixture local e evidências em `docs/evidence/012-fedora-1-0.md`; registrar resultado incerto sem presumir rollback.
- [X] T056 [US1] Testar ações e mensagens de progresso, falha, obsolescência e revogação em `tests/unit/git.spec.ts`, `tests/unit/git-status-bar.spec.ts` e `tests/desktop/git-status-bar.spec.ts`; conferir uso por teclado e registrar o que foi efetivamente testado em `docs/evidence/012-fedora-1-0.md`. Incluir a distinção de diagnóstico entre timeout do serviço e cancelamento solicitado pelo watchdog IPC, conforme limite registrado na T055.
- [X] T057 [US1] Confrontar o roteiro `scripts/poc/fetch-loopback/README.md` com a autorização vigente e a ADR 045; executar cenários sintéticos SSH/HTTPS autorizados que ainda precisem de validação e registrar resultados em `docs/evidence/012-fedora-1-0.md`.
- [X] T058 [US1] Inventariar cobertura SSH/HTTPS de Pull e Push em `docs/evidence/027-us1-git-inventario.md`; preparar testes sintéticos ausentes em `src-tauri/tests/git.rs` ou roteiro de fixture específico e executá-los somente com autorização aplicável. Concluída: fixture `scripts/poc/sync-loopback/` e teste especial do serviço passaram 18 cenários autorizados (oito SSH e dez HTTPS); limites e verificações em `docs/evidence/012-fedora-1-0.md`. Não substitui validação real T059–T060.
- [X] T059 [US1] Preparar em `docs/evidence/027-us1-git-inventario.md` roteiro revisável para validar configuração SSH real com dados sintéticos: alvo, conta, ações, limites, limpeza e riscos; solicitar autorização específica antes de serviço externo ou credencial real. Concluída a preparação: conta/ref conferidas por consultas de leitura no alvo autorizado, dupla independente de clones e prévia exata em `us1-git-diario/validacao-ssh-real.md`. Nenhum novo envio; ações pelo ArP e consentimento para os envios concretos permanecem na execução T060.
- [X] T060 [US1] Após T059 e autorização específica, executar a validação SSH real em ambiente aprovado e registrar resultados e limites sem credenciais em `docs/evidence/012-fedora-1-0.md`; se indisponível, manter o caso pendente para decisão do proprietário. Concluída: teste desktop autorizado passou com dois commits/Push, dois Fetch e dois Pull pelo ArP no alvo piterog/test_arpi, conferindo estado e feedback; cenários negativos mantêm evidências sintéticas T057/T058. Versão, hashes, resultados, avisos e limpeza registrados.
- [X] T061 [US1] Corrigir lacunas de US1 demonstradas por T051–T060 nos arquivos afetados de `src-tauri/src/services/git.rs`, `src-tauri/src/ipc/mod.rs` ou `src/modules/git/`, com regressão e decisão arquitetural aprovada quando necessária; não ampliar US2–US6. Revisão concluída: correções anteriores conferidas e regressões pontuais aprovadas; nenhuma falha funcional demonstrada ainda pendente nesse recorte, sem patch adicional de produção. Triagem e limites no inventário 027; documentação T062 e consolidação T063–T064 continuam abertas.
- [X] T062 [US1] Reconciliar estado atual de Fetch com a ADR 045 em `docs/modules/GIT.md`, `specs/009-fedora-git-ia-1-0/contracts/interface.md` e `scripts/poc/fetch-loopback/README.md`, preservando evidências históricas e apontando limites reais. Concluída por conferência do código/IPC: disponibilidade e contrato atuais, políticas distintas de Pull/Push, condições da fixture e limites documentados; sem mudança funcional. Registro no inventário 027 e evidência 012.
- [X] T063 [US1] Executar as verificações pertinentes da revisão candidata descritas em `specs/009-fedora-git-ia-1-0/us1-git-diario/quickstart.md`; registrar versões, comandos, resultados, ignorados, desempenho observado e limpeza em `docs/evidence/012-fedora-1-0.md`. Concluída: frontend, suítes Rust selecionadas, análise estática, build e quatro casos desktop passaram nos ambientes registrados; tentativas falhas, limite de namespaces da comparação, amostras PSS/RSS e limpeza documentados. Provas especiais reaproveitadas sem novos envios; não equivale ao aceite T064.
- [X] T064 [US1] Atualizar `docs/ROADMAP.md`, `CHANGELOG.md` e `docs/evidence/012-fedora-1-0.md` com o estado demonstrado; apresentar evidências, pendências e riscos para aceite da US1 pelo proprietário e só então concluir T006–T008 quando atendidas. Consolidação apresentada em `us1-git-diario/aceite.md`; proprietário respondeu “Sim” ao encerramento com o escopo e limites em 30/12/2026. Aceite registrado em roadmap/changelog/evidência 012 e T006–T008 concluídas.

**Dependências:** T049–T050 precedem a análise de lacunas; T051–T058 podem avançar
independentemente quando não compartilham arquivos ou fixtures. T059 prepara a
autorização de T060. T061 depende de falha demonstrada e dos portões pertinentes;
T062 depende da conferência do comportamento atual; T063–T064 consolidam o resultado.
O recorte de entrega é US1; as demais histórias não são pré-requisitos para testá-la.

### Detalhamento T054 · isolamento e estado Git

**Execução:** controles de confiança e contrato observado de stage/unstage implementados e testados após aprovação da ADR 046; conclusão no escopo e limites ali registrados. Evidências em `docs/evidence/027-us1-git-inventario.md`.

**Objetivo:** demonstrar, na revisão candidata, o vínculo de operações e resultados à janela,
ao workspace e à confiança, além de identificar e tratar estado Git obsoleto nas operações
da US1. Este detalhamento não substitui T054 nem inclui seleção parcial, stash ou recursos
de outras histórias. A base é `Workspace` e `GitView` em [data-model.md](data-model.md),
os contratos de [US1](us1-git-diario/contracts/interface.md) e as ADRs existentes.

**Teste independente:** em dois workspaces e janelas de demonstração, tentar chamadas com
IDs cruzados, revogar e restaurar confiança durante trabalho em andamento e alterar estado
Git entre consulta e ação; registrar respostas, efeitos em índice/disco/refs e comportamento
da interface. Resultados não executados, parciais ou incertos permanecem explícitos.

- [X] T065 [US1] Inventariar em `docs/evidence/027-us1-git-inventario.md` as garantias e limitações atuais por operação US1, relacionando `Workspace` e `GitView` de `specs/009-fedora-git-ia-1-0/data-model.md` a `src-tauri/src/core/workspace.rs`, `src-tauri/src/services/git.rs` e `src-tauri/src/ipc/mod.rs`; distinguir controles existentes de requisitos ainda não demonstrados.
- [X] T066 [US1] Em `docs/evidence/027-us1-git-inventario.md`, relacionar cada cenário de T054 aos testes e evidências existentes de `src-tauri/tests/git.rs`, `src-tauri/tests/ipc.rs`, `src-tauri/src/ipc/mod.rs` e `tests/desktop/git-status-bar.spec.ts`, indicando nível serviço/IPC/interface, revisão e lacunas sem classificar testes antigos como execução nova.
- [X] T067 [P] [US1] Após T065–T066, completar regressões de janela e workspace incorretos e confiança ausente para status, diff e mutações relevantes da US1 em `src-tauri/tests/git.rs`, usando repositórios de demonstração distintos e verificando efeitos ou ausência deles.
- [X] T068 [P] [US1] Após T065–T066, completar regressões de propriedade dos IDs de operação, cancelamento por outra janela ou workspace e resposta tardia em `src-tauri/tests/ipc.rs`, conforme `Workspace` e `Operation` de `specs/009-fedora-git-ia-1-0/data-model.md`; verificar recusas e estados sem presumir rollback.
- [X] T069 [P] [US1] Após T065–T066, testar em `tests/unit/git-status-bar.spec.ts` e `tests/unit/git.spec.ts` os estados visíveis ao revogar confiança ou receber resposta inválida/obsoleta, garantindo que erro ou resultado incerto não apresente check de sucesso e que ações indisponíveis permaneçam bloqueadas.
- [X] T070 [US1] Após T067–T069, exercitar revogação e nova concessão de confiança durante requisição em andamento ou enfileirada em `src-tauri/src/ipc/mod.rs` e `src-tauri/tests/git.rs`; verificar geração de confiança, resposta ao solicitante, eventual mutação e isolamento do outro workspace conforme `Workspace` de `specs/009-fedora-git-ia-1-0/data-model.md`.
- [X] T071 [US1] Após T065–T066, acrescentar em `src-tauri/tests/git.rs` regressões proporcionais às lacunas encontradas para mudança externa de HEAD, índice e arquivos entre visualização e operação; confrontar o comportamento com `GitView` de `specs/009-fedora-git-ia-1-0/data-model.md`, registrando recusas, estado desatualizado e limites de concorrência sem alegar atomicidade não demonstrada.
- [X] T072 [US1] Após T067–T071, demonstrar pelo Tauri, em `tests/desktop/git-status-bar.spec.ts` ou `tests/desktop/two-workspaces.spec.ts`, o isolamento de janela/workspace e o feedback após revogação ou resultado obsoleto com fixtures locais; preservar cenários existentes e registrar limitações de ambiente e acessibilidade.
- [X] T073 [US1] Corrigidas as verificações de geração de confiança e implementada a primeira fatia da revisão observada de stage/unstage conforme ADR 046 aprovada. Após reproduzir lacunas em T067–T072, corrigir somente falhas demonstradas nos arquivos afetados de `src-tauri/src/ipc/mod.rs`, `src-tauri/src/services/git.rs` ou `src/modules/git/`, preservando `Workspace`, `GitView` e `Operation` de `specs/009-fedora-git-ia-1-0/data-model.md`; se exigir mudança relevante de arquitetura ou política, registrar ADR e obter aprovação antes da implementação dependente.
- [X] T074 [US1] Após T070–T073, executar os testes pertinentes em `src-tauri/tests/git.rs`, `src-tauri/tests/ipc.rs`, `src-tauri/src/ipc/mod.rs`, `tests/unit/git-status-bar.spec.ts`, `tests/unit/git.spec.ts` e desktop quando disponível; usar fixtures descartáveis e registrar comandos, versões, resultados, falhas, ignorados e limpeza em `docs/evidence/027-us1-git-inventario.md`.
- [X] T075 [US1] Após T074, atualizar `docs/evidence/012-fedora-1-0.md`, `docs/modules/GIT.md`, `CHANGELOG.md` e esta fila conforme evidências; concluir T054 apenas quando a matriz estiver atendida ou registrar explicitamente lacunas e decisões pendentes.

**Dependências:** T065–T066 são a base; T067–T069 podem ser realizados em paralelo após
ela, pois atuam em arquivos distintos. T071 também pode ser planejada nessa fase, mas
alterações em `src-tauri/tests/git.rs` devem ser sequenciais com T067/T070. T072 depende
dos cenários de serviço e IPC; T073 só se aplica a lacunas reproduzidas e, se nenhuma for
encontrada, deve ser registrada como não aplicável; T074–T075
consolidam a entrega. T055 continua responsável por prazo, serialização e coleta de processos;
T057–T060 continuam responsáveis por transporte e SSH/HTTPS.

## US2 · Seleção parcial, descarte e stash

**Teste independente:** conferir índice e disco byte a byte em fixtures antes/depois e nos erros.

- [ ] T010 [US2] Projetar e obter aceite de ADR de seleção parcial em `docs/decisions/`, incluindo EOL, renomeações, binários e concorrência, e contrato de `Selection` e `GitView` em `data-model.md`. Parcial: implementação autorizada pelo proprietário conforme ADR 030; faltam contrato completo e fechamento dos portões técnicos.
- [ ] T011 [US2] Criar regressões de linhas/hunks, índice misto, EOF, formato não suportado e alteração concorrente em `src-tauri/tests/git.rs` e `tests/unit/git.spec.ts`. Parcial: prévia em memória e preservação de fixture verificadas em `src-tauri/tests/git_selection.rs`; integração e casos de concorrência pendentes.
- [ ] T012 [US2] Após T010, implementar seleção parcial validada no backend em `src-tauri/src/services/git.rs` e `src-tauri/src/ipc/mod.rs`, seguindo `Selection` e `GitView` de `data-model.md`. Parcial: cálculo, sessões e prévia internos usam revisões reais de fixtures e recusam atributos locais encontrados e dois sinalizadores especiais de índice; ligação ao IPC, política completa de atributos/conversões e mutação segura do índice permanecem pendentes e indisponíveis.
- [ ] T013 [US2] Apresentar seleção parcial e estado obsoleto em `src/modules/git/GitFileComparison.vue` e `src/modules/git/GitPanel.vue`; validar em `tests/desktop/git-file-comparison.spec.ts`.
- [ ] T014 [US2] Projetar e obter aceite de ADR para descarte e stash em `docs/decisions/`, incluindo não rastreados, conflitos, confirmação, revalidação e falhas parciais, conforme `Confirmation` e `Stash` em `data-model.md`. Parcial: direção da ADR 031 aprovada e provas locais restritas; mecanismos e portões pendentes.
- [ ] T015 [US2] Criar regressões de prévia, cancelamento, perda de estado e aplicação de stash em `src-tauri/tests/git.rs` e `tests/unit/git.spec.ts` antes da implementação.
- [ ] T016 [US2] Após T014, implementar descarte/stash e interface em `src-tauri/src/services/git.rs`, `src-tauri/src/ipc/mod.rs` e `src/modules/git/GitPanel.vue`, conforme `Confirmation` e `Stash` em `data-model.md`.
- [ ] T017 [US2] Validar cenários de US2 no desktop Fedora e registrar limitações em `tests/desktop/git-file-comparison.spec.ts` e `docs/evidence/012-fedora-1-0.md`.

## US3 · Histórico, branches e conflitos

**Teste independente:** navegar branches divergentes, revisar commit e resolver conflito de fixture, identificando limites.

- [ ] T018 [US3] Detalhar cobertura de refs, commits, branches e conflitos, revisar proposta 006 e obter ADR/aceite para ampliação do isolamento em `docs/decisions/` e `specs/009-fedora-git-ia-1-0/research.md`. Parcial: direção da ADR 032 aprovada e prova local de cobertura; portões de isolamento pendentes.
- [ ] T019 [US3] Criar regressões de grafo divergente, paginação, dados obsoletos, acesso indevido e conflitos não suportados em `src-tauri/tests/git.rs` e `tests/desktop/git-history.spec.ts`, conforme `GitView` e `Workspace` em `data-model.md`.
- [ ] T020 [US3] Após T018, ampliar consultas isoladas em `src-tauri/src/services/git_snapshot.rs`, `src-tauri/src/services/git_isolation.rs` e `src-tauri/src/services/git.rs`, conforme `GitView` de `data-model.md`.
- [ ] T021 [US3] Implementar navegação visual e limites em `src/modules/git/GitHistory.vue`, `src/modules/git/GitBranchList.vue` e `src/modules/git/GitConflictResolution.vue`; verificar teclado e janelas estreitas.

## US4 · Configuração IA inicial e posterior

**Teste independente:** adiar e configurar cada ferramenta simulada, reabrir e alterar escolha sem envio.

- [ ] T022 [US4] Detalhar primeira abertura, detecção e orientação de autenticação e obter ADR/aceite em `docs/decisions/`; não presumir instalação nem checagem de login. Parcial: direção da ADR 033 aprovada; armazenamento sem workspace e portões pendentes.
- [ ] T023 [US4] Criar regressões de configuração, ausência, adiamento e mudança de ferramenta em `tests/unit/ai-settings.spec.ts` e `src-tauri/tests/ai_mock.rs`. Parcial: preferências existentes cobrem cancelar, escolher nenhuma, ausência, falhas de leitura e gravação, seleção de ambas as ferramentas, reinício de processo e acesso concorrente com resultado válido ou recusa explícita. O componente isolado também testa adiar sem salvar, ferramenta ausente e bloqueio dos controles durante gravação. Primeira abertura integrada, adiamento entre reinícios e proteção contra gravação de estado obsoleto continuam pendentes do fluxo e da política da T024.
- [ ] T024 [US4] Após T022, implementar fluxo inicial e preferências em `src/modules/settings/AiSettings.vue`, `src-tauri/src/services/ai_tools.rs` e `src/App.vue`, conforme `Provider` em `data-model.md`. Parcial: componente inicial e distinção interna entre ausência e registro v1 existentes, com testes, ainda sem ligação ao aplicativo ou IPC. Armazenamento antes do workspace, prevenção de sobrescrita obsoleta, integração e validação desktop permanecem pendentes.

### Subfila US4 · detalhamento de T022–T024

As tarefas abaixo desdobram as anteriores, sem substituí-las. O mecanismo específico
e seus limites precisam ser demonstrados e aceitos antes da implementação dependente.
Critério independente: duas instâncias não sobrescrevem escolhas obsoletas; primeira
abertura e adiamento funcionam sem expor dados no projeto e sem execução de IA.

- [X] T035 [US4] Inventariar mecanismos atuais, evidências e portões independentes em `specs/009-fedora-git-ia-1-0/research.md` e `specs/009-fedora-git-ia-1-0/plan.md`; registrar que provas negativas não demonstram impossibilidade geral.
- [ ] T036 [US4] Definir ameaça, versões antigas, escritores não cooperativos, limites de espera, falhas e resultado incerto em `docs/decisions/033-configuracao-inicial-ia.md` e `specs/009-fedora-git-ia-1-0/contracts/interface.md`; selecionar limites verificáveis, sem alterar requisitos silenciosamente. Parcial: ameaça mínima e categorias de falha documentadas; garantia para escritores não cooperativos, prazos e confirmação de sucesso dependem do mecanismo.
- [ ] T037 [US4] Projetar e provar coordenação entre processos e namespaces em `tests/integration/` e `src-tauri/src/services/session.rs`, incluindo troca/restauração de diretório, morte e falhas; registrar resultados em `docs/evidence/012-fedora-1-0.md` e obter aceite do mecanismo na ADR 033 antes de T040.
- [ ] T038 [US4] Definir esquema, geração e migração da revisão, ausência, registro v1 e A→B→A em `specs/009-fedora-git-ia-1-0/data-model.md` (`PreferenceSnapshot.settings`, `PreferenceSnapshot.revision`) e `specs/009-fedora-git-ia-1-0/contracts/interface.md`; especificar recusa e resultado incerto.
- [ ] T039 [US4] Adaptar regressão ignorada e criar testes de revisão obsoleta, ausência, A→B→A, migração, falha e duas instâncias em `src-tauri/tests/ai_mock.rs` e `tests/unit/ai-settings.spec.ts`, conforme `PreferenceSnapshot.settings` e `PreferenceSnapshot.revision` em `data-model.md`.
- [ ] T040 [US4] Após T036–T039 e aceite do mecanismo, implementar comparação e gravação coordenadas em `src-tauri/src/services/session.rs` e `src-tauri/src/services/ai_tools.rs` para `PreferenceSnapshot.settings` e `PreferenceSnapshot.revision` de `data-model.md`; migrar todos os escritores e preservar limites existentes.
- [ ] T041 [US4] Após T040, adaptar IPC tipado e interface para conflito e atualização em `src-tauri/src/ipc/mod.rs`, `src/shared/contracts/poc.ts` e `src/modules/settings/AiSettings.vue`, conforme `PreferenceSnapshot.settings` e `PreferenceSnapshot.revision` de `data-model.md`; validar com `tests/unit/ai-settings.spec.ts`.
- [ ] T042 [US4] Definir e provar política de `XDG_DATA_HOME`, seleção posterior de projeto e sobreposição em `docs/decisions/033-configuracao-inicial-ia.md` e `src-tauri/tests/security.rs`, preservando confidencialidade e uso local; obter aceite antes de T043.
- [ ] T043 [US4] Após T042 e mecanismos anteriores, implementar consulta e gravação inicial limitadas à janela principal em `src-tauri/src/ipc/mod.rs`, `src-tauri/src/services/ai_tools.rs` e `src/App.vue`, usando `PreferenceSnapshot.settings` e `PreferenceSnapshot.revision` de `data-model.md`; integrar `src/modules/settings/AiInitialSetup.vue` sem transmissão ou instalação.
- [ ] T044 [US4] Validar primeira abertura, adiamento/reinício, configurações v1, ausência, erros, janelas, acessibilidade e projeto contendo dados em `tests/desktop/` e `src-tauri/tests/ai_mock.rs`; registrar resultados em `docs/evidence/012-fedora-1-0.md`.
- [ ] T045 [US4] Atualizar `docs/modules/AI.md`, `docs/CONFIGURATION.md`, `docs/ROADMAP.md` e `CHANGELOG.md` conforme comportamento demonstrado; revisar evidências antes de fechar T022–T024.

## US5 · Mensagens de commit

**Teste independente:** prévia, envio simulado, edição, índice obsoleto e cancelamento para cada ferramenta.

- [X] T025 [US5] Revisar e ampliar regressões de consentimento, redação, alterações de índice e cancelamento em `src-tauri/tests/ai_mock.rs` e `tests/unit/commit.spec.ts`, conforme `ContextPreview`, `Provider` e `Operation` em `data-model.md`. Concluída no escopo mock documentado; chamada real e revogação durante envio pelo IPC não foram demonstradas nesta rodada.
- [ ] T026 [US5] Corrigir lacunas observadas em `src/modules/ai/CommitPanel.vue` e `src-tauri/src/services/ai_mock.rs`, preservando ADR 021; registrar limitações em `docs/evidence/012-fedora-1-0.md`. Parcial: mecanismo/orçamento G1 aprovados e integrados; G2 offline concluído, incluindo validação pela janela, coleta e estados obsoletos. Próximos T097–T099: fechar roteiros/harness de qualificação real. G3 por provedor, promoção G4 e aceite G5 ainda pendentes; produção sem registros aprovados e geração real bloqueada. Execução detalhada na subfila T076–T106 e em `us5-mensagens-commit/plan.md`; melhorias P2 T108–T120 aguardam priorização.

### Subfila US5 · execução da T026 (prioridade atual)

**Entrada:** [plano speckit-plan](us5-mensagens-commit/plan.md),
[pesquisa](us5-mensagens-commit/research.md), [modelo](us5-mensagens-commit/data-model.md),
[contrato proposto](us5-mensagens-commit/contracts/interface.md) e
[validação](us5-mensagens-commit/quickstart.md). Gerada com speckit-tasks após o plano.
Esta fila é a fonte canônica dos marcadores; desdobra T026 sem substituir T025 ou
reabrir US1. T076–T080/T107 concluídas no recorte de pesquisa/prova; G1/T081 aprovado e T082 fechado. Integração sintética de identidade/permit/DTOs/UI implementada e verificada. T085/T092 e T094–T096 concluídas após a matriz pelo comando completo; separação T093 aprovada e G2 demonstrado offline. Qualificação real G3/G4/G5 pendente. Produção permanece sem registros aprovados.

**Teste independente US5:** em fixture, rever conteúdo e destino/modelo/versão,
confirmar uma geração por ferramenta qualificada, editar/transferir texto sem executar
Git; tentativas de identidade/contexto/autorização divergentes devem recusar envio e
resposta utilizável, com coleta dos filhos. Manual continua disponível com IA bloqueada.
G1–G5 e critérios completos no plano; sem aprovação de mecanismo ou chamadas reais
por inferência deste documento.

#### Fase 1 · preparação do recorte

- [X] T076 Inventariar baseline da T026, hashes, versões do ambiente, limites, testes T025 e ignorados em `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/research.md` e `docs/evidence/012-fedora-1-0.md`; distinguir metadados de execução de CLI e preservar aceite US1 e bloqueio atual.

#### Fase 2 · fundamento de identidade e recursos (entrega A)

- [X] T077 Delimitar em `docs/decisions/035-versoes-ferramentas-ia.md` a ameaça de troca de caminho/pais/symlinks, escrita concorrente, artefato diferente com versão igual, origem e runtime, incluindo alcance e exclusões; definir critérios verificáveis de falha fechada sem aprovar primitiva por suposição.
- [X] T078 Comparar alternativas e preparar matriz de experimentos/restrições em `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/research.md`, confrontando `scripts/poc/ai-executable-pin-probe.py` e `scripts/poc/ai-reflink-exec-probe.py`; qualquer montagem/fs-verity fica dependente de roteiro e autorização em filesystem descartável, sem alterar o filesystem da conta.
- [X] T079 Ampliar/provar offline as candidatas com executáveis sintéticos em `scripts/poc/ai-executable-pin-probe.py` e `scripts/poc/ai-reflink-exec-probe.py`, cobrindo substituição de fonte/pai, escrita no inode, links/permissões, suporte ausente, cancelamento e cleanup; registrar positivos/negativos em `docs/evidence/012-fedora-1-0.md`, sem executar CLI real ou alegar proteção não demonstrada.
- [X] T080 Medir custos com fixtures representativas usando `scripts/poc/measure.py` e os probes de identidade, registrar dados em `docs/evidence/012-fedora-1-0.md` e fechar a proposta numérica de `ToolPolicy.resourceBudget` em `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/data-model.md` e `docs/decisions/035-versoes-ferramentas-ia.md`; não tratar tamanho de arquivo como RSS ou copiar CLI real sem autorização.
- [X] T081 Submeter mecanismo, origem/runtime, orçamento, cancelamento/limpeza e limites demonstrados ao proprietário em `docs/decisions/035-versoes-ferramentas-ia.md`; registrar decisão G1 em `docs/evidence/012-fedora-1-0.md`. Proprietário respondeu “aprovado” à proposta revisada fs-verity/cache privado e orçamento/alcance em 30/12/2026. G3/G4/G5 não aprovados; geração real permanece bloqueada.
- [X] T107 Complementar T078–T080 com prova de fs-verity em imagem ext4 descartável, testes adversariais e orçamento medido antes de T081, sem ativar recursos no filesystem dos projetos. Relatório da execução do proprietário conferido: 20 casos, nove medições até 320 MiB, hash correspondente ao probe e limpeza concluída. Orçamento candidato revisado na ADR 035/modelo. Não demonstra pipeline de produção, suporte Btrfs, interrupção dentro de ENABLE, corrupção ou CLIs reais; lacunas preservadas para integração/qualificação. Não equivale a G1.

**Checkpoint A:** primeira entrega é prova/decisão, não geração liberada. T082 em
diante depende de G1; não preencher o portão com aprovação da direção histórica.

#### Fase 3 · US5/P1 · testes e integração após G1

- [X] T082 [US5] Fechar o desenho aprovado do modelo e a representação de status/permit com compatibilidade e erros existentes em `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/data-model.md`, `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/contracts/interface.md` e `docs/decisions/035-versoes-ferramentas-ia.md`; representação concreta registrada após G1: review opcional, token UUID obrigatório na geração, motivos tipados, custódia exclusiva e verificação antes de --version. Sem caminho/flags pela WebView ou revisão US4 implícita. Esquema integrado/testado posteriormente; resultado em evidência 012.
- [X] T083 [P] [US5] Escrever regressões de identidade, política e versão em `src-tauri/src/services/ai_tools.rs`: fonte trocada entre consulta/exec, bytes diferentes com versão igual, pai/link/permissão inseguros, parser inválido, --version com erro/prazo/cancelamento, recurso excedido e zero geração sem validação; verificar falha antes da implementação.
- [X] T084 [P] [US5] Ampliar regressões de prévia/permit/entrega em `src-tauri/tests/ai_mock.rs`, cobrindo contexto, seleção, política e confiança divergentes, reuso, índice/regras alterados e resultado tardio, preservando os testes T025 e rascunho manual; manter o caso de preferência obsoleta atribuído à US4.
- [X] T085 [P] [US5] Escrever regressões de contrato e autorização em `src-tauri/tests/ipc.rs` e `src-tauri/src/ipc/mod.rs`, incluindo dono/workspace/geração, parâmetro não permitido, provider/model divergentes e status sem permissão de envio, sem substituir o comando completo somente pelo teste do helper.
- [X] T086 [P] [US5] Escrever casos de estado bloqueado/apto, metadados/consentimento da prévia, resposta tardia e edição manual em `tests/unit/commit.spec.ts` e `tests/unit/ai-settings.spec.ts`, preservando o comportamento de configuração atual e sem inferir login por available.
- [X] T087 [US5] Implementar resolução/captura pelo mecanismo G1 em `src-tauri/src/services/ai_tools.rs`, incluindo cancelamento e descarte, conforme `us5-mensagens-commit/data-model.md` — `ValidatedTool.provider`, `ValidatedTool.version`, `ValidatedTool.executionHandle`, `ValidatedTool.policyRevision`; não reabrir pathname mutável nem expor recurso interno no IPC.
- [X] T088 [US5] Implementar política interna e parser por provedor em `src-tauri/src/services/ai_tools.rs`, conforme `us5-mensagens-commit/data-model.md` — `ToolPolicy.records`, `ToolPolicy.revision`, `ToolPolicy.resourceBudget`; manter registros reais de produção vazios/bloqueados até G4 e testar fixtures somente na configuração interna de testes, sem allowlist do projeto/frontend.
- [X] T089 [US5] Implementar a autorização associada à prévia e seu descarte em `src-tauri/src/services/ai_mock.rs`, conforme `us5-mensagens-commit/data-model.md` — `GenerationPermit.token`, `GenerationPermit.ownerBinding`, `GenerationPermit.contextBinding`, `GenerationPermit.toolBinding`, `GenerationPermit.selection`, `GenerationPermit.lifetime`; preservar ContextPreview e prévia sem permit, limites atuais, redação e revalidação antes/depois da ferramenta, transferindo a custódia do handle à operação ao consumir o token e liberando-o após coleta.
- [X] T090 [US5] Integrar DTOs/status e confirmação tipada em `src-tauri/src/ipc/mod.rs`, `src/shared/contracts/poc.ts` e `src-tauri/src/services/ai_tools.rs`, conforme `us5-mensagens-commit/data-model.md` — `ToolStatus.available`, `ToolStatus.version`, `ToolStatus.validated`, `ToolStatus.blockedReason`; transportar só token/metadados autorizados, consumir tentativa e conferir revisão/seleção/confiança, mantendo erros AppError sem inventar TIMEOUT do Git.
- [X] T091 [US5] Atualizar `src/modules/ai/CommitPanel.vue` e `src/modules/settings/AiSettings.vue` para o contrato aprovado, conforme `us5-mensagens-commit/data-model.md` — `GenerationPermit.token`, `GenerationPermit.selection`, `GenerationPermit.toolBinding`, `ToolStatus.available`, `ToolStatus.version`, `ToolStatus.validated`, `ToolStatus.blockedReason`: mostrar destino/modelo/versão da preparação, exigir consentimento do permit atual, tratar nova preparação e bloqueios com mensagens úteis e preservar edição/manual; não executar Git, instalar ferramentas ou modificar credenciais.
- [X] T092 [US5] Integrar versionamento e draft ao mesmo recurso preservado em `src-tauri/src/services/ai_tools.rs`, conforme `us5-mensagens-commit/data-model.md` — `ValidatedTool.executionHandle`, `ValidatedTool.policyRevision`, `ToolPolicy.records`, `ToolPolicy.resourceBudget` — com flags fechadas por provedor e coleta/limites atuais, adaptando `src-tauri/src/services/ai_mock.rs` quando necessário; tornar impossível voltar ao caminho antigo após validação e passar regressões T083–T086 sem habilitar candidato real.

**Verificação da integração · 31/12/2026:** T083/T084 incluem testes privados internos
`cfg(test)` em `ai_tools/identity.rs` e `ai_mock.rs`, além das regressões existentes
em `src-tauri/tests/ai_mock.rs`. Rodada final: biblioteca IA 13 aprovados/2 privados
ignorados no padrão; quatro privados executados explicitamente e aprovados; integração
IA 19 aprovados/2 ignorados (US4 condicional e chamada real). IPC unitário 2, integração
IPC 6 e operações 5 aprovados; Clippy sem avisos. Detalhes/limites na evidência 012.

Registro da dependência anterior: T085/T092 aguardavam comando completo e o desenho
T093 foi antecipado para permitir a fixture. **Estado posterior:** ambas concluídas
com T094/T095: ai_start real, dono/workspace/nonce/seleção/confiança, regras/índice,
coleta e resultado tardio testados na janela; não apenas helper. G2 demonstrado no
recorte offline de T096. Política real continua vazia.

#### Fase 4 · US5/P1 · pipeline offline, IPC e desktop (G2)

- [X] T093 [US5] Definir e demonstrar no desenho de testes de `docs/decisions/035-versoes-ferramentas-ia.md` a fixture/build que percorre o mesmo portão com identidade/política sintéticas, sem seam no release ou override por ambiente/IPC/projeto; obter aceite da separação antes de expor a fixture desktop e registrar evidência em `docs/evidence/012-fedora-1-0.md`. Separação aprovada pelo proprietário em 31/12/2026 (“Aprovo”); apresentação do estado atual solicitada antes de continuar T094.
- [X] T094 [US5] Implementar a fixture desktop aprovada e seleção estrita do build de teste em `tests/desktop/wdio.conf.ts` e `tests/desktop/ai-stale.spec.ts`, reativando o caso de geração somente nessas condições; testar que o release recusa registros/seams sintéticos e que o executável release não é substituído pelo build de teste.
- [X] T095 [US5] Exercitar ai_start e revogação/fechamento reais pelo IPC em `src-tauri/tests/ipc.rs` e `tests/desktop/ai-stale.spec.ts`, com CLIs falsas paradas para ambos os provedores; conferir escopo do cancelamento, geração de confiança, coleta, permit descartado, resultado tardio recusado e outro workspace utilizável.
- [X] T096 [US5] Executar o roteiro offline em `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/quickstart.md`, consolidando regressões, formato/redação, --version, geração e recursos em `docs/evidence/012-fedora-1-0.md`; registrar G2 demonstrado ou bloqueado, sem usar mocks como aceite de provedor real.

**Resultado G2 · 31/12/2026:** dois testes desktop e 32 verificações de IPC aprovados
(16 por provedor falso); release normal: um teste bloqueado/manual aprovado, sem
registrar os skips da outra variante como sucesso. Quatro testes privados de
identidade/permit e regressões migradas preservados. Feature recusada em release;
normal sem marcadores/endpoint informativo e binário preservado durante build/teste
da fixture. Comandos, hashes, tentativas, recursos/limpeza e limites na evidência 012.

#### Fase 5 · US5/P1 · qualificação e promoção por provedor (G3/G4)

- [ ] T097 [P] [US5] Preparar `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/qualificacao/claude.md` com artefato/versão/origem/runtime, flags, conteúdo sintético completo, destino/modelo/conta, chamadas/limites, custo conhecido e limpeza; solicitar autorização G3 para a execução concreta, sem instalar/alterar credenciais nem reutilizar consentimento da US1.
- [ ] T098 [P] [US5] Preparar `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/qualificacao/codex.md` com artefato/versão/origem/runtime, flags, conteúdo sintético completo, destino/modelo/conta, chamadas/limites, custo conhecido e limpeza; solicitar autorização G3 para a execução concreta, sem instalar/alterar credenciais nem reutilizar consentimento da US1.
Preparação parcial de T097/T098: rascunhos de ambos os roteiros e inventário local
por leitura/sha256/readelf salvos, sem --version/--help ou origem autenticada. Permanecem
abertas até fechar origem/runtime/dry-run T099 e solicitar G3 concreto; não pedir
consentimento genérico nem executar o candidato a partir desses rascunhos.

- [ ] T099 [US5] Adaptar `real_tool_call_with_synthetic_diff` em `src-tauri/src/services/ai_mock/legacy_tests.rs` e criar o roteiro opt-in de avaliação em `scripts/poc/ai-tool-qualification.py`, com prévia/dry-run, identificação do alvo e o mesmo vinculador/coletor; testar o harness com fixtures sem enviar e sem mudar a lista de produção para avaliar um candidato.
- [ ] T100 [US5] Após T097/T099 e autorização G3 de Claude, executar somente o roteiro `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/qualificacao/claude.md`, registrando identidade/versão, opções/ferramentas expostas, compatibilidade, limites, cancelamento autorizado e recursos em `docs/evidence/012-fedora-1-0.md`; resultado insuficiente mantém Claude bloqueado, sem alegar contenção universal.
- [ ] T101 [US5] Após T098/T099 e autorização G3 de Codex, executar somente o roteiro `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/qualificacao/codex.md`, registrando identidade/versão, opções/ferramentas expostas, compatibilidade, limites, cancelamento autorizado e recursos em `docs/evidence/012-fedora-1-0.md`; resultado insuficiente mantém Codex bloqueado, sem alegar contenção universal.
- [ ] T102 [US5] Submeter ao proprietário os registros específicos de qualificação, orçamento, origem/runtime e perfil de execução em `docs/decisions/035-versoes-ferramentas-ia.md`, vinculando evidências e decisões G4 de cada provedor; não tratar versão histórica, resultado do outro provedor ou execução sem ação observada como aprovação universal.
- [ ] T103 [US5] Promover somente registros explicitamente aceitos em G4 à política interna de `src-tauri/src/services/ai_tools.rs`, conforme `us5-mensagens-commit/data-model.md` — `ToolPolicy.records`, `ToolPolicy.revision`, `ValidatedTool.policyRevision`, `GenerationPermit.toolBinding` — invalidando permissões/handles dependentes quando a política mudar; adicionar regressões de registro aceito, mesmo texto com artefato divergente e atualização desconhecida, sem reduzir o portão para o provedor ainda bloqueado.
- [ ] T104 [US5] Executar regressões finais e desktop do release conforme `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/quickstart.md`, verificar ausência de seam de teste, teclado, status apto/bloqueado, consentimento e texto manual, e registrar hashes/comandos/ignorados/recursos/limpeza em `docs/evidence/012-fedora-1-0.md`; não enviar novo contexto real fora da autorização nem repetir Push da US1.

#### Fase 6 · documentação e aceite

- [ ] T105 Atualizar `docs/modules/AI.md`, `docs/SECURITY.md`, `specs/009-fedora-git-ia-1-0/contracts/interface.md`, `docs/ROADMAP.md` e `CHANGELOG.md` com política/versões efetivamente demonstradas, estados/erros, limites por stream, custos medidos e procedimento de revisão de atualizações; preservar histórico e não apresentar hipóteses como implementação.
- [ ] T106 Apresentar evidências, limitações e situação de ambos os provedores em `docs/evidence/012-fedora-1-0.md` e `specs/009-fedora-git-ia-1-0/tasks.md`; obter aceite G5 da US5 antes de encerrar T026. Se houver provedor não qualificado, manter T026 aberta ou registrar decisão explícita de redução de escopo, sem encerrar US4/US6 ou 1.0 por inferência.

#### Dependências e execução incremental

- **Entrega A:** T076 → T077 → T078 → T079 → T080 → T081/G1. A garantia técnica é
  condicional às provas; sem G1, nenhum item de integração pode ser tratado como liberado.
- **Integração:** G1 → T082 → T083–T086 → T087 → T088 → T089 → T090 → T091 → T092.
  T083–T086 podem preparar testes em arquivos independentes após contrato fechado;
  implementações e testes que tocam o mesmo arquivo permanecem sequenciais.
- **Offline:** implementação T092 → desenho/aceite T093 → T094 → T095 (fecha matriz T085/T092) → T096/G2. O desenho T093 pode ser submetido com T085/T092 ainda abertas por dependerem dessa fixture.
- **Real:** G2 → T097/T098 → T099; T100 exige G3 Claude e T101 exige G3 Codex.
  Executar chamadas reais sequencialmente, com autorização própria; falha compartilhada
  do mecanismo interrompe ambos, falha específica de um não aprova/invalida o outro.
- **Promoção:** resultados T100/T101 → T102/G4 por registro → T103 → T104 → T105 → T106/G5.
  Se só um registro for aceito, ele pode ser entregue como incremento explicitamente
  limitado; a conclusão da US5 inteira exige os critérios de ambos ou decisão de escopo.

**Paralelismo proposto:** T083 (ai_tools), T084 (ai_mock tests), T085 (IPC tests) e
T086 (Vue tests), depois de T082; T097/T098 podem redigir os roteiros em arquivos
separados após G2. P não autoriza agentes ou rede por si só. Demais passos são
sequenciais por dependência, arquivo compartilhado, gate ou risco de envio.

**Incremento mínimo:** concluir a entrega A e apresentar G1 com geração ainda bloqueada.
Depois integrar/validar offline e qualificar um registro por vez. Não fazer toda a US4
como pré-requisito, nem declarar a T026 concluída por ter criado plano/tarefas.

**Rastreabilidade dos campos canônicos:** `us5-mensagens-commit/data-model.md` define
ToolPolicy.records/revision/resourceBudget (T088, orçamento preparado em T080),
ValidatedTool.provider/version/executionHandle/policyRevision (T087),
GenerationPermit.token/ownerBinding/contextBinding/toolBinding/selection/lifetime
(T089) e ToolStatus.available/version/validated/blockedReason (T090). Representação
concreta e novos números são fechados em T081–T082 antes dessas implementações.

## Incremento posterior · modelos e preferências de sugestão · P2

**Pedido:** proprietário, 31/12/2026, sem urgência; somente planejamento nesta rodada.
[Plano](us5-mensagens-commit/preferencias.md) · [modelo canônico](us5-mensagens-commit/data-model.md)
· [contrato](us5-mensagens-commit/contracts/interface.md) · [validação](us5-mensagens-commit/quickstart.md).
As opções de basear em títulos/conteúdo de commits anteriores foram retiradas pelo
proprietário; não criar coletor de histórico. Não interromper T094–T096 nem reabrir
G1/T093; iniciar esta implementação quando priorizada, após G2. Nenhuma tarefa abaixo
está implementada/concluída por este planejamento. Testes exigidos pela extensão US5
na spec; escrever/verificar falha antes da implementação correspondente.

### Fundação do incremento

- [ ] T108 Fechar o adendo de desenho à `docs/decisions/021-ia-ferramentas-da-conta.md` e `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/preferencias.md`, incluindo catálogo, controles, precedência, schema/migração do registro privado v1, escritores antigos/primeira abertura e relação com pendências US4; usar `us5-mensagens-commit/data-model.md` como fonte canônica. Registrar aceite do desenho relevante antes da implementação dependente, sem presumir coordenação/revisão global demonstrada ou pedir nova aprovação G1/T093.

### US4 · seleção de modelos · melhoria P2

**Teste independente:** ler preferência legada e escolher/salvar/reabrir modelo pelo
teclado nas duas telas, sem executar ferramenta nem perder valor antigo/none. Primeiro
incremento útil: T108–T112; não declara T022–T024 ou toda US4 concluídas.

- [ ] T109 [P] [US4] Escrever regressões de catálogo/provider/modelo e IPC em `src-tauri/src/services/ai_tools.rs` e `src-tauri/src/ipc/mod.rs`: opção padrão, ID inválido/fora de catálogo, legado preservado na leitura e recusado para nova seleção/envio, troca de provider, nenhuma consulta de CLI/rede e parâmetros extras recusados; observar falha antes de implementar.
- [ ] T110 [P] [US4] Escrever regressões de select nas preferências e primeira abertura em `tests/unit/ai-settings.spec.ts` e `tests/unit/ai-initial-setup.spec.ts`: teclado, lista por provider, padrão explícito, indisponibilidade legada sem troca silenciosa, Cancelar e nenhum campo livre; observar falha antes de implementar.
- [ ] T111 [US4] Implementar catálogo interno e validação/leitura em `src-tauri/src/services/ai_tools.rs`, integrando `src-tauri/src/ipc/mod.rs` conforme `us5-mensagens-commit/data-model.md` — `ModelCatalog.provider`, `ModelCatalog.revision`, `ModelCatalog.entries`, `ModelEntry.id`, `ModelEntry.label`, `AiSettings.model`. Verificar entradas concretas durante manutenção/qualificação e preservar valores legados/none sem usar catálogo como aceite de artefato, login ou quota.
- [ ] T112 [US4] Substituir input de modelo por select nas duas telas `src/modules/settings/AiSettings.vue` e `src/modules/settings/AiInitialSetup.vue`, com contratos em `src/shared/contracts/poc.ts`, conforme `us5-mensagens-commit/data-model.md` — `ModelCatalog.entries`, `ModelEntry.id`, `ModelEntry.label`, `AiSettings.model`; mostrar padrão/legado indisponível, exigir escolha explícita e manter detecção/bloqueio e fluxo de adiamento.

### US5 · preferências de sugestão · melhoria P2

**Teste independente:** em fixture staged, alternar controles, persistir/reabrir,
revisar valores efetivos/referência, gerar pelos dois adaptadores falsos e transferir
texto ao formulário. Nenhum histórico anterior, commit automático ou envio real.

- [ ] T113 [US5] Escrever regressões Rust/IPC de persistência/migração, enums/limites, precedência, trailers de IA/humanos, identificação e obsolescência em `src-tauri/tests/ai_mock.rs` e `src-tauri/src/ipc/mod.rs`; cobrir cancelamento, mudança de opções/branch durante geração e preservação de rascunho/none, sem ocultar pendência de preferência ABA US4; observar falha antes de implementar.
- [ ] T114 [P] [US5] Escrever regressões dos controles e valores efetivos em `tests/unit/ai-settings.spec.ts` e `tests/unit/commit.spec.ts`: checkbox de coautoria/descrição/emoji/Conventional Commits/identificação, selects de idioma/origem, tarefa condicional, limite, Salvar/Cancelar/Restaurar, teclado, janela estreita e prévia; observar falha antes de implementar.
- [ ] T115 [US5] Implementar preferências tipadas e compatibilidade de persistência em `src-tauri/src/services/ai_tools.rs`, `src-tauri/src/services/ai_mock.rs`, `src-tauri/src/ipc/mod.rs` e `src/shared/contracts/poc.ts`, conforme `us5-mensagens-commit/data-model.md` — `CommitSuggestionPreferences.removeAiCoauthor`, `CommitSuggestionPreferences.language`, `CommitSuggestionPreferences.includeDescription`, `CommitSuggestionPreferences.includeEmoji`, `CommitSuggestionPreferences.conventionalCommits`, `CommitSuggestionPreferences.maxSubjectLength`, `CommitSuggestionPreferences.referenceSource`, `CommitSuggestionPreferences.taskId`, `EffectiveCommitPreferences.values`, `EffectiveCommitPreferences.provenance`; aplicar T108, preservar escolhas/modelo e reportar erro/resultado incerto sem fechar como salvo.
- [ ] T116 [US5] Aplicar composição de prompt/título/corpo e remoção de trailers reconhecidos no resultado em `src-tauri/src/services/ai_mock.rs`, conforme `us5-mensagens-commit/data-model.md` — `CommitSuggestionPreferences.removeAiCoauthor`, `CommitSuggestionPreferences.language`, `CommitSuggestionPreferences.includeDescription`, `CommitSuggestionPreferences.includeEmoji`, `CommitSuggestionPreferences.conventionalCommits`, `CommitSuggestionPreferences.maxSubjectLength`; conciliar prefixos/templates legados, preservar coautores humanos e não modificar Git config, histórico ou texto manual.
- [ ] T117 [US5] Resolver referência atual por API Git interna tipada em `src-tauri/src/services/git.rs` e vincular prévia/operação/entrega em `src-tauri/src/services/ai_mock.rs` e `src-tauri/src/ipc/mod.rs`, conforme `us5-mensagens-commit/data-model.md` — `CommitReference.value`, `CommitSuggestionPreferences.referenceSource`, `CommitSuggestionPreferences.taskId`, `GenerationPermit.presentationBinding`, `ModelCatalog.revision`, `EffectiveCommitPreferences.values`; conferir antes/depois, mostrar referência exata, recusar HEAD destacado/estado alterado e não aceitar comando/ref arbitrária da WebView ou inventar tarefa.
- [ ] T118 [US5] Criar seção “Sugestões de commit” em `src/modules/settings/AiSettings.vue` e mostrar valores efetivos/origem/referência em `src/modules/ai/CommitPanel.vue`, usando os DTOs de `src/shared/contracts/poc.ts` definidos por T115 e `us5-mensagens-commit/data-model.md` — `EffectiveCommitPreferences.values`, `EffectiveCommitPreferences.provenance`, `CommitReference.value`; implementar controles do plano, restauração só no formulário, confirmação de envio atual e preservação de rascunho manual sem instalar ferramentas ou alterar credenciais.
- [ ] T119 [US5] Executar matriz offline/IPC/desktop dos controles pelos dois provedores falsos da fixture aprovada, ampliando `tests/desktop/ai-stale.spec.ts` e seguindo `specs/009-fedora-git-ia-1-0/us5-mensagens-commit/quickstart.md`; cobrir persistência/reinício, catálogo, precedência, referência, autoria humana, estado obsoleto, cancelamento, teclado e ausência de envio ao salvar; registrar comandos/hashes/prints/limites/limpeza em `docs/evidence/012-fedora-1-0.md`, sem reativar chamada real ignorada.

### Documentação e encerramento do incremento

- [ ] T120 Atualizar `docs/modules/AI.md`, `docs/CONFIGURATION.md`, `docs/SECURITY.md`, `docs/ROADMAP.md`, `CHANGELOG.md` e `specs/009-fedora-git-ia-1-0/tasks.md` com comportamento efetivamente demonstrado de modelos/preferências, compatibilidade, limites e pendências; apresentar evidências de T119 ao proprietário antes de encerrar o incremento, sem declarar US4/US5/1.0 concluídas por inferência.

### Dependências e execução incremental

G2/T096 + priorização → T108 → (T109 ∥ T110) → T111 → T112 →
(T113 ∥ T114) → T115 → T116 → T117 → T118 → T119 → T120.

T113/T114 podem preparar testes após o desenho T108, mas não editar simultaneamente
arquivos usados por tarefas anteriores em execução. P marca apenas arquivos distintos
sem dependência entre o par; não autoriza agentes. UI/backend/DTOs que compartilham
arquivos permanecem sequenciais. Não depende de chamada real G3; usa a fixture G2.
Se T108 identificar dependência concreta de storage US4, registrar o item mínimo
bloqueado e continuar trabalho independente; não afirmar a garantia não demonstrada.

## US6 · Chat contextual

**Teste independente:** conversa simulada com trechos, prévia por envio, exclusões, cancelamento e revogação.

- [ ] T027 [US6] Provar opções de execução para Codex e Claude Code e preparar ADR de chat em `docs/decisions/` cobrindo impossibilidade de execução/edição, prévia exata, histórico, limites, ciclo de vida e falha fechada; obter aceite antes da implementação. Parcial: direção da ADR 034 aprovada; contenção por provedor e limites finais permanecem pendentes.
- [ ] T028 [US6] Criar testes mock de contexto, exclusão, consentimento por envio, conteúdo malicioso, janela, revogação e cancelamento em `src-tauri/tests/ai_mock.rs` e `tests/unit/` conforme `Conversation`, `ContextPreview`, `Workspace` e `Operation` em `data-model.md`.
- [ ] T029 [US6] Após T027, implementar contratos tipados e serviço em `src-tauri/src/services/ai_tools.rs` e `src-tauri/src/ipc/mod.rs`, preservando `Conversation`, `ContextPreview`, `Provider`, `Workspace` e `Operation` de `data-model.md`.
- [ ] T030 [US6] Implementar interface de conversa, seleção e prévia em `src/modules/ai/` e regressões em `tests/unit/`, conforme `Conversation` e `ContextPreview` de `data-model.md`.
- [ ] T031 [US6] Validar fluxo desktop com fixtures e mocks em `tests/desktop/` e registrar resultados e limites em `docs/evidence/012-fedora-1-0.md`; chamadas reais apenas com autorização específica e dados sintéticos.

## Finalização 1.0

- [ ] T032 Executar testes Rust, frontend e desktop pertinentes, formato, lint, build, segurança, acessibilidade e medições no Fedora; registrar comandos, resultados e ausências em `docs/evidence/012-fedora-1-0.md`.
- [ ] T033 Atualizar `docs/modules/GIT.md`, `docs/modules/AI.md`, `docs/CONFIGURATION.md`, `docs/ROADMAP.md` e `CHANGELOG.md` conforme comportamento demonstrado e instruções de configuração.
- [ ] T034 Apresentar ao proprietário evidências de US1–US6, pendências e riscos em `docs/evidence/012-fedora-1-0.md` para decisão de aceite da 1.0.

## Dependências e execução

T001–T005 organizam fundação; T003 registra a decisão de governança concluída. A aprovação de cada ADR bloqueia apenas a fatia correspondente. US1, pesquisa de US2/US3 e configuração/IA podem ser pesquisadas independentemente, mas alterações que compartilhem arquivos devem ser sequenciais. T032–T034 dependem do aceite e evidência das seis histórias. Não pressupor remotos reais, contas ou infraestrutura sem disponibilidade e autorização.
