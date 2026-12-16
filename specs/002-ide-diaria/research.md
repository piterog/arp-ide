# Diagnóstico para a entrega 002

Leitura do código e das [evidências da PoC](../../docs/poc/decision.md). Nenhuma medição nova.

| Constatação | Escolha para a entrega | Alternativa e custo |
| --- | --- | --- |
| [App.vue](../../src/App.vue) guarda um único arquivo e recusa outro resultado da busca. | Centralizar abertura e ativação por documento. A árvore e a busca usam a mesma entrada. | Um formulário por módulo duplica a proteção de buffers. |
| [Monaco](../../src/modules/editor/monaco.ts) cria um modelo atual, um salvo e a superfície visual juntos. [EditorPanel](../../src/modules/editor/EditorPanel.vue) concentra recuperação, observação e LSP. | Separar vida do documento e da superfície visível. Conservar modelos abertos e compartilhar o observador. | Montar um editor completo por aba multiplica recursos e esgota os quatro streams de busca e observação por workspace. |
| [IPC](../../src-tauri/src/ipc/mod.rs) tem leitura e salvamento por revisão. Falta listar filhos de uma pasta. | Propor listagem limitada por diretório. Reaproveitar a descoberta de nomes de [search.rs](../../src-tauri/src/services/search.rs) para a busca rápida. | Varrer o projeto inteiro ao abrir atrasa a primeira edição. A busca textual não representa pastas vazias. |
| [LSP](../../src/modules/language/lsp.ts) já registra completion, definição e referências. | Ligar destinos ao mesmo mecanismo de abas e retorno. Verificar a tradução de URI na fronteira Rust. | Substituir Phpactor ou reindexar por conta própria repete trabalho validado. |
| [Terminal](../../src/modules/terminal/TerminalPanel.vue), [Git](../../src/modules/git/GitPanel.vue) e [comparação](../../src/modules/editor/FileComparison.vue) existem. | Integrar foco, navegação e estado. Preservar sessão ao recolher painel. | Recriar os serviços atrasaria o primeiro fluxo completo. |
| [G05.5](../../docs/poc/evidence/git-conflict-resolution.md) tem aceite parcial. T050 autorizou a fundação. | Manter limitações visíveis e isolar o trabalho de recuperação das entregas de edição. | Condicionar a árvore e as abas à simulação de falha física não reduz o risco dessas funcionalidades. |

O código da PoC e os contratos locais bastam para planejar. Os nomes de novos arquivos, comandos e limites de produto são propostas. As aprovações existentes cobrem apenas o escopo documentado nas ADRs.
