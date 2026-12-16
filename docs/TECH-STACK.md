# Stack

| Camada        | Escolha                                                         |
| ------------- | --------------------------------------------------------------- |
| Desktop       | Tauri 2, WebKitGTK no Fedora                                    |
| Core          | Rust, Tokio, Serde, reqwest                                     |
| Frontend      | Vue 3, TypeScript, Vite, Pinia                                  |
| Editor        | Monaco Editor                                                   |
| PHP           | Phpactor via LSP                                                |
| Terminal      | xterm.js + portable-pty                                         |
| Git           | Git CLI do sistema                                              |
| Busca         | Ripgrep                                                         |
| Monitoramento | notify (Rust)                                                   |
| Configuração  | JSON, prompts Markdown, XDG                                     |
| Credenciais   | Cofre do SO via `secret-service` no Linux (probe T026 validado) |
| Testes        | cargo test, Vitest, Vue Test Utils, WebDriver/Tauri Driver      |
| Qualidade     | rustfmt, Clippy, ESLint, Prettier, cargo audit                  |
| Empacotamento | RPM prioritário, AppImage opcional                              |

Tauri substitui Electron por prioridade de memória e segurança. Rust nativo integral foi considerado, mas Monaco evita reinventar edição. Node.js é ferramenta de build, não backend em execução. Versões exatas serão fixadas após PoC; lockfiles versionados. Nenhuma compatibilidade foi testada ainda.
