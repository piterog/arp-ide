# Guia de validação da PoC

**Estado**: a estrutura inicial disponibiliza os comandos de desenvolvimento e compilação do Tauri,
as verificações de qualidade e os testes de abertura da janela. Os cenários funcionais dependem
das tarefas correspondentes.
Escopo: Fedora 45, fixtures e remoto Git local; nenhum projeto profissional ou provedor IA real.

## 1. Preparação

Conferir [inventário e fontes](research.md), obter autorização para instalar os pré-requisitos
ausentes e registrar os comandos concretos antes de executar. A lista inicial a conferir inclui
Rust/Cargo, compilador C/C++, WebKitGTK 4.1 de desenvolvimento, OpenSSL e bibliotecas GTK/SVG/X11
da documentação Tauri. Não executar instalador remoto por pipe nem alterar PHP padrão do usuário.

Na T019, preparar os projetos da matriz com versões e lockfiles fixados. Na T021, obter os
artefatos oficiais do analisador, verificar sua integridade e revisar licenças. PHP 8.4.1 local
é candidato ao runtime do Phpactor. O PHP-alvo de cada projeto consta no manifesto.
Confirmar o launcher PhpStorm já observado e sua versão, sem presumir que está em PATH.

Na raiz do projeto, execute o script de inventário da T001:

```bash
python3 scripts/poc/inventory.py --output docs/poc/environment.json
```

O inventário cria também o [relatório Markdown](../../docs/poc/environment.md) e a proposta de
instalação. Confira a [revisão da transação DNF](../../docs/poc/install-review.md) antes da T002.
O seletor nativo de diretórios da T011 usa o plugin Tauri Dialog pela API Rust e o portal XDG.
No Fedora, confirme `zenity`, `xdg-desktop-portal` e o backend GNOME do portal no inventário.
Não habilite a capability JavaScript do plugin Dialog; os caminhos selecionados seguem direto
ao registro Rust, que valida a raiz do workspace.
Com os pré-requisitos instalados, `npm ci` restaura as dependências do frontend a partir do lockfile.
Para compilar a estrutura inicial, use `npm run tauri -- build --no-bundle`.
Presença de DISPLAY/Wayland não comprova acesso;
validar abertura da janela na sessão real. Use os 20 alvos declarados no
[manifesto](../../fixtures/manifest.json) e siga a [preparação do Composer e do cache offline](../../fixtures/README.md).

## 2. Verificações automatizadas

Para o teste desktop, instale o driver fixado no diretório de build do projeto. Use uma sessão
gráfica do Fedora com `WebKitWebDriver` no `PATH`. [Configuração oficial do WebDriver Tauri](https://v2.tauri.app/develop/tests/webdriver/manual-setup/)

```bash
cargo install --locked --root src-tauri/target/poc-tools --version '=2.2.0' tauri-driver
```

A auditoria Rust usa `cargo-audit 0.23.0` no mesmo diretório local. A instalação foi autorizada
pelo proprietário nesta máquina; em outro ambiente, aplicar a autorização de pré-requisitos
da seção 1 antes de instalar:

```bash
cargo install --locked --no-default-features --root src-tauri/target/poc-tools \
  --version '=0.23.0' cargo-audit
```

Falhas das verificações interrompem a aprovação e são registradas com código de saída.

```bash
npm run typecheck
npm run lint
npm run format:check
npm run test:unit
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm audit
src-tauri/target/poc-tools/bin/cargo-audit audit \
  --db src-tauri/target/poc-tools/advisory-db --file src-tauri/Cargo.lock
npm run test:desktop
```

`npm run test:desktop` compila o binário de release a partir do lockfile e inicia os drivers em
`127.0.0.1:4444` e `127.0.0.1:4445`, com perfil temporário. Se o driver falhar, registrar os
cenários não executados e validar manualmente o que for possível. As auditorias npm e Cargo
integram a validação final da T049.

Para investigar atalhos sem selecionar uma pasta a cada tentativa, há um teste de Monaco em
navegador WebKit comum, usando IPC de arquivos simulado e sem privilégios nativos:

```bash
npx wdio run tests/browser/wdio.conf.ts
```

Requer o `WebKitWebDriver` já instalado e `/usr/libexec/webkit2gtk-4.1/MiniBrowser` conferido
neste Fedora. O teste inicia Vite somente em `127.0.0.1:1421` e o driver em `127.0.0.1:4446`,
com perfil temporário. Não comprova save no disco, teclado físico, IME ou comportamento do
release Tauri. Ver [investigação e limites](../../docs/poc/evidence/editor-shortcuts.md).

Para reproduzir a falha de posicionamento causada pela política de estilos e comparar a
variante proposta, compilar a fixture separada e executar os dois casos:

```bash
npx vite build --config tests/browser/vite.config.ts
ARP_BROWSER_LAYOUT=1 npx wdio run tests/browser/wdio.conf.ts
```

O build da fixture fica em `src-tauri/target/browser-fixture`; não altera `dist` ou a
configuração nativa. O primeiro caso confirma o defeito esperado na política restrita;
o segundo verifica a variante CSS e o bloqueio de script inline. Ambos usam clipboard/IPC
simulados. Resultados e imagens em [editor-layout.md](../../docs/poc/evidence/editor-layout.md).
A alteração de segurança do Tauri depende da [ADR 005](../../docs/decisions/005-monaco-inline-styles.md).

## 3. Cenários interativos

```bash
npm run tauri -- dev
```

Executar US1: edição, Unicode/IME, clipboard, atalhos, diff, conflito externo e crash recovery.
Executar US2: quatro recursos básicos por linha da matriz, mais os casos exploratórios Laravel.
Executar US4: entradas inválidas, janelas isoladas, sentinelas, symlinks/corridas e cofre fictício.
Executar US3: PTY/resize, busca/exclusões e Git local; forçar erro e sucesso parcial.
Executar US5: preview staged, exclusões, prompt confiável, geração mock, diff alterado e cancelamento.
Cada teste possui esperado, observado e evidência redigida, inclusive quando falha.

O smoke integrado pode ser preparado com `python3 scripts/poc/prepare-manual-demo.py`.
O script retorna caminhos de um repositório e remoto bare locais descartáveis, com sentinela
e segredo exclusivamente fictício. Após compilar o release atualizado e confirmar disponibilidade
para escolher a pasta no diálogo nativo, definir `ARP_DESKTOP_SESSION` para o `session.json`
retornado e executar:

```bash
ARP_DESKTOP_SESSION=/tmp/arp-poc-validation-EXEMPLO/session.json \
ARP_PHP_RUNTIME=/caminho/absoluto/php \
ARP_PHP_ACTOR=/caminho/absoluto/phpactor.phar \
  npx wdio run tests/desktop/wdio.conf.ts --spec tests/desktop/poc.spec.ts
```

Substituir os caminhos pelos efetivamente preparados. O teste aguarda até 120 s pela seleção
nativa e confere o sentinela antes de editar. Sem `ARP_DESKTOP_SESSION`, o caso fica ignorado
explicitamente no smoke padrão. O perfil XDG temporário pode ocultar o PHAR padrão e o ambiente
reduzido do subprocesso pode não conter o PHP local; as duas variáveis configuram as ferramentas
sem alterar o PHP do host. Cobertura e itens manuais restantes em
[desktop.md](../../docs/poc/evidence/desktop.md) e [us1.md](../../docs/poc/evidence/us1.md).

### Seleção simulada para execução autônoma

`scripts/poc/run-desktop-isolated.sh` inicia namespaces privados de rede e processos, um D-Bus
privado e um portal de seleção simulado
`scripts/poc/test-file-portal.py`. O portal aceita somente repositórios descartáveis em
`/tmp/arp-poc-validation-*/repo` ou `remote.git`. Com as variáveis de sessão e PHP configuradas:

```bash
bash scripts/poc/run-desktop-isolated.sh tests/desktop/two-workspaces.spec.ts \
  /tmp/arp-poc-validation-EXEMPLO1/repo /tmp/arp-poc-validation-EXEMPLO2/repo
```

Defina `ARP_WINDOW_SESSION_1`, `ARP_WINDOW_SESSION_2` e, para comparar diagnósticos,
`ARP_TEST_LANGUAGE_ISOLATION=1`. O portal simulado não comprova interação com o seletor
nativo; os testes anteriores com seleção humana continuam como essa evidência.

## 4. Build offline e medições

```bash
npm run tauri -- build --no-bundle
python3 scripts/poc/validate.py --matrix fixtures/manifest.json --output docs/poc/results.json
python3 scripts/poc/measure.py \
  --app src-tauri/target/release/arp-poc \
  --baseline /opt/PhpStorm-253.30387.85/bin/phpstorm \
  --matrix fixtures/manifest.json --target-id php-8.4 \
  --duration-seconds 30 --repetitions 3 --interactive \
  --scenario no-project-cold --scenario no-project-warm \
  --scenario project-cold --scenario project-warm --scenario idle \
  --scenario editing --scenario search --scenario two-windows --scenario closing \
  --output docs/poc/evidence/measurements.json
```

O binário privado da PoC é `src-tauri/target/release/arp-poc`.
O caminho do baseline deve ser confirmado no inventário antes de medir. O coletor recusa iniciar
um executável que já apareça como processo do mesmo usuário; use uma sessão de demonstração
separada. Ele usa perfis XDG temporários, recebe argumentos como argv sem shell e encerra apenas
o grupo que iniciou. Cenários interativos exigem TTY e `--interactive`; sem isso ficam `not_run`.
PSS/RSS e CPU são amostrados na árvore toda. Startup da interface fica nulo se `wmctrl` não
identificar uma janela do processo. Latências de autocomplete/pesquisa só entram por callback
instrumentado; sem adapter continuam `not_run`. Falta de acesso ou sinal nunca vira zero.

Aplicar o protocolo de três repetições de cada cenário e memória de toda a árvore conforme
[contrato de validação](contracts/validation.md). Testar workers/fonts locais e ausência de
dependência de rede no build, sem desligar a rede global. Não comparar modo dev com release.
Conferir zero processos de sessão residuais no prazo do contrato, com evidência antes/depois.

## 5. Revisão

`validate.py` retorna 0 somente se todos os casos required executados passaram e todos os casos
exploratory previstos foram avaliados/documentados; 1 se há falha required ou de segurança;
2 se há caso previsto não executado/impedimento. Falha exploratory documentada não vira sucesso
nem, sozinha, exige cobertura completa. Relatório incompleto pode ser entregue, com estado explícito.

Revisar `docs/poc/results.md` e `docs/poc/decision.md`, atualizar roadmap/changelog com resultados
reais e obter a decisão do proprietário de seguir ou revisar. Um dia sem PhpStorm é critério
do produto futuro, não exigência de completar a PoC. A fundação modular permanece bloqueada
até a decisão; não avançar com base somente na checklist de qualidade dos documentos.
