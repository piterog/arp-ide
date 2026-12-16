# T042 — ferramentas locais da US3

Execução: 2026-12-04, Fedora de referência. Repositórios, bare remotes e arquivos são fixtures
copiadas para diretórios temporários. Nenhum repositório profissional ou remoto externo foi usado.

Comando reproduzível em `src-tauri/`: `cargo test --all-targets --locked`.
Resultado observado na conclusão de T041: 91 aprovados, zero falhas, um ignorado (probe live do
cofre). Entre eles: 6 terminal, 12 Git e 11 search, todos executados contra o SO. Clippy
`--all-targets --locked -- -D warnings` e formatação passaram. Frontend: 27 testes aprovados,
um todo gráfico; typecheck, lint, formato e build passaram.

| Cenário US3 | Esperado | Observado nos serviços/componentes |
| --- | --- | --- |
| Terminal autorizado, input/output e resize | Shell no cwd da fixture e dimensões corretas | Resposta real de `/bin/sh`, `stty size` 33 × 101, sessão por janela/workspace |
| Saída intensa e fechamento | Fila limitada, conteúdo completo ou falha explícita; coleta de filhos | 6 MiB conferidos, fechamento com consumidor parado e job em outro grupo coletado |
| Status/diff/stage/unstage/commit | Estados e conteúdo correspondem às alterações | Ciclo local passou; UI envia caminhos tipados e exibe diff escapado |
| Pull/push | Sincronizar com bare remoto local selecionado | Clones sincronizados; remoto isolado por workspace, sem URL de rede |
| Conflito e sucesso parcial | Falha visível sem rollback presumido | Estado UU e HEAD preservados; push recusado mantém OID e pushError na resposta/UI |
| Busca com filtros e cancelamento | Respeitar ignores, entregar incremental e parar/coletar | Filtros conferidos, zero matches é sucesso; fila saturada cancelável, limite de 10.000 explícito |
| Mudança externa | Sinalizar sem apagar buffer | notify detecta troca atômica; revisão antiga falha com Conflict; UI preserva buffer e compara snapshot |
| Isolamento/teardown | IDs não cruzam janela/workspace; nenhuma nova sessão após início do fechamento | Regressões de autorização, sequência e closing passaram |

Fontes: `src-tauri/tests/{terminal,git,search,ipc,workspace}.rs`, testes unitários frontend de
terminal/Git/search/editor e evidências detalhadas [terminal](terminal.md), [Git](git.md) e
[busca](search.md). O mock frontend não substitui teste de ACL ou acesso ao SO.

Estado da execução: cenários de serviços e componentes executados. **Não executado** nesta
tarefa: ciclo completo visual com seleção de pasta e uso dos painéis na WebView, IME/clipboard
e medições. O smoke desktop já passou em inicialização, janelas e ACL do cofre (4 testes),
sem abrir um projeto. T047/T018 devem complementar essa evidência antes do aceite gráfico da US3.
