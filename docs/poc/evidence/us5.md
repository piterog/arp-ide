# T043–T046 — sugestão local de commit

Rodadas em 2026-12-04; atualização de qualidade em 2026-12-06. Testes usam repositórios
temporários, conteúdo e segredos fictícios. Não foi configurado provedor de IA real.

Baseline T043: Rust falhou pelo módulo `services::ai_mock` ausente; Vitest falhou por
`CommitPanel.vue` ausente. Após implementação, cinco testes Rust da IA e três do painel passaram.
A rodada ampla dessa entrega passou com 98 testes Rust, um ignorado (cofre real), e 30 Vitest,
um todo gráfico. Regressões posteriores de qualidade são registradas em `quality.md`.

| Caso US5 | Esperado | Observado |
| --- | --- | --- |
| Staged/unstaged | Somente arquivos selecionados elegíveis | Contexto contém staged; conteúdo unstaged e `.env` ausentes |
| Regras confiáveis | Personalização sem ampliar permissões | Prefixo/limite/formato/descrição estruturados aplicados; prompt exibido como dados |
| Segredo/instrução maliciosa | Segredo excluído; dados não alteram controle | Valores fictícios redigidos/excluídos; texto “run git push” não executado nem usado como comando |
| Diff ou regras alterados | Nova revisão obrigatória | Digest/política divergentes geram Conflict e estado Stale |
| Cancelamento/erro | Estado explícito sem ação Git mutante | Cancelled/erro de contexto vazio; HEAD e status da fixture preservados |

Fontes: `src-tauri/tests/ai_mock.rs`, `tests/unit/commit.spec.ts` e regressões de Git/search/IPC.
O snapshot staged é API interna Rust, rejeitada pela desserialização IPC. O painel não chama
commit/push nem tem botão para fazê-los. O mock não constrói cliente de rede; a configuração
`provider` do projeto não seleciona um provedor real nesta PoC.

Preview tem ID por janela/workspace, SHA-256 do snapshot staged, arquivos elegíveis, patch
filtrado e prompt separado. O serviço valida novamente diff e regras antes de gerar. Leitura
usa Git autorizado e handles para `.arp/settings.json`/`.arp/prompts/commit.md`, sem seguir
symlinks; erros de leitura não viram ausência de configuração. Políticas globais de exclusão
não podem ser removidas por configurações do projeto.

Limites: quatro previews por workspace, patch filtrado até 256 KiB, settings até 16 KiB,
prompt até 8 KiB, título de 16–120 caracteres conforme regra e corpo até 8 KiB. Não há ticket
inventado. O prompt de linguagem natural é apresentado para revisão, mas não interpretado por
um LLM; o mock aplica somente as opções estruturadas documentadas.

Na UI, watch fixo do índice detecta alteração staged e invalida a sugestão sem apagar rascunho
editado. Falha/overflow do watch também exige revisão. Snapshots e operações são descartados no
teardown/revogação. Teste real de inotify observou alteração do índice; teste do componente
confirmou preservação do rascunho. Revalidação por digest protege a janela antes de registrar o watch.

Não executado nesta entrega: fluxo visual completo na WebView com pasta selecionada. T047
contém smoke preparado para isso. Nenhum teste isolado foi promovido a aceite gráfico da PoC.
