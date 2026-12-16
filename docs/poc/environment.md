# Inventário do Fedora para a PoC

Coleta em `2026-12-01T22:12:13+00:00`.
Identificador da coleta `6363aecac3a38f810f2e26690b02764491bd1118538d49a4815f8136699b8075`.

Recrie este relatório com `python3 scripts/poc/inventory.py --output docs/poc/environment.json`.
Os campos de referência são [EnvironmentSnapshot.fingerprint e EnvironmentSnapshot.versions](../../specs/001-poc-fedora/data-model.md#environmentsnapshot).

## Ambiente

- Fedora Linux 45 (Workstation Edition).
- `architecture` · x86_64
- `kernel` · 7.3.6-300.fc45.x86_64
- `cpu` · 13th Gen Intel(R) Core(TM) i7-1355U
- `logical_cpus` · 12
- `memory_total` · 32527136 kB
- Sinais de sessão presentes · DISPLAY, WAYLAND_DISPLAY, DBUS_SESSION_BUS_ADDRESS, XDG_RUNTIME_DIR. A abertura de uma janela fica para a validação gráfica.

## Ferramentas verificadas

| Ferramenta           | Estado da consulta                                                 | Versão ou detalhe                                                                                                                                                                                        | Caminho                                                                                                     |
| -------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| python3              | presente                                                           | Python 3.15.2                                                                                                                                                                                            | /usr/bin/python3                                                                                            |
| rustc                | presente                                                           | rustc 1.100.0 (0ef1bc386 2026-11-09) (Fedora 1.100.0-1.fc45)                                                                                                                                             | /usr/bin/rustc                                                                                              |
| cargo                | presente                                                           | cargo 1.100.0 (3acc79c0c 2026-11-05) (Fedora 1.100.0-1.fc45)                                                                                                                                             | /usr/bin/cargo                                                                                              |
| rustfmt              | presente                                                           | rustfmt 1.11.0                                                                                                                                                                                           | /usr/bin/rustfmt                                                                                            |
| cargo-clippy         | presente                                                           | clippy 0.1.100                                                                                                                                                                                           | /usr/bin/cargo-clippy                                                                                       |
| gcc                  | presente                                                           | gcc (GCC) 16.2.1 20261029 (Red Hat 16.2.1-3)                                                                                                                                                             | /usr/bin/gcc                                                                                                |
| g++                  | presente                                                           | g++ (GCC) 16.2.1 20261029 (Red Hat 16.2.1-3)                                                                                                                                                             | /usr/bin/g++                                                                                                |
| make                 | presente                                                           | GNU Make 4.4.1                                                                                                                                                                                           | /usr/bin/make                                                                                               |
| node                 | presente                                                           | v24.22.3                                                                                                                                                                                                 | /usr/bin/node                                                                                               |
| npm                  | presente                                                           | 11.8.0                                                                                                                                                                                                   | /usr/local/bin/npm                                                                                          |
| php                  | presente                                                           | PHP 8.4.1 (cli) (built: Nov 21 2024 08:58:25) (NTS)                                                                                                                                                      | $HOME/.config/herd-lite/bin/php                                                                  |
| composer             | presente                                                           | Composer version 2.8.12 2025-09-19 13:41:59                                                                                                                                                              | $HOME/.config/herd-lite/bin/composer                                                             |
| git                  | presente                                                           | git version 2.56.1                                                                                                                                                                                       | /usr/bin/git                                                                                                |
| rg                   | presente                                                           | ripgrep 15.2.0 (rev e89fff89ac)                                                                                                                                                                          | $HOME/.codex/packages/app-server-daemon/releases/0.172.0-x86_64-unknown-linux-musl/codex-path/rg |
| curl                 | presente                                                           | curl 8.21.0 (x86_64-redhat-linux-gnu) libcurl/8.21.0 OpenSSL/4.0.3 zlib/1.3.1.zlib-ng brotli/1.2.1 zstd/1.6.0 libidn2/2.3.8 libpsl/0.23.1 libssh/0.12.2/openssl/zlib nghttp2/1.69.0 ngtcp2/1.22.1 nghttp | /usr/bin/curl                                                                                               |
| wget                 | presente                                                           | GNU Wget2 2.3.0 - multithreaded metalink/file/website downloader                                                                                                                                         | /usr/bin/wget                                                                                               |
| file                 | presente                                                           | file-5.48                                                                                                                                                                                                | /usr/bin/file                                                                                               |
| phpactor             | ausente no inventário inicial; T023 instalado em diretório isolado | 2026.11.22.0; SHA-256 verificado                                                                                                                                                                         | `$HOME/.local/share/arp/tools/phpactor/2026.11.22.0/phpactor.phar`                                          |
| zenity               | presente                                                           | 4.2.2                                                                                                                                                                                                    | /usr/bin/zenity                                                                                             |
| tauri-driver         | presente                                                           | 2.2.0                                                                                                                                                                                                    | $HOME/dev/ArP/src-tauri/target/poc-tools/bin/tauri-driver                                        |
| PhpStorm             | presente                                                           | 2026.3.0.1 (build 263.7307.352)                                                                                                                                                                          | /opt/PhpStorm-253.30387.85/bin/phpstorm                                                                     |
| WebKitGTK pkg-config | presente                                                           | 2.54.3                                                                                                                                                                                                   | /usr/bin/pkg-config                                                                                         |
| PHP extensions       | presente                                                           | mbstring=on posix=on tokenizer=on                                                                                                                                                                        | $HOME/.config/herd-lite/bin/php                                                                  |
| WebKitWebDriver      | presente                                                           | webkitgtk6.0-2.54.3-2.fc45.x86_64                                                                                                                                                                        | /usr/bin/WebKitWebDriver                                                                                    |

## Pacotes e arquivos

| Pacote RPM                 | Estado ou versão                                  |
| -------------------------- | ------------------------------------------------- |
| rust                       | rust-1.100.0-1.fc45.x86_64                        |
| cargo                      | cargo-1.100.0-1.fc45.x86_64                       |
| rustfmt                    | rustfmt-1.100.0-1.fc45.x86_64                     |
| clippy                     | clippy-1.100.0-1.fc45.x86_64                      |
| gcc                        | gcc-16.2.1-3.fc45.x86_64                          |
| gcc-c++                    | gcc-c++-16.2.1-3.fc45.x86_64                      |
| make                       | make-4.4.1-13.fc45.x86_64                         |
| webkit2gtk4.1-devel        | webkit2gtk4.1-devel-2.54.3-2.fc45.x86_64          |
| openssl-devel              | openssl-devel-4.0.3-1.fc45.x86_64                 |
| libappindicator-gtk3-devel | libappindicator-gtk3-devel-12.10.1-11.fc45.x86_64 |
| librsvg2-devel             | librsvg2-devel-2.63.4-1.fc45.x86_64               |
| libxdo-devel               | libxdo-devel-4.20260303.1-1.fc45.x86_64           |
| webkit2gtk4.1              | webkit2gtk4.1-2.54.3-2.fc45.x86_64                |
| zenity                     | zenity-4.2.2-5.fc45.x86_64                        |
| xdg-desktop-portal         | xdg-desktop-portal-1.22.1-2.fc45.x86_64           |
| xdg-desktop-portal-gnome   | xdg-desktop-portal-gnome-51.0-2.fc45.x86_64       |

- `fixtures/manifest.json` · e531c115f6a2208b082a7978315f117fc701168f5f533ecd56822a9d967ebab2.
- `package-lock.json` · 029639e1e91d43b598dea45c60c0287152807f2064841e9cf075cae8c6af135b.
- `src-tauri/Cargo.lock` · ee2f32bf9b7fe3bfb08457383ba99db0bfb8aaf28292f085503a248961415ac9.

Versões fixadas da PoC em [package.json](../../package.json), [Cargo.toml](../../src-tauri/Cargo.toml) e nos lockfiles acima.

## Proposta para a T002

Todos os pacotes Fedora de compilação e desenvolvimento listados estão presentes.

- Configuração do teste desktop no [guia da PoC](../../specs/001-poc-fedora/quickstart.md#2-verificações-automatizadas). [Automação desktop do Tauri](https://v2.tauri.app/develop/tests/webdriver/manual-setup/)
- A verificação do PHAR oficial e os resultados da T023 estão em [evidence/us2.md](evidence/us2.md). [Release Phpactor 2026.11.22.0](https://github.com/phpactor/phpactor/releases/tag/2026.11.22.0)

Esta coleta verifica presença e versões. Consulte a [revisão da instalação](install-review.md) para as verificações da preparação.
