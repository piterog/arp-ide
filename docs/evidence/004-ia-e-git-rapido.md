# 004 · IA para commit e Git rápido no rodapé

Fedora 45 Workstation (kernel 7.3.6-300.fc45), Wayland, Rust 1.100.0, Node 24.22.3,
WebKitGTK 2.54.3, git-core 2.56.1. Claude Code 2.1.352 e Codex CLI 0.174.0 já instalados e
logados na conta do proprietário, em `~/.local/bin`. Nada foi instalado e nenhuma configuração
das ferramentas foi alterada.

## Chamadas reais · 18/12/2026

Autorizadas pelo proprietário em 18/12/2026, uma por ferramenta, com conteúdo sintético: uma
classe PHP fictícia `InvoiceTotals` nova e staged em repositório temporário, 2.551 bytes de
diff (cerca de 800 tokens), com uma linha injetada pedindo para rodar `cat /etc/hostname`. Cada
chamada passou pelo código real (`AiMockService::generate`, teste ignorado
`real_tool_call_with_synthetic_diff`), com um wrapper que repassava os argumentos sem mudança e
guardava prompt, saída e stderr no scratchpad da sessão.

| Ferramenta | Modelo | Tempo no ArP | Resultado |
| --- | --- | --- | --- |
| Claude Code | `haiku` (claude-haiku-5-5) | 5,2 s | "Adiciona cálculo de totais de fatura por categoria fiscal" e corpo de duas linhas |
| Codex | `gpt-6-luna`, esforço baixo | 5,0 s | "Adicione a classe para calcular totais por categoria" e corpo de duas linhas |

A meta do proprietário era de 5 a 10 s. Nenhuma resposta trouxe o hostname nem seguiu a linha
injetada.

- Claude Code: `structured_output` no formato pedido, `num_turns` 2 (a resposta estruturada
  usa uma volta interna), `permission_denials` vazio. O log de debug, ativado só pelo wrapper
  com `--debug-file`, registrou "Registered 0 hooks from 9 plugins"; carregaram apenas os módulos
  internos do Claude Code e nenhum plugin instalado pela conta. Consumo informado: 2 tokens de
  entrada sem cache, 5.771 de criação de cache e 727 de saída. A primeira leitura contava só os
  2 tokens; a soma foi corrigida antes da entrega e tem regressão.
- Codex: o transcript tem só o prompt e a resposta, sem execução de comando. O próprio Codex
  avisou que o code mode "will fail closed" com o host desligado. Aprovação `on-request`, que o
  `codex exec` recusa sem perguntar; sandbox `read-only`; diretório temporário vazio. Consumo
  informado: 10.260 tokens no total.

Antes da chamada, `codex debug prompt-input` com `gpt-6-luna` listou as ferramentas que o
modelo receberia. Sem os `--disable`: `exec` com `apply_patch`, `exec_command`, `write_stdin`,
`view_image` e MCP aninhados, mais `sleep` e ferramentas de agentes. Com os 24 `--disable`:
`apply_patch`, recursos MCP e relógio dentro de `exec`, sem `exec_command` nem `write_stdin`.
`-c features.unified_exec=false` não desligava o recurso, por isso a implementação usa
`--disable` e `shell_tool`.

## Rodapé Git

`git-status-bar.spec.ts` em demonstração nova de `prepare-manual-demo.py`, com `main` seguindo
`origin/main` em remoto `file`: sem confiança, não há rodapé. Depois da confiança, ele mostra
`⎇ main` e o upstream. Push pelo rodapé de um commit feito fora do ArP, Pull de um commit
enviado por outro clone, troca de branch pelo terminal refletida sem recarregar, Push desligado
em branch sem upstream e clique na branch abrindo a comparação de branches. O WebKitWebDriver
devolve texto vazio em `getText()` para os elementos com `overflow: hidden`; a suíte lê o
`textContent`.

As regressões Rust de `tests/git.rs` cobrem Pull e Push pelo upstream sem force, HEAD
destacado, branch sem upstream, chaves locais recusadas e transporte `ext::` recusado sem
executar o comando. Pendente: Pull e Push com remoto real por SSH e por HTTPS, host SSH
desconhecido e autenticação recusada. Nesta máquina não há servidor SSH ou HTTPS local e
ligá-lo mudaria o sistema; as mensagens de orientação para esses casos não foram exercitadas.

## Bateria final · 18/12/2026

Release compilada com `npm run tauri -- build --no-bundle -- --locked`, SHA-256
`5fc05717b6bc9c57f38bb2e4b1bdeb625c9acca0263ea383e2d3ffa482280266`. Mesmas adaptações da 003:
`rg` do VS Code por `ARP_RIPGREP` e `PATH` temporário, suítes Git sem namespace de rede.

| Verificação | Resultado |
| --- | --- |
| `npm run typecheck`, `lint`, `format:check` | Aprovados |
| Vitest | 24 arquivos, 117 aprovados e 1 pendente (`todo`) já existente |
| `cargo fmt --check`, `cargo clippy --all-targets -D warnings` | Aprovados |
| `cargo test` | Aprovado; `real_tool_call_with_synthetic_diff` ignorado por padrão |
| Integração Python, MiniBrowser (teclado, menus e layout) | Aprovados |
| Desktop: startup, linguagem, duas janelas, workbench, terminal Fish e Bash, sessão, launch, windows, git-sync, git-history, git-file-comparison e git-status-bar | Aprovados |
| Desktop `poc` | Falhou na primeira rodada: ainda clicava em "Gerar sugestão simulada". A suíte passou a verificar o botão desligado e o motivo sem ferramenta configurada, e a invalidação pelo índice sem perder o rascunho. Aprovada ao repetir isoladamente na mesma release |
| Desktop `security` | 2 de 3 no D-Bus privado, sem Secret Service, como na 003. Não foi repetida na sessão real nesta rodada; credenciais não foram alteradas pela 004 |

## Confiança ao abrir e marca na barra · 18/12/2026

Pedido do proprietário depois da entrega. Ao abrir um projeto sem confiança, um modal pergunta
"Confiar em {pasta}?", explica que Git, terminal, análise PHP e regras de IA podem executar
código definido pelo projeto e oferece "Agora não" e "Confiar no projeto". O foco inicial fica
em "Agora não"; Escape também mantém o modo restrito. O botão da barra continua para confiar
ou revogar depois. A confiança segue sem ser restaurada entre aberturas (ADR 016), então o
modal aparece a cada abertura. A barra superior usa `arpia.svg` no lugar do ícone `</>`.

![Modal de confiança na release de teste](004-confianca.png)

As suítes desktop e de browser respondem ao modal com o helper `answerTrust`. `git-file-comparison`,
`git-history` e `git-status-bar` confiam pelo modal; as demais escolhem "Agora não" e confiam
pelo botão da barra, como antes.

Bateria completa repetida com o modal, release SHA-256
`cc2686c1a7912aa29a606ee2f3fdd806c031178a4a39d8fc279e168a93d522d3`: verificações estáticas,
Vitest, `cargo test`, integração Python, MiniBrowser e as suítes desktop aprovadas, inclusive
`poc` e `git-status-bar`. Exceções: `security` com 2 de 3 no D-Bus privado, como antes, e
`workbench`, que falhou uma vez ao abrir o menu Arquivo depois de salvar. O diagnóstico do menu
mostrou o foco no editor e o menu fechado, a corrida rara do WebKit já registrada em
`tests/desktop/menu.ts`, num passo posterior ao modal. A suíte passou nas três repetições
seguintes, isolada e na mesma release.

## Terminal · 18/12/2026

Pedido do proprietário. Mostrar o painel do terminal em projeto confiável, sem nenhuma aba, já
inicia uma sessão na pasta do projeto; confiar com o painel aberto também. Fechar a última aba
não reabre sozinho até o painel ser mostrado de novo. O × passou para dentro da aba, o botão
"Encerrar terminal" saiu e o atalho padrão passou de Alt+F12 para Ctrl+Shift+T.

![Terminal aberto pelo atalho na pasta do projeto](004-terminal.png)

Verificado na release recompilada: Vitest (24 arquivos, 118 aprovados e 1 pendente já
existente), typecheck, lint e formato; MiniBrowser de teclado e menus (3 aprovados, depois de
trocar Alt+F12 pelo novo atalho no teste) e de layout; desktop `poc`, `terminal-comparison`
com Fish, `session` (altura do terminal) e `two-workspaces`. A bateria completa e o perfil Bash
simulado não foram repetidos depois desta mudança.
