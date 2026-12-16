# Revisão da instalação no Fedora

## Ferramenta local de auditoria — 2026-12-07

O proprietário autorizou a instalação proposta de `cargo-audit 0.23.0` nesta conversa.
O comando abaixo concluiu com exit 0, e a consulta ao executável confirmou `cargo-audit 0.23.0`:

```bash
cargo install --locked --no-default-features \
  --root $HOME/dev/ArP/src-tauri/target/poc-tools \
  --version '=0.23.0' cargo-audit
src-tauri/target/poc-tools/bin/cargo-audit --version
```

Licença Apache-2.0/MIT, Rust mínimo 1.88 compatível com o compilador local. A instalação usou
o lockfile publicado pela ferramenta e registrou warning de `pin-project-lite 0.2.17` yanked
nesse lockfile. Esse aviso é separado dos resultados do lockfile do ArP; a compilação concluiu.
O binário fica no diretório de ferramentas da PoC, chamado por caminho explícito, sem alterar
o PATH do usuário. A base RustSec foi baixada em `src-tauri/target/poc-tools/advisory-db`.
Os achados e correções do projeto estão em [quality.md](evidence/quality.md).

Em 2026-12-01, o DNF resolveu os 11 pacotes diretos da [proposta](environment.md#proposta-para-a-t002)
usando os repositórios oficiais `fedora` e `updates`. A simulação usou `--assumeno` e
encerrou após exibir a transação, sem instalar pacotes.

| Mudança prevista                                | Resultado da simulação |
| ----------------------------------------------- | ---------------------- |
| Instalações, incluindo dependências             | 97 pacotes             |
| Atualizações e respectivas versões substituídas | 20 pacotes             |
| Download                                        | 233 MiB                |
| Espaço adicional                                | 660 MiB                |

As atualizações incluíam WebKitGTK, JavaScriptCoreGTK, SQLite e componentes do systemd.
Os números podem mudar quando os metadados do Fedora ou os pacotes locais mudarem.

O DNF também avisou que a instalação invalidaria uma **transação offline pendente**,
iniciada por `dnf5daemon-server`. A consulta específica com `dnf offline status`
exigiu privilégios de administrador. A T002 deve aguardar o proprietário tratar a
transação pendente pelo fluxo normal de atualização do Fedora. Depois, simular de novo
e obter autorização para a instalação conforme a T001.

## Nova simulação em 2026-12-01, às 14h39 (UTC−03)

A mesma simulação resolveu os 11 pacotes diretos e previu 97 instalações no total,
176 MiB de download e 663 MiB adicionais em disco, sem atualizar pacotes já instalados.
O DNF continuou a avisar que a instalação invalidaria a transação offline de
`dnf5daemon-server`. O estado local dessa transação era `download-complete`.
A simulação encerrou com a recusa prevista por `--assumeno`. A consulta RPM confirmou
que os 11 pacotes diretos continuam ausentes.

O próximo passo é o proprietário consultar `sudo dnf offline status` e tratar a
transação pelo fluxo normal do Fedora. Com a pendência resolvida, conferir novamente a
simulação e obter a autorização de instalação prevista na T001.

## Verificação após a resolução da transação offline

O diretório da transação offline ficou vazio. A simulação de instalação voltou a
prever 97 pacotes novos, 176 MiB de download e 663 MiB adicionais em disco, sem
atualizar pacotes existentes e sem o aviso de invalidação. Os 11 pacotes diretos
continuavam ausentes na consulta RPM. A instalação requer acesso de administrador.

## Instalação concluída

Em 2026-12-01, o proprietário autorizou a instalação e autenticou na janela do Fedora.
A transação DNF 80 concluiu com status `Ok` e registrou 97 instalações pelos repositórios
`fedora` e `updates`. A consulta RPM confirmou os 11 pacotes diretos. `rustc` e `cargo`
informaram a versão 1.100.0, e `pkg-config` detectou WebKitGTK 4.1 na versão 2.54.3.

```bash
pkexec --disable-internal-agent /usr/bin/dnf --repo=fedora --repo=updates install \
  rust cargo rustfmt clippy gcc gcc-c++ webkit2gtk4.1-devel openssl-devel \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel
```

## Validação da estrutura inicial

- Tauri e Tauri CLI 2.13.0, `tauri-build` 2.8.0, Vue 3.5.46, Pinia 3.0.4,
  TypeScript 5.9.3 e Vite 8.4.0. As versões diretas e os checksums foram conferidos
  nos dois lockfiles. O [inventário](environment.md) registra os hashes dos arquivos.
- `npm run tauri -- build --no-bundle` compilou o frontend em TypeScript strict e gerou
  `src-tauri/target/release/arp-poc`. `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
  passou. O Vite serviu o HTML e o componente Vue em `127.0.0.1:1420`.
- A reinstalação do frontend com `npm ci --offline --ignore-scripts --no-audit --no-fund`
  e o build com `npm run tauri -- build --no-bundle -- --locked --offline` passaram com o cache local.
- Em XWayland, o binário exibiu o título e o conteúdo Vue e fechou com código 0. Em Wayland
  nativo, o rastreamento confirmou o título da janela e o envio de um buffer ao compositor.
- Os cenários funcionais da PoC seguem para as tarefas correspondentes.

## Verificações de qualidade da T003

- `tauri-driver` 2.2.0 foi instalado com `cargo install --locked` no diretório de build do
  projeto. O SHA-256 do crate coincide com o índice crates.io
  (`e30cb8c0fed79ad2b125538070ab988296d72dfb67db7acfb2c53a020b26ad31`). O driver
  nativo usado no teste veio do RPM `webkitgtk6.0-2.54.3-2.fc45.x86_64`.
- `npm ci --ignore-scripts --no-audit --no-fund`, `npm run typecheck`, `npm run lint`,
  `npm run format:check` e `cargo fmt --check` passaram. O Vitest executou um teste
  unitário com Vue Test Utils. O WebdriverIO
  executou um teste de renderização no WebKitGTK com `CARGO_NET_OFFLINE=true npm run test:desktop`.
- Após o teste desktop, as portas estavam livres, os drivers e o binário haviam encerrado e o
  perfil temporário foi removido. Com a porta nativa ocupada, o teste retornou erro e preservou
  o serviço que já escutava nela.
- A auditoria inicial do npm apontou dependências transitivas vulneráveis nas ferramentas de
  teste. O lockfile final fixa `glob` 14.0.7 e `minimatch` 11.0.10 por meio dos overrides das
  versões afetadas. `npm audit` retornou zero vulnerabilidades. O npm sinalizou a descontinuação
  de `whatwg-encoding`, uma dependência transitiva do WebdriverIO.
- A auditoria Cargo e os cenários funcionais seguem previstos nas tarefas correspondentes.

## Seletor nativo da T011

- A versão GTK padrão do plugin `tauri-plugin-dialog` não resolve no grafo Cargo atual porque
  tenta ligar `gtk-sys` 0.18 ao mesmo `gtk-3` já ligado por `gtk-sys` 0.19. A Tauri 2.13.0 usa
  `gtk` 0.19.
- A configuração aprovada usa `tauri-plugin-dialog` 2.8.4 com `default-features = false` e
  `xdg-portal`. O backend `xdg-desktop-portal` 1.22.1 e `xdg-desktop-portal-gnome` 51.0
  já estavam instalados.
- A simulação DNF previu somente `zenity` 4.2.2-5.fc45, um pacote Fedora, 3 MiB de download,
  5 MiB adicionais em disco e nenhuma remoção. O proprietário já havia autorizado os pacotes
  de suporte da PoC. A instalação concluiu pelo repositório oficial `fedora` em 2026-12-01.
- O inventário agora registra as versões de Zenity e Portal. A validação WebDriver cobriu a
  abertura e fechamento da segunda janela; a seleção/cancelamento do diálogo nativo continua
  para a verificação gráfica interativa de T018.

## Leitura, gravação e editor — T015/T016

- `file_read` e `file_save` são comandos Rust próprios e tipados nas capabilities `main` e
  `workspace-*`; não há permissão filesystem genérica. Testes cobrem UTF-8, BOM, EOL uniforme,
  conflito detectável, modo somente leitura e limites.
- Monaco Editor `0.58.0` é carregado sob demanda por ESM. Workers de editor, JSON, HTML e CSS
  são empacotados no diretório local; não há CDN. O chunk inicial JS mede 98,68 kB minificado e
  o chunk Monaco 2.834,62 kB (730,66 kB gzip). O aviso do Vite para chunk >500 kB continua
  visível; não foi declarado benchmark de memória.
- Build Vite, 13 testes frontend, typecheck, lint, Prettier e dois testes desktop passaram.
  O WebDriver ainda não seleciona fixture pelo portal nem abre Monaco em uma sessão gráfica;
  essa verificação, junto com clipboard/IME/atalhos, fica para T018.

## Recuperação local — T017

- Snapshots ficam em `app_data_dir/editor-recovery`, em texto claro na conta local, com diretório
  `0700`, arquivos `0600`, hash de raiz/dispositivo/inode e caminho relativo, debounce de 1 s e
  limites de 16 MiB por buffer e 64 MiB totais. A ADR 004 foi aprovada pelo proprietário.
- `cargo test` passou com 34 testes Rust; Vitest passou com 14 testes e 1 `todo` gráfico.
  `npm run typecheck` e `npm run build` passaram. O aviso de chunk grande do Monaco permanece.
- A verificação gráfica da recuperação, clipboard, IME, atalhos e buffers grandes segue pendente
  na T018.
- A tentativa real via `CARGO_NET_OFFLINE=true npm run test:desktop` passou em 2 specs: renderização
  da janela principal e criação/fechamento da janela secundária. O ciclo de arquivo ainda depende
  de interação com o seletor de diretório nativo.

## Dependências e matriz PHP/Laravel — T019

- Criados 20 projetos Composer sem scripts/plugins, com `config.platform.php`, PSR-4 e fontes de
  consulta. Os 12 alvos PHP não adicionam bibliotecas; os oito alvos Laravel fixam somente
  `laravel/framework` em patch exato. `composer.lock` e SHA-256 estão vinculados por alvo no
  manifesto; 80 casos obrigatórios e 32 exploratórios mantêm suas expectativas/posições separadas.
- Composer 2.8.12/PHP 8.4.1: 20 atualizações `--no-install`, 20 validações e 20 downloads de cache
  concluídos. As auditorias foram executadas sem ignorar política: linhas Laravel 6–11 têm
  advisories e alguns pacotes abandonados; 12/13 não reportaram advisories. Veja a evidência JSON
  completa em `docs/poc/evidence/composer-audit.json`.
- `COMPOSER_DISABLE_NETWORK=1` foi usado para instalar em temporários as oito árvores Laravel a
  partir do cache preparado em `/tmp/arp-poc-composer.Butt4tjX`. Todas passaram; nenhum `vendor/`
  foi adicionado às fixtures. `php -l` passou em 104 fontes com o PHP host 8.4.1, não nos runtimes
  alvo. O template intencionalmente inválido acusou parêntese não fechado.
- Nenhum runtime PHP foi instalado, nenhum Artisan/stub foi executado e nenhuma compatibilidade
  LSP foi inferida. Isso fica para T020–T023.

## Serviço de linguagem — T021

- Phpactor é configurado em diretório de ferramentas isolado e versionado; `ARP_PHP_ACTOR` e
  `ARP_PHP_RUNTIME` permitem escolher o PHAR e o interpretador sem alterar `PATH` global ou
  `composer.json` de projetos. Phpactor exige PHP 8.2+; Composer platform e `php.version` do LSP
  continuam independentes do PHP executável.
- Na implementação T021, os testes usavam um servidor LSP falso e ainda não baixavam nem executavam
  o artefato real. Nenhum resultado do mock conta como compatibilidade PHP; o resultado posterior
  contra o release real está registrado abaixo.

## Resultado real do Phpactor — T023

- O PHAR 2026.11.22.0 foi obtido da release oficial e seu SHA-256 foi verificado contra o digest
  publicado antes da instalação em `$XDG_DATA_HOME/arp/tools/phpactor/2026.11.22.0/`.
- A matriz executou 112 casos com o LSP real e Composer offline nas cópias temporárias. A primeira
  rodada teve falsos negativos de completion por indexação ainda em andamento. Após janelas de
  readiness de até 20 s, passaram 88 casos, incluindo os 80 required; 24 exploratórios falharam.
  Expected/actual e confirmação por alvo estão em [evidence/us2.md](evidence/us2.md).
- T023 concluída; a decisão de continuação foi registrada em [decision.md](decision.md).
