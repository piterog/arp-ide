# Tarefas 004 · Área de IA e acesso rápido ao Git

[Plano](plan.md) · [Histórias](spec.md)

Concluída em 18/12/2026, com pendências na [evidência](../../docs/evidence/004-ia-e-git-rapido.md): remoto real por SSH e HTTPS e `security` na sessão real. As caixas marcadas identificam tarefas concluídas e demonstradas. Caminhos a partir da raiz do repositório.

## Fase 1 · Base

- [x] T001 Permitir operações de até 120 s em `src-tauri/src/core/operation.rs` sem mudar o prazo das demais.
- [x] T002 Vigiar `.git/HEAD` junto com `.git/index` em `src-tauri/src/services/search.rs`.

## Fase 2 · US4 · Pull e Push com o upstream

- [x] T003 [US4] Regressões em `src-tauri/tests/git.rs`: branch e upstream, HEAD destacado, sem upstream, Pull e Push com remoto `file`, rejeição sem force, chaves locais recusadas e protocolo não permitido.
- [x] T004 [US4] Requisições `head`, `pullUpstream` e `pushUpstream` em `src-tauri/src/services/git.rs`, com executor de sincronização da ADR 022 e diagnósticos redigidos.
- [x] T005 [US4] Tipos em `src/shared/contracts/poc.ts` e `src-tauri/src/ipc/mod.rs` com prazo de 120 s para a sincronização.

## Fase 3 · US3 · Barra Git no rodapé

- [x] T006 [US3] `src/modules/git/GitStatusBar.vue` com branch, Pull e Push, integração em `src/App.vue` e abertura do painel de branches em `src/modules/git/GitPanel.vue`.
- [x] T007 [US3] Regressões Vitest em `tests/unit/git-status-bar.spec.ts` e cenário desktop com upstream `file` em demonstração descartável.

## Fase 4 · US1 · Preferências de IA

- [x] T008 [US1] `src-tauri/src/services/ai_tools.rs` com leitura e gravação de `workbench/ai.json`, detecção e versão. IPC `ai_tools_status` e `ai_settings_write`, ACL e `src-tauri/tests/ipc.rs`.
- [x] T009 [US1] `src/modules/settings/AiSettings.vue`, comando `settings.ai` no menu Editar, aviso de modelos leves e regressões Vitest.

## Fase 5 · US2 · Mensagem de commit pela ferramenta

- [x] T010 [US2] Prompt, execução com argumentos fixos, prazo, cancelamento, limite de saída e validação da resposta. Regressões com executáveis falsos em `src-tauri/tests/ai_mock.rs`.
- [x] T011 [US2] `src/modules/ai/CommitPanel.vue` mostra ferramenta, modelo e destino na prévia, usa o resultado no painel de commit e explica a falta de configuração.
- [x] T012 [US2] Uma chamada real por ferramenta com conteúdo sintético: argumentos aceitos, nenhuma ferramenta executada e tempo com modelo leve.

## Fase 6 · Entrega

- [x] T013 Atualizar `docs/modules/AI.md`, `docs/modules/GIT.md`, `docs/SECURITY.md`, `CHANGELOG.md` e `docs/evidence/004-ia-e-git-rapido.md` com resultados e limitações.
- [x] T014 Rodar a bateria completa e marcar apenas o que foi demonstrado.
