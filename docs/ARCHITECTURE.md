# Arquitetura
Monólito modular: interface Vue/Monaco/xterm → IPC Tauri tipado e restrito → serviços Rust → arquivos, processos, LSP, Git, busca embutida, APIs. Sem HTTP local.

Serviços: Workspace, FileSystem, Language, Git, Terminal, Search, Settings, Credentials, AI, CommandRegistry, KeybindingService, ModuleRegistry, Diagnostics. Cada módulo registra comandos, menus, painéis e configurações; ativação controla ciclo de vida e liberação de recursos. Plugins externos ficam para futuro.

```text
src/                      # Vue
  components/ layouts/ stores/ themes/
  modules/editor/ explorer/ search/ git/ terminal/ ai/ settings/
  shared/contracts/ commands/
src-tauri/
  src/core/ ipc/ services/ security/
  capabilities/
tests/ fixtures/ scripts/ docs/
```

Contrato IPC: parâmetros validados, erros tipados, IDs de workspace/processo; streams para terminal, IA e resultados de busca; cancelamento e limites. Estado de editor local no frontend; operações privilegiadas no Rust. Adapter do motor de edição e de servidores LSP, interface de provedores IA. Uma janela por projeto no MVP. Processos filhos vinculados a sessões e finalizados corretamente. Não liberar acesso irrestrito a filesystem/shell pelo IPC. Separar preferências compartilháveis de estado local e credenciais.

Decisões de implementação detalhadas (eventos, esquemas e isolamento de processos) serão documentadas após PoC.
