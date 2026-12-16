# T036 — serviço de terminal

Execução: 2026-12-04, Linux neste computador de referência. Testes em diretórios temporários,
shell `/bin/sh`, sem projetos profissionais ou remotos externos.

Comandos executados em `src-tauri/`:

```bash
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

Suíte Rust: 69 aprovados, zero falhas, um ignorado (probe live do Secret Service).
Clippy e formatação: exit code 0.

| Cenário | Resultado observado |
| --- | --- |
| Workspace não confiável | Abertura rejeitada com Untrusted |
| Acesso por outra janela/workspace | Entrada, leitura e fechamento rejeitados |
| Entrada vazia ou acima de 64 KiB | InvalidInput / LimitExceeded |
| Entrada/saída, cwd e resize | Resposta real do shell, diretório temporário e `stty size` 33 × 101 conferidos |
| Job em outro grupo de processos | `sleep` em background encerrado, PID ausente no procfs |
| Saída superior à fila | 6 MiB de bytes conhecidos recebidos integralmente |
| Fila saturada sem consumidor | Fechamento concluído dentro de 5 s |
| Falha controlada de leitura | Evento Failed, distinto de EOF |
| Falha de espera do filho | Estado falho retorna CleanupFailed |

Os cinco testes de integração estão em `src-tauri/tests/terminal.rs`; dois testes internos
verificam propagação das falhas. A suíte também preserva os três testes de PTY/processos T033.

Limites: a integração visual/IPC e teardown pelo fechamento da janela ainda pertencem à T039.
Não foram executados desktop, benchmark ou teste de daemon que sai da sessão com `setsid`.
Não se conclui contenção de processos arbitrários nem aceite da US3 a partir destes testes.

## Integração T039 — 2026-12-04

Painel xterm 6.0.0/addon-fit 0.11.0 carregado sob demanda, abertura explícita em workspace
confiável, input UTF-8 limitado, resize e scrollback de 5.000 linhas. Channel transporta um
frame por pull, com ID/sequência; o próximo pull aguarda a renderização do xterm. Espera sem
saída bloqueia no Rust por até 500 ms. Cleanup/revogação impedem novas aberturas e usam
spawn_blocking, incluindo fechamento pela janela. Não há shell genérico ou caminho de shell
recebido do frontend. O shell desta PoC é `/bin/sh`.

Validação desta etapa: 87 testes Rust passaram, um ignorado (cofre real); Vitest: 19 passaram,
um todo gráfico. Typecheck, lint, formatação, build e Clippy passaram. Os testes iniciais da
allowlist e lint precisaram acompanhar a nova superfície; um import async dos componentes no
teste do shell foi isolado corretamente, eliminando rejeições após teardown do Vitest.
Smoke desktop: quatro testes passaram em três specs (inicialização, duas janelas e ACL do cofre). Fluxo visual com projeto
realmente selecionado ainda depende de T042/T047, sem presumir aprovação por mock.

Auditoria npm encontrou DOMPurify transitivo do Monaco vulnerável (uma classificação high e
uma moderate); correção/validação na T049, sem downgrade automático do Monaco.
