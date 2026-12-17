# 003 · Melhorias do piloto no Fedora

## Referência anterior à integração em 16/12/2026

Fedora 45 Workstation, Wayland, Node 24.22.3, Rust 1.100.0, ArP 0.1.0 local.
SHA-256 da release 002 `5ae48cab1bd886d821403cd6ecbc2b978e9ad9ec7e32c1fd114e1b3f5d40686b`.

Uma amostra de abertura em 608 ms entre criação da sessão WebKitWebDriver e primeira consulta ao DOM que encontrou a pasta src. Perfil XDG temporário, rede isolada, processo com argumento ponto em repositório de prepare-manual-demo.py e composer.json da fixture PHP 8.2. O rodapé mostrou PHP 7.0 em modo restrito. Inclui custos da automação. As primeiras tentativas sem TAURI_WEBVIEW_AUTOMATION=true falharam. A sessão isolada emitiu avisos de acessibilidade e montagem virtual.

Referência para os demais percursos por inspeção e pelos [roteiros anteriores](002-ide-diaria.md). A barra tem formulário fixo e Alt+F12, sem atalho de painel Git. O terminal usa /bin/sh, abas numeradas e fechamento separado. A altura inferior limita-se a 500 px e 55vh. A abertura mostra um A estilizado. A conta do Fedora nesta rodada usa Fish.

## US2 · Validação de menus em 17/12/2026

Vitest executou 12 casos nas suítes `command-registry`, `workbench-menu` e `editor-workspace`, todos aprovados. No primeiro ensaio com MiniBrowser 2.54.3 e arquivos simulados, passou o percurso de arquivo somente leitura, Sobre e alternância de painéis. A abertura por ponteiro e o percurso de edição exigiram correções e nova execução. A suíte usa uma área de transferência simulada para tornar a recusa de permissão reproduzível.

## Integração e entrega · 17/12/2026

Fedora 45 Workstation (kernel 7.3.6-300.fc45), Wayland, Node 24.22.3, Rust 1.100.0, WebKitGTK 2.54.3, git-core 2.56.1, Fish 4.9.3, PHP CLI 8.5.13 e Phpactor 2026.11.22.0. Release 003 compilada com `npm run tauri -- build --no-bundle -- --locked`, SHA-256 `3fc24846072d94b42de99d7418e238d039e8bb945ae4f2ffac36afed2fd2292e`, já com a correção de branches descrita abaixo. A mesma bateria passou antes na release sem ela (`b6ed7ac4…`), exceto pela falha intermitente. Cada cenário desktop usou demonstração nova de `prepare-manual-demo.py`, perfil XDG temporário e portal de seleção simulado. A escolha humana no seletor nativo não foi repetida nesta rodada.

### Adaptações do ambiente de teste

- O ripgrep não está instalado neste Fedora. Sem ele, 14 testes de `tests/search.rs` falharam. Os testes usaram o `rg` 13.0.0 incluído no VS Code, por `ARP_RIPGREP` no aplicativo e por um `PATH` temporário no `cargo test`. Nenhum pacote foi instalado.
- O auxiliar Landlock do Git ([ADR 010](../decisions/010-git-isolation.md)) recusa iniciar dentro dos namespaces de `run-desktop-isolated.sh` e mostra "Não foi possível aplicar o isolamento seguro do Git". As suítes Git rodaram com D-Bus privado e portal simulado, sem isolar a rede, como em 11/12. Os 46 testes Rust de Git passam.
- Sem uma segunda conta, o perfil Bash usou namespace de usuário e montagem com uma cópia de `/etc/passwd` em que só o shell da conta muda para `/bin/bash`. A conta real continua com Fish.

### Resultados da rodada final

| Verificação | Resultado |
| --- | --- |
| `npm run typecheck`, `lint`, `format:check` | Aprovados |
| `npm run test:unit` | 22 arquivos, 111 casos aprovados e 1 pendente (`test.todo` anterior) |
| `cargo fmt --check`, `cargo clippy --all-targets -D warnings` | Aprovados |
| `cargo test --locked -j 2 -- --test-threads=1` | 209 aprovados, 0 falhas, 3 ignorados |
| `python3 -m unittest discover -s tests/integration -p '*_test.py'` | 13 aprovados |
| MiniBrowser: teclado e menus · layout | 3 e 2 aprovados |
| Desktop US1 | `startup` com PHP 8.2 (plataforma), Laravel 11 (PHP 8.4), `^8.1` (mínimo), sem manifesto e manifesto inválido; `language-channel`, `language-isolation` e `two-workspaces` aprovados |
| Desktop US2 | `poc`, `workbench`, `language-crash` e `language-server-request` aprovados |
| Desktop US3 | `terminal-comparison` com perfis Fish e Bash aprovado |
| Desktop US4 | Altura do terminal e sessão v1 aprovados |
| Desktop US5 e demais | `launch`, `windows`, `git-sync`, `git-history` e `git-file-comparison` aprovados. `security`: 2 de 3 no D-Bus privado, sem Secret Service; 3 de 3 na sessão real |
| `npm audit --json`, sem correções | 0 vulnerabilidades em 621 dependências. `package-lock.json` e `Cargo.lock` não mudaram nesta rodada |
| `cargo-audit 0.23.0 --no-fetch`, base local de 17/12 | 0 vulnerabilidades em 486 dependências. Aviso informativo `chrono 0.4.45` sem manutenção (RUSTSEC-2026-0543), já conhecido |

### US1 · Abertura e pasta atual

A CLI abriu `.` dentro da demonstração sem perguntar a versão: PHP 8.2 (plataforma) com a fixture PHP 8.2, PHP 8.4 · Laravel 11 (plataforma) e PHP 8.1 (mínimo) para `^8.1`. Sem manifesto e com manifesto inválido, o rodapé mostrou o motivo. **Depois** manteve a edição de `src/demo.php`, e a escolha posterior de PHP 8.2 (manual) preservou o buffer. Fechar e reabrir pelo portal gerou outro sufixo e voltou sem confiança. Duas pastas `repo` em locais diferentes aparecem como `repo · <sufixo>` distintos. Com diagnóstico ativo em `src/broken.php`, trocar para PHP 8.3 removeu o contador antigo, manteve o arquivo aberto e reconectou a análise com novo diagnóstico. Links, plataforma divergente, limite de 256 KiB, cancelamento, posse da janela e geração obsoleta estão nas regressões Rust.

### US2 · Menus, versão e atalhos

`workbench.spec.ts` mostrou que Ctrl+P deixava de funcionar quando o foco voltava ao botão do menu depois de um comando, por exemplo **Fechar projeto** recusado por abas alteradas. Os atalhos agora ficam bloqueados só dentro de um menu aberto (`role="menu"`), com regressão em `command-registry.spec.ts`. A colagem real pela WebView passou em `poc.spec.ts`. O IME real não foi exercitado; a composição é coberta por Vitest.

### US3 · Terminal da conta e abas

Com Fish na conta e `SHELL=/bin/bash` herdado, a aba mostrou `fish (conta)` e a PTY executou `/usr/bin/fish`. Com a conta simulada em Bash e `SHELL=/usr/bin/fish`, mostrou `bash (conta)` e executou `/usr/bin/bash`. Nos dois perfis, `cd src` renomeou só a segunda aba, o apelido "Testes" prevaleceu, × fechou a aba inativa e depois a última, e revogar a confiança encerrou o shell conferido por PID e instante de início. A alternativa `/bin/sh` com confirmação e o limite de quatro sessões estão nas regressões Rust e Vitest, sem demonstração desktop.

### US4 · Altura do terminal

| Janela | Painel / corpo central | Razão |
| --- | --- | --- |
| 900 × 600, End e arraste | 473 / 525,06 px | 0,901 |
| Reaberta em 900 × 420 | 311 / 345,05 px | 0,901 |

O valor ARIA acompanhou a altura. A PTY informou 9 linhas, iguais às desenhadas pelo xterm. Home reduziu o painel para até 120 px e o editor voltou a abrir arquivos. A sessão v1 restaurou divisores e abas e esqueceu a sessão sob pedido. A janela maximizada não foi medida.

### US5 · Marca

`launch.spec.ts` confirmou a harpia carregada com nome acessível ArP nas boas-vindas (58 px) e em Sobre (52 px), a versão igual à de `src-tauri/tauri.conf.json` e o foco devolvido ao botão Sobre após Esc. Detalhes do lançador em [003-marca.md](003-marca.md).

### Abertura antes e depois

Mesmo método da referência, do pedido de sessão WebDriver ao primeiro `[data-path="src"]`, com rede isolada e fixture PHP 8.2. A base 002 foi recompilada do commit `bdc7a77` em worktree descartável. O SHA-256 resultante (`8d3a7ae8…`) difere do registrado acima, pois o build não é reprodutível bit a bit. Foram nove amostras intercaladas por versão.

| Versão | Mediana total | Faixa total | Mediana após a sessão | Faixa após a sessão |
| --- | --- | --- | --- | --- |
| 002 | 878 ms | 590–1688 ms | 392 ms | 251–633 ms |
| 003 | 869 ms | 705–1635 ms | 458 ms | 379–523 ms |

As faixas se sobrepõem. Após a sessão, a mediana subiu cerca de 66 ms, o que inclui a leitura do Composer. Os números incluem custos da automação e não substituem a medição de memória da [especificação de desempenho](../PERFORMANCE.md).

### Pendências resolvidas na entrega

- **Branches após recarga com falha.** `git-file-comparison.spec.ts` falhava em cerca de um terço das execuções. Um rastro temporário das requisições mostrou a sequência: a troca para `feature-preview` concluía, e a recarga automática das branches falhava com "O repositório Git mudou durante a comparação", porque o `git status` externo do próprio teste regravava `.git/index` durante a cópia do snapshot. O painel mantinha a lista antiga, com `main (atual)`, e o token que o backend já tinha invalidado. A prévia seguinte recebia "A autorização do workspace mudou". Agora `GitBranchComparison.vue` descarta lista, token e comparação ao iniciar a recarga e desabilita as ações sem sessão válida. A regressão nova em `tests/unit/git-branches.spec.ts` falha no componente anterior. O teste desktop espera a lista mostrar `feature-preview (atual)` antes de chamar o Git externo. Com o rastro removido, a suíte passou 10 vezes seguidas. O backend não mudou, e a recusa de snapshot alterado continua como antes.
- **Cofre de credenciais.** Com autorização do proprietário, `security.spec.ts` rodou na sessão D-Bus real com o Secret Service do GNOME: 3 de 3 casos aprovados. O item fictício "ArP PoC credential probe" foi criado, lido e removido. Antes e depois de cada execução, nas duas releases, nenhum item com esse rótulo existia no chaveiro.

### Limitações e falhas observadas

- `workbench.spec.ts` falhou 1 vez em 11 ao abrir **Editar** logo após salvar, sem reprodução nas 10 seguintes. `tests/desktop/menu.ts` agora registra o foco e o menu quando um item não aparece.
- O WebKitWebDriver descarta teclas idênticas enviadas sem intervalo no xterm (`stty` virou `sty`). Com 80 ms entre teclas, `echo xxyy` chegou completo. Os testes usam teclas espaçadas quando há letras repetidas.
- O `getText` do WebKitWebDriver omite texto de spans com `overflow: hidden` no rodapé. Os testes leem `innerText`.
