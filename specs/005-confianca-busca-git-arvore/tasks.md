# Tarefas 005 · Confiança lembrada, busca interna, Git à direita e árvore com ícones

[Plano](plan.md) · [Histórias](spec.md)

ADRs 023, 024 e 025 aprovadas em 18/12/2026. Caminhos a partir da raiz do repositório.

## Fase 1 · US1 · Confiança lembrada

- [x] T001 [US1] Registro de confiança em `src-tauri/src/services/trust.rs`, com os registros privados de `session.rs`, aplicado em `workspace_open` (seletor, inicialização e linha de comando) e em `workspace_set_trust` (`src-tauri/src/ipc/mod.rs`).
- [x] T002 [US1] Regressões Rust: lembrar, revogar, pasta recriada e renomeada, registro inválido. Cenário desktop de reabertura sem modal.

## Fase 2 · US2 · Busca interna

- [x] T003 [US2] Dependências `ignore` e `regex` fixadas em `src-tauri/Cargo.toml` e trocadas em `src-tauri/src/services/search.rs`.
- [x] T004 [US2] Regressões em `src-tauri/tests/search.rs` sem `ARP_RIPGREP`: literal, regex, regex inválida, ignorados, ocultos, binário, limite, link, cancelamento. Remover `rg` dos scripts de teste e da documentação.

## Fase 3 · US4 · Árvore

- [x] T005 [US4] Campo `ignored` em `src-tauri/src/services/explorer.rs`, contrato em `src/shared/contracts/workbench.ts` e regressões Rust.
- [x] T006 [US4] SVGs, aviso de licença e `src/modules/explorer/fileIcons.ts`; ícones e esmaecimento em `ExplorerPanel.vue`, com Vitest.

## Fase 4 · US3 · Painel Git

- [x] T007 [US3] Git à direita em `src/layouts/WorkbenchLayout.vue`, com largura própria.
- [x] T008 [US3] `GitPanel.vue` com barra de ícones, três colunas ou abas, `GitBranchList.vue`, histórico e comparação no centro, status com ícone.
- [x] T009 [US3] Vitest e cenários desktop do Git atualizados.

## Fase 5 · Entrega

- [x] T010 Documentação dos módulos, segurança, CHANGELOG, bateria completa e evidência `docs/evidence/005-*.md`.
