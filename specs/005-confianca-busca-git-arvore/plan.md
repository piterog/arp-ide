# Plano 005 · Confiança lembrada, busca interna, Git à direita e árvore com ícones

Branch `003-melhorias-piloto` · 18/12/2026 · [Especificação](spec.md) · [Tarefas](tasks.md)

## Resumo

Primeiro o que destrava o uso diário: confiança lembrada (US1) e busca sem o ripgrep (US2). A crate `ignore` da US2 também diz à árvore o que está ignorado (US4). Por último, o painel Git (US3), que é só frontend e reaproveita as requisições existentes.

| Incremento | Ponto | Resultado observável |
| --- | --- | --- |
| US1 · P1 | 1 | Reabrir pasta confiável sem modal; revogar volta a perguntar |
| US2 · P1 | 2 | Busca e Abrir arquivo sem `rg` no sistema |
| US4 · P2 | 4 | Ícones por tipo e ignorados esmaecidos na árvore |
| US3 · P1 | 3 | Git à direita, barra de ícones, três colunas ou abas |

## Contexto técnico

- US1: registro `trust-<sha256>.json` nos dados privados, com os auxiliares de `src-tauri/src/services/session.rs` (diretório 0700, arquivo 0600, escrita atômica). O nome é o hash de dispositivo, inode e caminho canônico da raiz. `workspace_open`, a abertura pela linha de comando e `workspace_set_trust` aplicam, gravam ou apagam o registro. O frontend já pula o modal quando a pasta abre confiável.
- US2: `src-tauri/src/services/search.rs` troca os processos `rg` por `ignore::WalkBuilder` e `regex` no próprio processo. O percurso parte do descritor fixado da raiz e só entrega nomes. A leitura continua pelos descritores do workspace (`openat2` com `BENEATH` e `NO_SYMLINKS`). Saem `ARP_RIPGREP`, a execução de processos e o grupo de processos da busca. IDs, fila de eventos, limites, prazo, cancelamento e vigias continuam os mesmos.
- US4: `src-tauri/src/services/explorer.rs` marca `ignored` em cada entrada com o mesmo percurso, limitado aos ancestrais da pasta listada. O frontend recebe um mapa de ícones em `src/modules/explorer/fileIcons.ts` e SVGs em `src/assets/file-icons/`, exibidos por `<img>`.
- US3: em `src/layouts/WorkbenchLayout.vue`, o Git passa ao lado direito, como o Assistente, com largura própria de até 80% da janela. `src/modules/git/GitPanel.vue` vira o contêiner com barra de ícones e grade de três colunas por *container query*. O novo `GitBranchList.vue` usa `localBranches`. `GitHistory.vue` e `GitFileComparison.vue` ocupam o centro. Nenhuma requisição Git nova.

## Verificação da constituição

III: nenhum caminho ou comando vem da WebView, e a busca deixa de executar processo. IV: a IA não muda. V e VI: regressões por história e limites mantidos. VII: ADRs 023, 024 e 025 aprovadas em 18/12/2026; o layout do Git é mudança de interface sem dependência ou permissão nova.

## Riscos

Uma pasta confiável pode receber conteúdo novo por pull ou cópia e continuar confiável, como em outros editores. Diferenças de semântica entre `ignore` e o `rg` são pequenas, porque é a mesma biblioteca. O redesenho do Git mexe em testes desktop que usam seletores do painel atual.
