# Pesquisa — PoC do ArP no Fedora

**Data**: 2026-12-01
**Estado**: pesquisa concluída para o desenho da PoC; execução e compatibilidade ainda não validadas.
**Evidência**: consultas a fontes oficiais e inventário local somente leitura. Nenhuma instalação,
compilação ou validação funcional do ArP foi realizada.

## 1. Versão PHP do projeto e runtime das ferramentas

**Decisão**: preservar PHP 7.0+ para projetos e executar a ferramenta de análise separadamente,
com seu próprio PHP compatível. Não adicionar requisitos do analisador ao Composer do projeto.
**Justificativa**: o Phpactor documenta runtime PHP 8.2, enquanto `php.version` configura a
versão-alvo; a configuração não comprova precisão da análise em todas as versões.
**Alternativas**: elevar o mínimo do projeto para o runtime do analisador contraria a decisão
aprovada; executar toda ferramenta no PHP antigo do projeto não é necessário.

Fontes: [instalação Phpactor](https://phpactor.readthedocs.io/en/master/usage/standalone.html),
[configuração](https://phpactor.readthedocs.io/en/master/reference/configuration.html#php-version),
[manifesto da release 2026.11.22.0](https://raw.githubusercontent.com/phpactor/phpactor/2026.11.22.0/composer.json).
A release é candidata, não dependência já instalada ou validada.

Composer `config.platform.php` orienta resolução, mas não instala um intérprete nem comprova
execução no PHP-alvo. Composer moderno e a linha 2.2 LTS têm requisitos de runtime diferentes.
Separar análise de fonte, resolução de dependências e execução/lint em um intérprete real.
Fontes: [requisitos Composer](https://getcomposer.org/doc/00-intro.md#system-requirements),
[platform](https://getcomposer.org/doc/06-config.md#platform).

## 2. Faixas PHP e Laravel confirmadas

**Decisão**: PHP sem framework com Composer desde 7.0; Laravel desde 6, com combinações
compatíveis. Laravel 6 exige PHP pelo menos 7.2.5; não combiná-lo com PHP 7.0.
**Justificativa**: limites de produto são distintos dos requisitos do framework.
**Alternativa**: produto cartesiano de todas as versões produz combinações inválidas.
Fonte: [instalação Laravel 6](https://laravel.com/framework/docs/6.x/installation).

A documentação consultada lista Laravel 6/7 com famílias PHP 7.2–8.0, Laravel 8 com 7.3–8.1,
Laravel 9 com 8.0–8.2, Laravel 10 com 8.1–8.3, Laravel 11 com 8.2–8.4, Laravel 12 com 8.2–8.5 e
Laravel 13 com 8.3–8.5. Esses intervalos não substituem mínimos de patch e lockfiles.
Fontes: [Laravel 8](https://laravel.com/framework/docs/8.x/releases),
[Laravel 10](https://laravel.com/framework/docs/10.x/releases),
[Laravel 13](https://laravel.com/framework/docs/13.x/releases).

A página PHP consultada já identifica PHP 8.6 como estável. Isso não implica suporte atual do
analisador ou combinação Laravel 13 + PHP 8.6; testar separadamente.
Fontes: [versões PHP](https://www.php.net/supported-versions.php),
[ramos encerrados](https://www.php.net/eol.php).

**Matriz de análise definida para a PoC**: fontes PHP de cada família minor 7.0–7.4 e
8.0–8.6; Laravel 6/7/8 com PHP 7.4, Laravel 9 com 8.2, Laravel 10 com 8.3, Laravel 11 com 8.4,
Laravel 12/13 com 8.5. Todos são alvos de análise ainda não testados. Amostras não permitem
atribuir sucesso a versões intermediárias ausentes; registrar resultado por linha e recurso.
Não instalar nem executar runtimes antigos automaticamente.

## 3. Escopo da inteligência Laravel — opção A aprovada

Phpactor documenta completion, definição, referências e diagnósticos; isso não comprova
paridade com PhpStorm ou inferência de todas as construções dinâmicas Laravel.
Fontes: [suporte LSP](https://phpactor.readthedocs.io/en/master/lsp/support.html),
[stubs Laravel](https://phpactor.readthedocs.io/en/master/reference/stubs.html).

Os stubs podem melhorar métodos/propriedades mágicos; indexá-los indevidamente pode criar
ambiguidade nos destinos de definição. Laravel IDE Helper é uma dependência opcional, e gerar
artefatos por Artisan executa código da aplicação. Não adicioná-lo nem executá-lo sem decisão
de necessidade e autorização, sobretudo em projetos não confiáveis.
Fonte do autor: [Laravel IDE Helper](https://github.com/barryvdh/laravel-ide-helper).

**Decisão**: testar Eloquent/Facades com exemplos conhecidos, registrando resultados e limites
por versão. Cobertura completa não é condição de aprovação da PoC; classes e métodos PHP
convencionais continuam com aceite obrigatório. O proprietário escolheu explicitamente a opção A.
**Justificativa**: conhecer as limitações antes de investir em recursos específicos Laravel.
**Alternativas**: exigir cobertura completa já na PoC ou adiar todos os casos dinâmicos foram
apresentadas e não escolhidas. Não adicionar IDE Helper/stubs gerados nesta primeira rodada;
se a avaliação demonstrar necessidade, registrar alternativa antes de alterar dependências.

## 4. Tauri, editor e segurança

**Decisão**: manter a stack aprovada, com assets Monaco e workers locais no build, frontend
Vue/TS/Vite e operações privilegiadas Rust. A PoC deve conferir edição, diff, workers, IME,
Unicode e clipboard tanto no desenvolvimento como no build empacotado offline.
**Justificativa**: documentação descreve integração; compatibilidade Fedora 45/WebKitGTK só é
comprovada por execução. **Alternativas**: CDN ou novo editor não são necessários agora.
Fontes: [Tauri/Vite](https://v2.tauri.app/start/frontend/vite/),
[Monaco ESM](https://github.com/microsoft/monaco-editor/blob/main/docs/integrate-esm.md).
O servidor Vite de desenvolvimento não é um backend HTTP do produto instalado.

A CSP deve estar explicitamente configurada. Comandos próprios registrados no Tauri não ficam
restritos automaticamente pelas capabilities de plugins: definir o manifesto de comandos e
permissões por janela e validar workspace, sessão e caminhos no Rust. Channels podem transportar
streams; cancelamento e encerramento de filhos continuam responsabilidade do ArP.
Fontes: [CSP](https://v2.tauri.app/security/csp/),
[capabilities](https://v2.tauri.app/security/capabilities/),
[comandos/Channels](https://v2.tauri.app/develop/calling-rust/).

## 5. Ambiente, testes e portabilidade

**Decisão**: usar Fedora 45 como referência; conferir pré-requisitos antes de instalar e fixar
versões efetivamente resolvidas nos lockfiles. Manter cargo test, Vitest/Vue Test Utils e
validar tauri-driver com WebKitWebDriver antes de assumir disponibilidade de automação GUI.
**Justificativa**: os requisitos de build e o runtime desktop são distintos.
**Alternativa**: adicionar drivers/plugins extras antes de necessidade demonstrada amplia a PoC.
Fontes: [pré-requisitos Tauri](https://v2.tauri.app/start/prerequisites/),
[Vue](https://vuejs.org/guide/quick-start.html), [Vite](https://vite.dev/guide/),
[WebDriver](https://v2.tauri.app/develop/tests/webdriver/),
[setup manual](https://v2.tauri.app/develop/tests/webdriver/manual-setup/).

IME/clipboard/atalhos e desempenho devem ser avaliados na sessão gráfica real. Display virtual
serve para automação, sem substituir esse aceite. Workarounds gráficos só após falha observada.
Fontes: [CI](https://v2.tauri.app/develop/tests/webdriver/ci/),
[gráficos Linux](https://v2.tauri.app/develop/debug/linux-graphics/).

Compatibilidade com outras distribuições permanece objetivo futuro. Um build Fedora não
comprova suporte universal; glibc e WebKitGTK impõem restrições ao empacotamento.
Fonte: [AppImage](https://v2.tauri.app/distribute/appimage/).

## 6. Inventário local observado

Para o cofre da PoC, usar a crate `secret-service` com Tokio, dedicada à API Secret Service
Linux já prevista na stack. A documentação oficial da crate demonstra as operações de sessão,
criação, leitura e remoção; a versão 6.0.0 consultada é candidata até resolução/validação.
Alternativa: o agregador keyring 4 documenta modos que adicionam stores não necessários;
preferir o cliente específico evita dependências sem uso nesta PoC Fedora. Outras plataformas
continuam futuras. Fontes: [secret-service](https://docs.rs/secret-service/6.0.0/secret_service/),
[keyring](https://docs.rs/keyring/4.2.0/keyring/). Não executar exemplos com unwrap em produção.

Consultas: `/etc/os-release`, `/proc/cpuinfo`, `/proc/meminfo`, versões no PATH, `pkg-config`,
`rpm -q` e launchers desktop. Não foram lidos projetos profissionais nem credenciais.

| Item | Observado |
|---|---|
| Distribuição | Fedora 45 Workstation, x86_64 |
| CPU e memória | Intel Core i7-1355U, 12 CPUs lógicas; MemTotal 32527188 kB |
| Sessão | Variáveis DISPLAY, WAYLAND_DISPLAY, DBUS e XDG_RUNTIME_DIR presentes; acesso gráfico não testado |
| Node / npm | 24.18.0 / 11.8.0 |
| PHP / Composer | 8.4.1 / 2.8.12; PHP encontrado no Herd Lite |
| Git / ripgrep | 2.56.1 / 15.2.0 |
| Rust / Cargo | Não encontrados no PATH; pacotes RPM rust/cargo não instalados |
| WebKitGTK | Runtime webkit2gtk4.1 2.54.2 instalado; pacote -devel ausente e pkg-config sem webkit2gtk-4.1 |
| Outros pré-requisitos consultados | openssl-devel, gtk3-devel, librsvg2-devel, libxdo-devel, gcc-c++ e cmake ausentes; make instalado |
| PhpStorm | Launcher desktop encontrado para /opt/PhpStorm-253.30387.85/bin/phpstorm; não iniciado nem versão confirmada |

Essas observações são um inventário, não testes de aplicação ou medições de desempenho.
Phpactor não teve instalação/presença verificada. Antes da implementação, apresentar a lista
concreta de dependências necessárias e obter autorização para instalação.
