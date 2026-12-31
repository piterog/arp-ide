# Tarefas 008 · Piloto completo macOS Apple Silicon

**Entrada:** [spec](spec.md), [plano](plan.md), [pesquisa](research.md), [modelo](data-model.md), [contrato](contracts/interface.md) e [validação](quickstart.md).

**Estado:** preparação concluída e fundação em andamento; tarefas assinaladas registram os avanços. Os portões de segurança não estão comprovados. A direção da ADR 026 foi aprovada, mas mecanismos específicos ainda indefinidos exigem decisão concreta e aceite antes de habilitar capacidades privilegiadas. Se um portão falhar, manter a operação indisponível e registrar o resultado.

## Fase 1 · Preparação

- [x] T001 Atualizar o inventário de capacidades, versões e falhas macOS/Fedora nos arquivos `docs/evidence/007-diagnostico-macos.md` e `docs/tasks/002-piloto-macos.md` sem repetir resultados não observados.
- [x] T002 Preparar execução manual agrupada e jobs independentes em `.github/workflows/macos-path-probe.yml`, registrando commit, ambiente, limites de tempo e falhas sem enviar dados de projetos. Workflow existente conferido com o commit macOS validado `3c1c50f`.
- [x] T003 Revisar integridade de builds, dependências, custos e acesso no roteiro `specs/008-piloto-macos-completo/quickstart.md` e nas configurações `src-tauri/Cargo.toml` e `package.json`.

## Fase 2 · Fundação bloqueante

- [ ] T004 Criar provas em `tests/integration/macos_path_probe_test.py` para movimentação concorrente, substituição de ancestrais, hardlinks e montagens possíveis, com sentinelas e limites conforme `data-model.md` (`Workspace.root`). Parcial: provas locais existem; montagem real e execução macOS da nova revisão seguem pendentes.
- [x] T005 Prototipar em `scripts/poc/macos_path_probe.py` as primitivas candidatas sem integrar ao aplicativo; documentar cenários sem solução e riscos em `docs/evidence/008-macos-descritores.md`. A prova nativa Darwin está preparada, sem execução no macOS.
- [ ] T006 Detalhar em `docs/decisions/026-piloto-macos.md` mecanismos concretos e limites demonstrados para arquivos/montagens/concorrência e obter aceite do proprietário antes de habilitar as tarefas dependentes de `Workspace.root` em `data-model.md`.
- [ ] T007 Especificar e provar contenção XPC, descritores, herança de processos, rede, limpeza e rejeição de formatos em `scripts/poc/macos-xpc/` e `docs/evidence/009-macos-xpc.md`, com sentinelas externas e limites de `Git.snapshot` em `data-model.md`.
- [ ] T008 Completar a ADR específica de isolamento Git em `docs/decisions/026-piloto-macos.md` ou nova ADR, com evidências de T007 e aprovação antes das operações dependentes de `Git.snapshot` em `data-model.md`.
- [ ] T009 Implementar seleção de plataforma e falha explícita de capacidade em `src-tauri/src/services/mod.rs` e `src-tauri/src/ipc/mod.rs`, cobrindo `Workspace.owner`, `Workspace.trustGeneration` e `Capability.state` em `data-model.md` sem stubs de sucesso.

## Fase 3 · US1 · Projeto, editor e recuperação

**Teste independente:** abrir fixture, editar, detectar mudança externa, salvar e reabrir; testar modo restrito, isolamento e caminhos adversos no macOS sem regredir Fedora.

- [ ] T010 [US1] Criar regressões de raiz/arquivo em `src-tauri/tests/security.rs` e `src-tauri/tests/workspace.rs`, incluindo todos os casos aprovados em T006 e `Workspace.root`/`Workspace.owner` em `data-model.md`.
- [ ] T011 [US1] Implementar raiz macOS em `src-tauri/src/security/paths.rs` e `src-tauri/src/core/workspace.rs` somente após T006, preservando `Workspace.root` e `Workspace.owner` de `data-model.md`.
- [ ] T012 [US1] Testar revisão, EOL, permissões, ACL/xattr suportados, falhas de I/O e concorrência em `src-tauri/tests/workspace.rs` e `src-tauri/tests/security.rs`, cobrindo `File.revision` em `data-model.md`.
- [ ] T013 [US1] Adaptar leitura e salvamento em `src-tauri/src/services/filesystem.rs` e `src-tauri/src/security/paths.rs` com `File.revision` de `data-model.md` e os limites aceitos em T006.
- [ ] T014 [US1] Portar explorador, criação e busca segura em `src-tauri/src/services/explorer.rs` e `src-tauri/src/services/search.rs`, com limites/cancelamento de `Operation.limits` e raiz de `Workspace.root` em `data-model.md`.
- [ ] T015 [US1] Portar confiança, configurações, sessão e recuperação em `src-tauri/src/services/trust.rs`, `src-tauri/src/services/session.rs`, `src-tauri/src/services/settings.rs` e `src-tauri/src/services/recovery.rs`, mantendo `Workspace.trustGeneration` em `data-model.md`.
- [ ] T016 [US1] Validar buscas, sessão, recuperação e revogação em `src-tauri/tests/search.rs`, `src-tauri/tests/ipc.rs` e `tests/desktop/session.spec.ts`; registrar resultados em `docs/evidence/008-piloto-macos.md`.

## Fase 4 · US2 · Terminal e PHP

**Teste independente:** duas janelas de fixture, múltiplas abas, shell/cwd, PHP diagnóstico/definição/referência, cancelamento e encerramento sem processos órfãos observados.

- [ ] T017 [P] [US2] Elaborar inventário de versões, licenças, dependências e fornecimento de PHP/Phpactor em `docs/modules/LANGUAGE.md`, com `Tool.provenance` de `data-model.md` e decisão rastreável.
- [ ] T018 [US2] Adicionar testes de PTY, cwd, duas janelas, revogação e encerramento em `src-tauri/tests/terminal.rs` e `tests/desktop/terminal-comparison.spec.ts`, cobrindo `Operation.limits` de `data-model.md`.
- [ ] T019 [US2] Adaptar terminal e processos macOS em `src-tauri/src/services/terminal.rs` e `src-tauri/src/core/operation.rs`, sem `/proc` e com `Operation.limits` de `data-model.md`; registrar limites de morte abrupta.
- [ ] T020 [US2] Portar ciclo de vida LSP e distribuição/detecção de runtime em `src-tauri/src/services/language.rs` e `src-tauri/src/ipc/mod.rs`, usando `Tool.provenance` e `Workspace.trustGeneration` de `data-model.md`.
- [ ] T021 [US2] Validar análise, isolamento, crash e cancelamento em `src-tauri/tests/language.rs`, `tests/desktop/language-channel.spec.ts` e `tests/desktop/language-crash.spec.ts` com PHP/Phpactor de fixture.

## Fase 5 · US3 · Git

**Teste independente:** em repositórios descartáveis, revisar/stage/commit, histórico/diff e conflitos suportados; testar upstream local, revogação e estados obsoletos, com SSH/HTTPS real apenas após autorização para envio.

- [ ] T022 [P] [US3] Definir build ARM64 Git com HTTP/TLS, helpers, origens, licenças, dependências e atualização em `scripts/poc/macos-xpc/build-fixture-git.sh` e `docs/evidence/010-macos-git-distribuicao.md`, conforme `Tool.provenance` de `data-model.md`.
- [ ] T023 [US3] Adicionar regressões de snapshot, alternates, links, formatos, sentinelas e revogação em `src-tauri/tests/git.rs` e `scripts/poc/macos-xpc/`, conforme `Git.snapshot` em `data-model.md`.
- [ ] T024 [US3] Portar snapshot e auxiliar de leitura em `src-tauri/src/services/git_snapshot.rs` e `src-tauri/src/services/git_isolation.rs` somente após T008, preservando `Git.snapshot` de `data-model.md` e falha fechada.
- [ ] T025 [US3] Portar consultas e operações locais em `src-tauri/src/services/git.rs` e `src-tauri/src/ipc/mod.rs`, mantendo `Workspace.owner`, `Workspace.trustGeneration` e `Operation.limits` de `data-model.md`.
- [ ] T026 [US3] Adaptar upstream, autenticação e falhas estruturadas em `src-tauri/src/services/git.rs` conforme ADR 022, preservando segregação da leitura isolada e sem registrar segredos.
- [ ] T027 [US3] Executar testes de Git local e remoto bare em `src-tauri/tests/git.rs`, `tests/desktop/git-sync.spec.ts` e `tests/desktop/git-history.spec.ts`; registrar SSH/HTTPS reais somente após autorização e com dados sintéticos em `docs/evidence/008-piloto-macos.md`.

## Fase 6 · US4 · IA e cofre

**Teste independente:** configurar ferramenta com mock, revisar contexto e gerar sugestão; cofre bloqueado e conta ausente são explícitos; nenhum segredo ou envio automático.

- [x] T028 [P] [US4] Avaliar integração Keychain e registrar dependência, licença e modelo de falha em `docs/decisions/026-piloto-macos.md`, conforme `Tool.provenance` em `data-model.md`. A candidata ainda depende de validação e não foi adicionada ao produto.
- [ ] T029 [US4] Criar regressões de cofre disponível/indisponível, limpeza e redação em `src-tauri/tests/credentials.rs`; probe real usa apenas item fictício com autorização.
- [ ] T030 [US4] Implementar adaptador de credenciais macOS em `src-tauri/src/services/credentials.rs` sem fallback para texto claro, aplicando `AI.consent` e `Capability.state` em `data-model.md`.
- [ ] T031 [US4] Portar detecção, configuração e execução de IA com ferramentas da conta em `src-tauri/src/services/ai_tools.rs` e `src-tauri/src/services/ai_mock.rs`, observando `AI.consent`, `Tool.provenance` e `Operation.limits` de `data-model.md`.
- [ ] T032 [US4] Validar prévia, cancelamento, conta ausente e segredos com mocks em `src-tauri/tests/ai_mock.rs` e `tests/unit/ai-settings.spec.ts`; registrar chamadas reais somente após autorização em `docs/evidence/008-piloto-macos.md`.

## Fase 7 · US5 · Pacote e piloto

**Teste independente:** baixar pacote autorizado, instalar/abrir/remover no Mac real sem instalação manual prévia das ferramentas; confirmar conteúdo, versões, licenças e comportamento Gatekeeper.

- [ ] T033 [US5] Fixar procedência, licenças, fontes, integridade e dependências Git/PHP/Phpactor no manifesto `docs/evidence/010-macos-git-distribuicao.md`, conforme `Tool.provenance` de `data-model.md`, com decisão aprovada antes de distribuir.
- [ ] T034 [US5] Preparar recursos ARM64 e integração no pacote em `src-tauri/tauri.conf.json` e `scripts/poc/build-macos-tools.sh`, verificando realocação, assinaturas aninhadas e `Package.identity` de `data-model.md`.
- [ ] T035 [US5] Criar build manual agrupado em `.github/workflows/macos-piloto.yml` e preparar pré-release pública autorizada após validação, com permissões mínimas, retenção e verificações de `Package.identity` de `data-model.md`.
- [ ] T036 [US5] Criar guia de instalação, aviso Gatekeeper, ferramentas, limitações e remoção em `docs/CONFIGURATION.md` e `specs/008-piloto-macos-completo/quickstart.md`.
- [ ] T037 [US5] Validar DMG em Mac Apple Silicon real e registrar versão, assinatura, funcionamento offline e remoção em `docs/evidence/008-piloto-macos.md`, sem tratar runner como teste de instalação.
- [ ] T038 [US5] Preparar roteiro de feedback e acesso à pré-release em `docs/evidence/008-piloto-macos.md` e `docs/tasks/002-piloto-macos.md`; não enviar mensagens ao colega sem instrução explícita.

## Fase 8 · US6 · Interface macOS

**Teste independente:** usar atalhos, menus, foco, IME e duas janelas no WKWebView real sem perder buffers ou confiança.

- [x] T039 [P] [US6] Mapear atalhos e conflitos Command/Control em `src/shared/commands/registry.ts` e `docs/modules/EDITOR-WORKSPACE.md` com testes em `tests/unit/command-registry.spec.ts`. Adaptação e validação no Mac seguem em T040–T041.
- [ ] T040 [US6] Adaptar menus, foco e atalhos em `src/shared/commands/registry.ts`, `src/layouts/WorkbenchMenu.vue` e `src/App.vue`, preservando `Workspace.owner` e `Capability.state` de `data-model.md`.
- [ ] T041 [US6] Validar teclado, IME, janelas e CSP em `tests/desktop/windows.spec.ts`, `tests/desktop/workbench.spec.ts` e `tests/desktop/security.spec.ts` no macOS real e Fedora.

## Fase 9 · Integração e evidências

- [ ] T042 Executar testes Rust, Vitest, lint, formato e build pertinentes em `src-tauri/`, `src/` e `tests/`, registrando comandos e falhas em `docs/evidence/008-piloto-macos.md`.
- [ ] T043 Executar roteiro completo em fixture no Mac real, registrar pendências, desempenho e feedback em `docs/evidence/008-piloto-macos.md` e `docs/ROADMAP.md`.
- [ ] T044 Atualizar documentação dos módulos em `docs/modules/`, `docs/SECURITY.md`, `docs/ROADMAP.md` e `CHANGELOG.md` conforme o comportamento efetivamente demonstrado.

## Dependências e paralelismo

T001–T003 precedem a fundação. T004–T006 desbloqueiam T010–T016 e qualquer acesso de arquivo privilegiado. T007–T008 desbloqueiam T023–T027. US2 e US4 dependem da base de workspace adequada; T017, T022, T028 e T039 podem ser pesquisadas em paralelo em arquivos distintos, sem sobrescrever os arquivos das outras tarefas. US5 depende de US1–US4 e US6 no escopo completo; US6 pode ser desenvolvida em paralelo após a base de interface estar disponível. T042–T044 dependem das histórias correspondentes. Tarefas de teste precedem a implementação que verificam; nenhum recurso é aceito por um build isolado.

Exemplos de execução paralela após a fundação: US2/T017 pode pesquisar distribuição PHP enquanto US3/T022 investiga o build Git; US4/T028 pode avaliar Keychain enquanto US6/T039 mapeia atalhos. US1 não tem tarefas marcadas em paralelo porque compartilham a raiz e seus testes. US5 aguarda a definição e validação dos componentes antes do pacote; suas tarefas permanecem sequenciais. Dentro de cada história, testes e implementação que compartilham arquivos são sequenciais.

**Incremento inicial sugerido:** concluir T001–T009 e os portões de arquivos/Git, seguido de US1 em fixture. Isso não entrega a experiência completa pedida; a entrega do piloto depende de todas as histórias P1 e da validação aplicável de US6.
