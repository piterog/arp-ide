# Pesquisa · diagnóstico macOS

## Runner e distribuição

- Decisão: `macos-15`, alvo ARM64, disparo manual, sem artefatos. Motivo: GitHub lista runner ARM64 em repositórios privados e logs registram erro real. Alternativas: Mac local, indisponível nesta sessão; `macos-latest`, que muda de versão. [Runners GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners).
- Decisão: checkout e setup Node fixados aos SHAs de tags oficiais consultadas por `git ls-remote`; token somente leitura, sem persistência. Alternativa tags móveis tem menor reprodutibilidade. [Checkout](https://github.com/actions/checkout) · [setup-node](https://github.com/actions/setup-node).
- Decisão: `cargo check` sem empacotamento. Motivo: detectar incompatibilidades antes de distribuir; DMG e testes reais de GUI ficam para incrementos seguintes. [Tauri DMG](https://v2.tauri.app/distribute/dmg/).

## Inventário estático, não um resultado de compilação

`services/mod.rs` condiciona Git, busca, explorador, sessão, confiança e IA ao Linux; `ipc/mod.rs` os importa. `credentials.rs` usa `secret_service` e `terminal.rs` usa `rustix`, declaradas apenas para Linux. `security/paths.rs` recusa operações fora de Linux. Outros pontos usam `/proc`, `openat2` e Landlock. Podem existir erros adicionais; só o runner confirmará quais ocorrem.

## Portabilidade posterior

APIs baseadas em descritor e `O_NOFOLLOW` podem ajudar a reduzir corridas, mas a flag no componente final não resolve sozinha a segurança de todo o caminho. [Apple: race conditions](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html). O App Sandbox e herança por subprocessos têm semântica própria, não equivalência automática a Landlock. [Apple: sandbox](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html). Decisões permanecem na [ADR 026](../../docs/decisions/026-piloto-macos.md).
