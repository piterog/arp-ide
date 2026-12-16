# Evidência do histórico e grafo Git — ADR 011

## Implementação e regressões

Em 2026-12-09, o histórico paginado e o grafo foram exercitados no Fedora 45. A consulta começa
no HEAD e percorre todos os pais, incluindo merges; não carrega refs não alcançáveis pelo HEAD nem
consulta a rede. A interface exibe até 50 commits por página, mantém as conexões do grafo ao
carregar a página seguinte e identifica limites de clone raso e da sessão.

`cargo test --locked --offline -j 2 --lib --test git -- --test-threads=1` passou: 47 testes
unitários e 22 testes Git; a medição opcional foi ignorada na suíte padrão. A integração cobre
paginação com merge, pais e ordem topológica, cursor de uso único, troca de HEAD, cursor adulterado,
workspace e trust generation, HEAD destacado e não nascido, clone raso, histórico SHA-256
empacotado, recusa de revisões arbitrárias, framing, metadados hostis e cancelamento antes da
cópia. O teste SHA-256 confirma 54 commits empacotados, em duas páginas de 50 e 4, com OIDs de 64
caracteres e pais esperados.

A suíte frontend passou com 54 testes aprovados e 1 `todo` preexistente. Typecheck, lint e
Prettier passaram. Clippy (`--all-targets -- -D warnings`) e rustfmt passaram. O build de produção
Tauri passou com dependências Cargo offline.

O smoke desktop Fedora passou com D-Bus privado e seletor de diretório simulado. A fixture
temporária continha 54 commits alcançáveis, incluindo merge. O teste carregou duas páginas,
verificou as ligações, atualizou, fechou/reabriu o histórico e confirmou que HEAD, índice e arquivo
de demonstração permaneceram intactos. O cenário não usa repositório profissional nem remoto de
rede.

## Medição exploratória

Duas coletas por tamanho, em perfil `test` sem otimização, mediram o tempo da primeira página
incluindo snapshot privado, consultas Git, parsing e serialização. O Git de origem foi contado em
bytes de arquivos regulares. Fedora 45, Git 2.56.1, Intel Core i7-1355U, `/tmp` em tmpfs. Valores
são amostras locais, não metas ou garantias de latência.

| Commits alcançáveis | Bytes do `.git` de origem | Primeira página | Nós retornados |
| ------------------: | ------------------------: | --------------: | -------------: |
|                   1 |                    28.582 |    29,2–31,4 ms |              1 |
|                  54 |             53.966–53.971 |    38,4–42,4 ms |             50 |

RSS/PSS não fizeram parte dessas coletas end-to-end. A medição complementar, sincronizada com o
PID exato do auxiliar, está registrada em [`git-isolation.md`](git-isolation.md). A execução inicial sob manutenção automática
do Git falhou uma vez com recusa estruturada de layout não suportado; a causa não foi confirmada.
Com manutenção automática desativada na fixture de medição, as duas coletas controladas passaram
duas vezes. O teste fica `#[ignore]` por ser medição sem threshold e pode ser repetido com:

```sh
cargo test --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml --test git history_measure_first_page -- --exact --ignored --nocapture --test-threads=1
```

## Limites

- Página de até 50 commits e limite de 10.000 posições por sessão; cursor opaco de uso único,
  vinculado à janela, workspace, HEAD, fingerprint da ordem e geração de confiança; expiração em
  10 minutos.
- Cópia privada de até 32 MiB e 4.096 componentes; arquivo commit de até 64 KiB, autor de até
  1 KiB, assunto de até 8 KiB e 64 pais por nó. Auxiliar Git limitado a 4 MiB por consulta e 8 s;
  resposta IPC completa limitada a 1 MiB; operação respeita 60 s.
- Linux x86-64 com Landlock ABI >=5. Se cópia, parsing, autorização ou isolamento falhar, não há
  fallback para o `.git` original. O isolamento não se estende às outras operações Git nem ao
  terminal.
- As coletas end-to-end não incluem cache frio, pressão concorrente nem RSS/PSS; a medição
  complementar do helper está em `git-isolation.md`. Histórico de repositórios que ultrapassem os
  limites falha explicitamente. Branches não mescladas, tags e histórico de
  todas as refs ficam fora deste incremento.
