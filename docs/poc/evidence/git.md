# T037 — serviço Git local

Execução: 2026-12-04, Linux no computador de referência. Repositórios, clones e remoto bare em
diretórios temporários, sem código profissional, credenciais ou remotos de rede.

Baseline dos novos testes: `cargo test --test git --locked` falhou com import não resolvido
de `arp_poc::services::git`, antes da implementação. Os três contratos T034 foram preservados.
Durante a ampliação, o caso de limite de saída falhou porque a fixture havia staged a remoção e
recriado o arquivo como untracked, fora do diff; foi corrigido com unstage antes do diff grande.

Comandos executados em `src-tauri/`:

```bash
cargo fmt --all -- --check
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
```

Resultado: 78 testes aprovados, zero falhas e um ignorado (probe live do Secret Service).
Formatação e Clippy: exit code 0. Os 11 testes de integração Git incluem os três contratos T034
e oito cenários do serviço; um teste interno adicional cobre o parsing de renames e nomes UTF-8.

| Cenário | Resultado observado |
| --- | --- |
| Status, diff, stage/unstage e commit | Estados e conteúdo esperados; OID corresponde ao HEAD |
| Pull e commit seguido de push | Clones sincronizados somente com bare local |
| Push recusado após commit | Resposta preserva OID local e erro com exit code |
| Pull com conflito | Erro explícito, estado UU e commit local preservado |
| Workspace não confiável / outra janela | Operação negada |
| Traversal, absoluto, `.git`, pathspec mágico e symlink | Seleção recusada antes do Git |
| Hífen, colchetes, Unicode e quebra de linha nos nomes | Arquivos individuais selecionados literalmente |
| Arquivo removido | Remoção staged, sem restaurar o conteúdo |
| Diff acima de 4 MiB | LimitExceeded, sem resposta truncada de sucesso |
| Hook em execução e consulta de outra janela no mesmo repo | Consulta aguarda; ambos canceláveis; hook coletado e índice preservado |
| Hook falho com segredo fictício | Código de saída preservado, segredo ausente no JSON de erro |
| Raiz renomeada e substituída | Índice alterado somente no diretório fixado; sentinela substituto intacto |
| Reescrita de URL para HTTPS | Rejeitada sem sincronizar |

Limites: serviço Rust exercitado diretamente, sem UI/IPC ou teste desktop. T040 deverá ligar
tokens de cancelamento ao registro autorizado e aguardar os workers no teardown. O prazo real
de 60 s não foi aguardado em teste; cancelamento ativo e fila de espera foram exercitados.
Hooks/filtros confiáveis têm privilégios do usuário; contenção de código arbitrário, worktrees
ligados, autenticação externa e suporte fora do Linux não foram validados.

## Integração T040 — 2026-12-04

Painel Git carregado sob demanda, com consulta explícita, diff unificado exibido como texto,
stage/unstage individual, mensagem revisável, commit e sincronização com remoto bare local
escolhido por diálogo nativo. O caminho do remoto não vem da WebView nem aparece na resposta;
configuração é vinculada ao workspace e esquecida no teardown/revogação. Não há Git automático
ao montar o painel. Dados do diff usam interpolação escapada, sem execução HTML.

`git_start` aceita somente enum tipado com rejeição de campos desconhecidos. As variantes sem
parâmetros foram modeladas como structs vazias porque o Serde aceitava campos extras em unit
variants durante a regressão. Request/result IPC têm teto de 1 MiB; excesso falha explicitamente.

O registro de operações executa o serviço fora da UI, oferece cancelamento por operação e só
publica estado terminal depois do retorno do serviço/coleta. Resultado chega por Channel com
ID da operação. Compound commit/push com erro de sincronização conserva OID e pushError; não
induz rollback. Revogar confiança/fechar cancela workers e remove configuração do remoto.

Passaram os 12 testes Git, 6 IPC, Clippy e os checks frontend; Vitest: 22 aprovados, 1 todo
gráfico. Regressões novas cobrem isolamento do remoto, recusa de argumentos extras, espera de
cleanup antes de confirmar cancelamento, staging tipado, diff escapado e sucesso parcial na UI.
Fluxo desktop com projeto selecionado permanece para T042/T047; o smoke anterior cobriu apenas
inicialização/janelas/ACL. Não se declara o ciclo Git gráfico completo aprovado por esses mocks.
