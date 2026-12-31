# Diagnóstico macOS ARM64 · 21/12/2026

**Estado remoto:** [execução #1](https://github.com/piterog/arp-ide/actions/runs/50814142216/job/156819646020), acionada pelo proprietário em `003-melhorias-piloto`, commit `3a71392`; `cargo check` falhou no alvo `aarch64-apple-darwin` com código 101, 67 erros e um aviso. O job durou 1 min 59 s, segundo a página do GitHub; o log compartilhado pelo proprietário fornece os erros. O job solicitou `macos-15` e chegou à compilação ARM64 após a verificação de arquitetura. A versão exata do macOS e as versões efetivas das ferramentas não constam no trecho recebido; não foram presumidas. Não houve teste de instalação.

## Resultado remoto informado

O job chegou ao `cargo check --locked --manifest-path src-tauri/Cargo.toml --target aarch64-apple-darwin` e compilou dependências até verificar `arp-poc`. As falhas incluem:

- Importações no IPC de explorador, sessão, configurações, confiança, Git, busca e IA, módulos condicionados a Linux em `services/mod.rs`.
- Dependências `secret_service`, `rustix` e `libc` indisponíveis na configuração do alvo macOS, usadas por credenciais e terminal.
- Ausência de `Workspace::directory_handle` no terminal para esse alvo e falha de inferência do `None` em linguagem. O compilador também registrou importação `Write` não utilizada em `paths.rs`.

Os 67 erros incluem várias ocorrências das mesmas causas; o log não prova que corrigir essas importações, por si só, torne o aplicativo funcional. A checagem de segurança de arquivos retorna indisponibilidade fora do Linux, e serviços dependem de `/proc`, `openat2` e isolamento Git específico. O job não valida interface, segurança nem instalação.

## Verificação local

- `npm run build`: exit 0 no Fedora, Node 24.22.3; `vue-tsc` e Vite passaram. Vite avisou sobre chunks superiores a 500 kB. Não executa compilação para macOS.
- `npx prettier --check .github/workflows/macos-diagnostic.yml`: exit 0.
- Leitura do YAML com PyYAML `BaseLoader` e checagem local de evento manual, permissão de leitura, runner, prazo, falha não mascarada, checkout sem credenciais persistidas, alvo Rust e ausência de upload/release: exit 0. Não equivale a `actionlint` nem à execução no GitHub.
- Tags oficiais `actions/checkout` e `actions/setup-node` v6 foram consultadas por `git ls-remote`; os SHAs retornados estão fixados no workflow local. O trecho remoto recebido não inclui o log das etapas anteriores ao `cargo check`.

## Análise estática

Serviços explorador, Git, busca, sessão, configurações, confiança e IA têm condicionais Linux, mas são importados pelo IPC. `credentials.rs` importa Secret Service e `terminal.rs` usa `rustix`, dependências declaradas apenas para Linux. A resolução segura de caminhos retorna indisponibilidade fora do Linux. Há uso de `/proc`, `openat2` e Landlock. As importações e dependências foram confirmadas no trecho remoto; a análise de execução e isolamento continua pendente.

## Inventário consolidado · 22/12/2026

| Capacidade | Fedora | macOS ARM64 |
| --- | --- | --- |
| Aplicação completa | Base local validada conforme evidências anteriores; esta atualização não repetiu os testes desktop. | `cargo check` falhou na execução inicial com 67 erros; não há build completo validado. |
| Arquivos | Serviço usa `openat2`, descritores e as condições da ADR 003. | Prova independente de descritores passou; movimentação de diretório e hardlinks revelaram limites ainda sem solução aceita. [008](008-macos-descritores.md) |
| Git | Implementação disponível no escopo das ADRs Git. | XPC experimental e Git reduzido leram bundle sintético; HTTPS, SSH e repositórios reais não foram validados. [009](009-macos-xpc.md) · [011](011-macos-git-empacotado.md) |
| Terminal, PHP, cofre e IA | Funcionalidades Fedora e limitações estão nos módulos. | Não há implementação/validação completa para o piloto; ferramentas e cofre requerem adaptação. |
| Distribuição | Lançador local Fedora documentado. | Não há DMG funcional do ArP nem teste de instalação no Mac do colega. |

Na verificação local: Node 24.22.3, npm 11.8.0, Rust/Cargo 1.100.0 e Linux Fedora `7.3.6-300.fc45.x86_64`; `npm ls --depth=0` e `cargo metadata --offline --locked --no-deps` terminaram com sucesso. O manifest Rust declara mínimo 1.92. Estas versões são do Fedora, não as do runner macOS.

## Próximo passo

Detalhar a [ADR 026](../decisions/026-piloto-macos.md), começando pela proteção de arquivos e pelo desenho de isolamento Git. A obtenção desse diagnóstico não aprova a ADR nem valida a aplicação no Mac. O acesso aos logs completos exige autenticação no GitHub; versões exatas podem ser acrescentadas quando disponíveis.
