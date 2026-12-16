# Evidência da comparação Git isolada

## Medição do auxiliar do histórico — I07 — 2026-12-14

O teste exploratório `services::git_isolation::tests::history_measure_helper_rss_pss` cria um
repositório descartável com 1 ou 54 commits, cada commit contendo uma mensagem repetida de 32 KiB.
Ele consulta os objetos de uma página através do helper isolado e lê `/proc/<pid>/status` e
`smaps_rollup` pelo PID exato retornado por `Command::spawn`, dentro do loop que drena stdout. Não
há varredura de processos nem correspondência por nome. Foram feitas quatro execuções sequenciais
em perfil `test`, sem otimização, no ambiente Fedora registrado em
[`environment.json`](../environment.json):

| Commits no fixture | Bytes em `.git` | Commits na página | Bytes retornados | Tempo do helper | Amostras RSS/PSS | Maior RSS observado | Maior PSS observado |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 27.623 | 1 | 32.990 | 7,620–9,209 ms | 1 / 1 | 425.984–454.656 bytes | 207.872–238.592 bytes |
| 54 | 38.705–38.720 | 50 | 1.651.900 | 141,640–146,606 ms | 26 / 26 | 4.378.624–4.616.192 bytes | 2.351.104–2.464.768 bytes |

RSS usa `VmRSS`; PSS usa `Pss` de `smaps_rollup`. Os valores são o maior valor observado durante
as amostras, não o high-water mark do kernel. A fixture pequena só permitiu uma leitura enquanto
o processo ainda estava acessível; a grande teve 26 amostras. São medidas locais exploratórias,
de helper isolado e saída artificialmente ampliada por mensagens repetidas. Não representam
limites garantidos nem a memória total do ArP. A medição end-to-end da primeira página (incluindo
snapshot, parsing e resposta) e os bytes de origem permanecem na tabela de
[`git-history.md`](git-history.md); os bytes realmente copiados no snapshot estão medidos na seção
“Cópia privada dos metadados” abaixo.

O teste focado passou quatro execuções. A I07 está concluída com esta limitação explícita de
resolução; o teste continua ignorado na suíte padrão por ser benchmark exploratório sem threshold.

## Cobertura adicional de isolamento e falhas — 2026-12-11

Novas regressões fecham I03/I05 nas condições declaradas: um bind mount de refs em namespace
privado é recusado por `openat2` com `NO_XDEV`; troca concorrente de ref regular/symlink para
sentinela externa nunca copia o conteúdo externo; hardlink é lido apenas pelo nome regular
autorizado; e a verificação final detecta refs/objetos adicionados depois do snapshot. A regressão
de ENOSPC usa tmpfs privado de 64 MiB, enche o filesystem após a primeira escrita, observa ENOSPC
real no writer, confirma erro sem resultado parcial e remoção da cópia incompleta. Também foram
exercitados o limite de 4.096 entradas e timeout antes da cópia.

O checksum final do índice agora é validado antes de consultar Git: SHA-1 usa `sha1-checked` 0.10.0,
com detecção de colisão compatível com o formato Git; SHA-256 usa `sha2` já presente. Fixtures
SHA-1 e SHA-256 passam com checksum válido; checksum adulterado é recusado nos dois formatos. O
checksum é detecção de integridade do arquivo, não autenticação do repositório.

Validação após essas alterações: suíte Rust completa **152 passaram, 2 ignorados**; suíte Git
**27 passaram, 1 ignorado**; suíte `git_snapshot` **18 passaram**; Clippy (`--all-targets -D
warnings`) e rustfmt passaram. O teste de medição ignorado é exploratório e o teste live do Secret
Service requer sessão; nenhum foi tratado como aprovado.

O binário de auditoria Cargo do workspace foi executado contra o banco local atualizado em
2026-12-11: zero vulnerabilidades e zero versões yanked. Restou um aviso informativo para
`chrono` sem manutenção, dependência opcional não habilitada no caminho consultado. As versões
Serde yanked foram atualizadas para 1.0.230. Build e testes com o lockfile passaram. Relatório
bruto em `cargo-audit-git-checksum.json`; isso não equivale a risco zero.

## Retomada desktop e regressões — 2026-12-11

`CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked` concluiu com sucesso;
typecheck e build Vite passaram, com o aviso já conhecido de chunk Monaco acima de 500 kB. O
`tests/desktop/git-file-comparison.spec.ts` passou (1 teste) em release Fedora, com D-Bus privado,
portal simulado e fixture descartável `/tmp/arp-poc-validation-fr0z9zyq/repo`. Os dois escopos,
leitura somente, integridade do índice/HEAD/arquivo, revogação, reabertura e fechamento passaram.
O ambiente registrou avisos de AT-SPI/permissão e um fallback do `scrollIntoView`; não houve
falha do teste. Esta execução não usou namespace de rede.

## Regressão end-to-end SHA-256 — 2026-12-11

Em `src-tauri/tests/git.rs`, a fixture SHA-256 verifica os dois escopos, revisões dos blobs com
OIDs obtidos do Git, identidade hash do lado em disco, BOM/CRLF e bytes exatos do índice e arquivo
após as leituras. Outros casos novos cobrem criação staged, remoção staged, HEAD sem commit,
arquivo vazio distinto de ausente, nome iniciado por hífen, rejeição de prefixo pathspec `:` e
symlink do arquivo para uma sentinela externa. Também são conferidos OIDs SHA-1, intent-to-add
nos dois escopos, caminhos com espaço/Unicode/dois-pontos/newline e recusa de conflitos staged
e unstaged. A suíte Git confirmou esses casos; I02 está concluída.

Também passaram regressões de rejeição de FIFO em refs e de erro `ENOSPC` injetado no writer
de cópia após o primeiro bloco (`git_snapshot`, 10 testes). A suíte Git passou com 26 testes e
1 medição ignorada. O teste `ENOSPC` injetado verifica o mapeamento de erro. A regressão posterior
em tmpfs privado, descrita no início desta página, também comprova ENOSPC real e limpeza de escrita
parcial.
Uma regressão adicional confirma erro sem par parcial para objeto Git corrompido nos dois escopos;
UTF-8 inválido sem NUL também é recusado.

A revisão também identificou que o diff checava confiança atual, mas não a geração capturada na
requisição. Agora serviço e callback IPC invalidam comparação antiga se a confiança for revogada
e concedida novamente, usando `STALE`. A regressão Rust confirma rejeição antes de consultar Git
e no guard de entrega. A suíte Rust completa passou: 142 testes aprovados, 2 ignorados
(Secret Service real e medição exploratória de histórico).

## Integração em 2026-12-09

A comparação funcional HEAD/índice/disco passou na suíte Git (18 testes), com limites JSON,
nomes incomuns e recusa de symlinks externos, alternates e intent-to-add. A suíte Rust completa
passou (um teste de cofre real ignorado); depois, 9 regressões focadas da cópia e Clippy passaram.
Frontend: 43 testes passaram, 1 todo; typecheck, lint e formatação passaram.

O release passou no desktop Fedora com D-Bus privado, seletor simulado e rede normal:
quatro lados staged/unstaged corretos, somente leitura nos dois painéis, índice/HEAD/disco
preservados, revogação/reabertura e fechamento. O executor com namespaces retornou isolamento
indisponível; não houve fallback sem restrições. A causa exata dessa indisponibilidade não foi
atribuída. Tentativas visuais anteriores falharam por seletores antigos de Monaco e layout;
o teste usa as classes atuais, normaliza espaços e o painel tem altura explícita.

O executor usa Landlock ABI >=5 e seccomp em Linux x86-64, com runtime por inode: Git,
carregador ELF, libc, pcre2 e zlib; o dispositivo nulo validado é permitido para stdio.
Permite leitura da cópia e runtime declarado, nega sockets, subprocessos e escrita em arquivos
regulares. Limites por consulta: 8 s, 1 MiB de saída combinada, 192 MiB de espaço virtual,
32 descritores e CPU soft/hard de 4/5 s. Essa seção registra limites de recursos, não a medição
RSS/PSS; os valores amostrados do helper estão na seção I07 acima.

## Cópia privada dos metadados

Em 2026-12-09, no Fedora 45, kernel `7.3.6-300.fc45.x86_64`, Git `2.56.1`, Intel Core
i7-1355U e `/tmp` em `tmpfs`, o teste Rust abaixo mediu dois estados de um repositório
descartável SHA-1. A primeira amostra tinha um commit com um arquivo de 13 bytes e objetos soltos. A segunda
acrescentou um commit com um blob de 16 MiB de bytes pseudorrandômicos determinísticos e
executou `git gc` antes da medição. As contagens incluem os arquivos regulares do `.git`
sintético. Os tempos são de uma execução em perfil `test` sem otimização, com criação,
verificação final e remoção cronometradas separadamente. A criação inclui a primeira
verificação da origem e exclui a preparação da fixture. A cópia acontece no processo Rust;
o auxiliar Git não participa desta medição.

| Fixture | Arquivos copiados ou gerados | Bytes no `.git` privado | Criação | Verificação final | Remoção |
| --- | ---: | ---: | ---: | ---: | ---: |
| Objetos soltos | 7 | 466 | 0,831 ms | 0,057 ms | 0,374 ms |
| Pack com blob de 16 MiB | 6 | 16.784.397 | 13,566 ms | 0,050 ms | 1,781 ms |

As duas amostras terminaram com o diretório temporário da fixture vazio. Os nove testes do
módulo passaram, incluindo Git SHA-1 e SHA-256 com objetos soltos e empacotados, alternates
absolutos e relativos, symlinks, includes, hooks, refs de substituição empacotadas, troca de
índice, limite de bytes, split index, intent-to-add, cancelamento entre blocos, remoção de uma
cópia órfã preservando uma ativa e erro explícito na remoção de uma entrada inesperada.

```sh
cargo test --locked --offline --manifest-path src-tauri/Cargo.toml --lib git_snapshot -- --nocapture
```

A cópia aceita até 32 MiB de dados de entrada e 4.096 arquivos/diretórios, com caminho de
até 1.024 bytes e profundidade de 12. Os descritores são mantidos apenas para a árvore em
travessia e reaproveitados a cada filho. O índice tem teto de 4 MiB, a configuração 64 KiB,
HEAD e refs soltas 4 KiB por arquivo, e `packed-refs` e `shallow` 2 MiB por arquivo. A
preparação tem prazo de 10 s, a verificação final 5 s e ambas respeitam o prazo superior da
operação. Há até quatro cópias por conta. A checagem de espaço exige 32 MiB mais 4.104 blocos
do filesystem e verifica inodes quando o filesystem informa a capacidade. Este espaço continua
sujeito ao uso concorrente. A leitura valida o layout do índice versões 2 e 3 e aceita somente
as extensões opcionais `TREE`, `REUC`, `UNTR`, `FSMN`, `EOIE` e `IEOT`; o checksum do índice é
recomputado e comparado antes de aceitar a cópia. Montagem cruzada e ENOSPC real não fizeram parte
dessa medição inicial; foram cobertos por regressões adicionais no início desta página.

Esta medição não caracterizou disco persistente, cache frio, pressão concorrente ou o uso de
RSS/PSS pelo auxiliar. A regressão de recuperação encerrou um subprocesso real com `exit`
sem chamar os destrutores Rust e verificou a remoção da cópia órfã. A regressão da limpeza
inseriu um symlink diretamente na cópia, verificou `CleanupFailed` e confirmou a integridade
do alvo externo. Montagem cruzada e esgotamento real de espaço não fizeram parte dessa medição
inicial; as regressões adicionais estão registradas no início desta página.
