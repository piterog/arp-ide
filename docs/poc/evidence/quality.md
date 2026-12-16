# Qualidade da PoC — T049 executada

**Atualização — 2026-12-14:** suíte Rust completa passou: 152 aprovados e 3 ignorados
(Secret Service real, benchmark end-to-end e benchmark de RSS/PSS). Clippy com `-D warnings`,
rustfmt e build Rust de release offline passaram. I07/G02 foram aceitas nas condições registradas
em [Git isolado](git-isolation.md); T047/T048 estão consolidadas e T050 aguarda o proprietário.
Smokes desktop e limites em [desktop](desktop.md).

Auditoria Cargo após adicionar validação de checksum e atualizar Serde para 1.0.230: zero
vulnerabilidades, zero versões yanked e um aviso informativo para `chrono` sem manutenção.
Relatório em [cargo-audit-git-checksum.json](cargo-audit-git-checksum.json). A árvore inclui
`chrono` apenas como dependência opcional não habilitada no caminho consultado. A auditoria não
significa risco zero.

**Revisão posterior:** SIGKILL do ArP release em desktop com seletor simulado recolheu o
analisador descartável e um descendente; 2 regressões Rust de supervisor e 5 testes de
integração de linguagem passaram. Clippy e rustfmt passaram. Frontend: 39 testes passaram,
1 todo; typecheck, lint e Prettier passaram; smoke desktop de duas abas e comparação passou.
O teste específico de executar o binário renomeado permanece pendente.

**Retomada ADRs 007/008:** a suíte Rust completa passou com um teste de Secret Service ignorado;
Clippy passou. A regressão LSP desktop passou com build de produção, rede isolada e seletor
simulado. Seis coletas ArP sem projeto foram registradas em
`docs/poc/offline/performance-no-project-20261208.json`; sem sinal de janela pronta, não medem
startup confiável. Seis coletas PhpStorm ficaram não executadas porque havia instância aberta.
O teste de morte abrupta do ArP e a comparação completa continuam pendentes.

**Rodada posterior em 2026-12-08:** após o canal LSP e correções de navegação, `cargo test
--locked --offline`, Clippy e `cargo fmt --check` concluíram com exit 0. Frontend: typecheck,
lint, 32 testes Vitest aprovados (1 todo) e Prettier passaram; 10 testes Python passaram.
Build release e smoke desktop padrão concluíram; os testes que requerem variáveis de sessão
foram ignorados nessa rodada padrão e executados separadamente conforme [desktop.md](desktop.md).
As auditorias históricas abaixo não foram repetidas nesta rodada. O teste de tradução LSP inclui
rejeição de destino fora do workspace; a validação nativa inclui chamadas entre janelas.
Onze filhos Phpactor de testes interrompidos sobreviveram até serem encerrados após identificação;
isso segue como impedimento de T047 e está tratado na ADR 007.

O teste da matriz offline revelou resposta JSON-RPC inválida no próprio executor. Foi corrigida
com regressão; a execução original e a repetição de Laravel 11 estão em [offline](../offline/README.md).
Teste desktop com servidor LSP descartável confirmou falha distinta no backend para solicitação
do servidor com ID concorrente: não houve resposta em 10 s. Ver [ADR 008](../../decisions/008-lsp-server-requests.md).

**Atualização 2026-12-08**: o smoke integrado ampliado passou online e em rede isolada após as
tentativas históricas registradas abaixo. Consulte [desktop.md](desktop.md); os demais checks
abaixo não foram repetidos nesta rodada.

Atualização: 2026-12-07, Fedora 45, workspace local. Testes Python foram executados em
2026-12-06; testes frontend, instalação, auditorias npm/Cargo, Rust, typecheck, lint, formatação, build e smoke
básico foram executados ou repetidos em 2026-12-07. T049 concluída, com aviso residual documentado.
Este registro não é o aceite da PoC; testes gráficos completos e medições continuam pendentes.

## Verificações executadas

| Comando | Resultado observado |
| --- | --- |
| `npm run typecheck` | Exit 0, sem erros TypeScript/Vue. |
| `npm run lint` | Exit 0, zero warnings permitidos. |
| `npm run format:check` | Exit 0, arquivos verificados pelo Prettier conformes. |
| `npm run test:unit` | Exit 0; 10 arquivos, 31 testes aprovados e 1 `todo` de interação gráfica. |
| `npm audit --json` | Exit 0 em 2026-12-07; 0 vulnerabilidades informadas, 621 dependências no [relatório](npm-audit.json). |
| `src-tauri/target/poc-tools/bin/cargo-audit audit --db src-tauri/target/poc-tools/advisory-db --file src-tauri/Cargo.lock --json` | Exit 0 após correções; 0 vulnerabilidades e 1 aviso informativo de dependência sem manutenção. |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked` | Exit 0 em 2026-12-07; 104 aprovados, 0 falhos e 1 ignorado, probe real do Secret Service. |
| `cargo test --manifest-path src-tauri/Cargo.toml --locked --test ipc` | Exit 0 após aplicar ADR 005; 6 testes, incluindo CSP com exceção restrita a estilos. A suíte Rust de 104 acima é anterior a essa alteração de configuração. |
| `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Exit 0. |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings` | Exit 0. |
| `CARGO_NET_OFFLINE=true npm run test:desktop` | Exit 0 em 2026-12-07; release recompilado após ADR 005, 4 testes desktop aprovados e 1 integrado ignorado na rodada padrão. |
| `npx wdio run tests/desktop/wdio.conf.ts --spec tests/desktop/security.spec.ts` | Exit 0 após ampliar o teste; 3 casos aprovados, incluindo estilos nativos, script inline bloqueado e ACL do cofre. |
| Smoke integrado inicial com `ARP_DESKTOP_SESSION`, conforme [desktop.md](desktop.md) | Exit 0, 1 teste aprovado antes da ampliação do caso; tentativas posteriores ampliadas falharam e continuam documentadas, sem aprovação automática. |
| `npx wdio run tests/browser/wdio.conf.ts` | Exit 0; 1 teste de atalhos no Monaco/WebKit com IPC simulado. Depois, o proprietário confirmou os atalhos no editor real; ver [editor-shortcuts.md](editor-shortcuts.md). |
| Comparação de CSP conforme [editor-layout.md](editor-layout.md) | Exit 0; 2 casos comparativos. ADR 005 aplicada, release compilado e política confirmada nativamente; smoke ampliado de colagem ainda pendente, com tentativas falhas documentadas. |
| `python3 -m unittest discover -s tests/integration -p 'measurement_test.py' -v` | Exit 0; 10 testes aprovados, incluindo subprocessos descartáveis e classificação de resultados. |
| `python3 -m py_compile scripts/poc/prepare-manual-demo.py` | Exit 0. |

Trechos de saída redigidos, sem conteúdo de projetos profissionais:

```text
Vitest: Test Files 10 passed (10); Tests 31 passed | 1 todo (32)
Clippy: Finished `dev` profile
Rust: 104 passed, 0 failed, 1 ignored (soma dos executáveis de teste)
unittest: Ran 10 tests; OK
npm audit: vulnerabilities {info:0, low:0, moderate:0, high:0, critical:0, total:0}
release: Finished `release` profile [optimized]
desktop: 1 passing; 1 skipped; 2 passing; 1 passing
```

O probe real do cofre é ignorado na suíte Rust por criar/remover um item fictício. O desktop
exercitou o probe real e a recusa pela ACL da janela secundária. O teste integrado foi ignorado
sem `ARP_DESKTOP_SESSION` na rodada padrão. Depois, uma execução explícita com essa variável e
seleção humana passou no caso integrado de editor/terminal/busca/Git/IA. T018/T047 permanecem
parciais, com itens manuais e duas janelas com ferramentas ainda pendentes. Detalhes em
[desktop.md](desktop.md).
O Vite manteve o aviso de chunks acima de 500 kB, incluindo Monaco carregado sob demanda.
O driver registrou uma conexão recusada transitória no startup e a recusa de ACL esperada pelo
teste negativo; os quatro casos básicos concluíram com sucesso. Não houve supressão desses logs.

## Regressões corrigidas e verificadas

- O novo teste de encerramento durante `initialize` do LSP falhou antes da correção: a sessão
  ainda não registrada deixava o analisador vivo. Após registrar antes do handshake, o mesmo
  teste passou e confirmou a coleta do processo controlado. Encerramento e IPC bloqueante
  executam fora da thread da interface; protocolo e escrita sob backpressure têm prazos.
- O teste stdio envia uma notificação de 128 KiB para conferir framing com escrita parcial no
  pipe. Fechamento usa orçamento de 2 s gracioso + 3 s forçado; uma falha mantém o registro para
  nova tentativa, e erros de descarte são registrados. Não há injeção automatizada de todas as
  falhas possíveis de cleanup nem medição gráfica dessa duração.
- O cwd do terminal usa o descritor da raiz autorizada; uma regressão troca o caminho da raiz
  e verifica que o shell permanece no diretório original.
- O backend impede fechamento com buffer marcado como não salvo. Testes de workspace verificam
  a recusa e a liberação após marcar como limpo; o componente verifica save conflitante e
  recuperação de texto vazio. Fechar a janela com Monaco sujo continua `not_run`.
- Staged bruto permanece inacessível pela desserialização IPC. A IA mock filtra contexto,
  rejeita revisão obsoleta e preserva rascunho editado nos testes de componentes.
- A auditoria npm inicial encontrou DOMPurify transitivo do Monaco. Foi aplicado override
  exato `3.5.0`, corrigido conforme o [advisory oficial GHSA-hrxw-jjj6-2g2j](https://github.com/advisories/GHSA-hrxw-jjj6-2g2j).
  Há teste do sanitizador com formulários aninhados; a auditoria repetida retornou zero achados.
  Isso não garante ausência de vulnerabilidades ainda não publicadas.

Durante os ajustes, Clippy apontou condicionais aninhadas nos novos trechos; foram corrigidas e
a execução final acima passou com `-D warnings`. Esses diagnósticos não foram suprimidos.

## Auditoria Rust executada — 2026-12-07

Após a autorização do proprietário, a instalação abaixo concluiu com exit 0. A consulta ao
executável confirmou `cargo-audit 0.23.0`:

```bash
cargo install --locked --no-default-features \
  --root $HOME/dev/ArP/src-tauri/target/poc-tools \
  --version '=0.23.0' cargo-audit
src-tauri/target/poc-tools/bin/cargo-audit audit \
  --db src-tauri/target/poc-tools/advisory-db --file src-tauri/Cargo.lock --json
```

Metadados: Apache-2.0/MIT, Rust mínimo 1.88 compatível com o compilador local. A compilação da
ferramenta avisou sobre `pin-project-lite 0.2.17` yanked no lockfile publicado por ela; a instalação
concluiu com esse lockfile. Detalhes em [install-review.md](../install-review.md).

A [primeira auditoria](cargo-audit-before.json) retornou exit 1: duas vulnerabilidades em
`serde_json 1.0.154`, um aviso `chrono 0.4.45` unmaintained e um aviso `pin-project-lite 0.2.18`
yanked. Os dois advisories serde_json são
[RUSTSEC-2026-0649](https://raw.githubusercontent.com/RustSec/advisory-db/main/crates/serde_json/RUSTSEC-2026-0649.md),
sobre validação de RawValue, e
[RUSTSEC-2026-0650](https://raw.githubusercontent.com/RustSec/advisory-db/main/crates/serde_json/RUSTSEC-2026-0650.md),
sobre stack overflow por wrappers RawValue recursivos. Ambos indicam correção em `>=1.0.157`.
O feature `raw_value` está ativo no ArP por Tauri/serialize-to-javascript; a correção é pertinente
ao grafo compilado. Não foi afirmada exploração da aplicação, nem houve teste de ataque em dados reais.

Aplicadas somente duas atualizações: dependência direta `serde_json = "=1.0.157"` e dependência
transitiva `pin-project-lite 0.2.19`, com versões/checksums no lockfile. A comparação dos conjuntos
de pacotes antes/depois confirmou somente essas duas substituições. Licenças permanecem MIT ou
Apache-2.0. Adicionados dois testes de regressão para conteúdo RawValue inválido e wrappers
recursivos com payload pequeno, sem provocar deliberadamente stack overflow.

A [auditoria repetida](cargo-audit.json) retornou exit 0: **0 vulnerabilidades, nenhum aviso de
pacote yanked e 1 aviso unmaintained**. Nenhum advisory foi ignorado e a checagem de pacotes
yanked permaneceu ativa; `settings.ignore` está vazio no JSON. Base RustSec: 1.626 advisories, commit
`c3bc49d6e15567a54597cb9be2abb292001b7f6e`, atualizado em `2026-12-07T10:18:22+01:00`.
Foram examinadas 478 dependências do lockfile.

Hashes SHA-256 do `Cargo.lock`:

```text
antes: 763ac6488c9148a60f8f39bd8fd10a436115c9269654e3e21fcc81c799886d99
após:  cc1c4dac1a087b6f3a89659298a44328e2e255304f32b273a113a1b7329f331b
```

O aviso residual [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
informa que todas as versões de `chrono` estão sem manutenção. `Cargo.lock` o inclui como
dependência opcional de `serde_with 3.25.0`; `cargo tree --locked -i chrono` e a consulta com
`--target all` retornaram `nothing to print`. A árvore de features ativa de `serde_with` mostra
`alloc/default/macros/std`, sem `chrono_0_4`. O pacote não consta da árvore compilada consultada,
mas o aviso permanece registrado. Habilitar esse feature no futuro exige reavaliar a dependência.
O código de saída zero da auditoria padrão não equivale a zero avisos ou aceite final.

## Registro histórico — limites e continuação

O fluxo integrado com seleção nativa passou e o proprietário confirmou os atalhos no editor.
A colagem revelou falha de layout causada por estilos bloqueados; a correção de CSP foi
aprovada/aplicada na ADR 005 e confirmada para estilos/scripts no release. Confirmação visual
da colagem foi recebida do proprietário. A rodada online concluiu conflito/diff, recuperação,
arquivo grande com persistência e fechamento protegido; ver [US1](us1.md). O engine observado
foi US International via IBus, sem teste de conversão CJK. Offline, smoke ampliado completo,
ferramentas simultâneas em duas janelas e medições continuam pendentes. A comparação real com
o baseline não foi executada; na última consulta ele estava em uso e deve ser reconferido na retomada.
Não foram inferidos números de memória, latência ou startup a partir do bundle/testes.
T018, T047, T048 e a decisão T050 permanecem abertas; a fundação do produto segue bloqueada.
O trabalho foi pausado pelo proprietário depois da rodada do arquivo grande, com a aplicação
encerrada normalmente. O proprietário autorizou a retomada em 2026-12-08.

**Estado atualizado em 2026-12-11:** T018 foi concluída nas amostras; T047/T048 foram
consolidadas com limitações nas evidências; T050 aguarda decisão explícita do proprietário e a
fundação segue bloqueada. A conversão CJK por IME, um fluxo integrado offline cobrindo todas as
telas e medidas confiáveis de startup/projeto permanecem sem evidência. A comparação com PhpStorm
foi dispensada e não há alegação de desempenho relativo.
