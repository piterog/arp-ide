# Contrato · piloto macOS

- IPC recebe IDs tipados e valida janela, workspace, confiança e geração; erros estruturados, limites e cancelamento permanecem ativos. Nenhum comando shell ou caminho arbitrário do frontend.
- Abertura e acesso a arquivos exigem raiz selecionada, validação e descritores; preservação de bytes, revisão, conflitos, permissões e limpeza seguem ADR 003/026. Garantias não demonstradas geram indisponibilidade.
- Busca, terminal, LSP e Git respeitam as capacidades e permissões existentes. XPC de leitura recebe operações e dados restritos; a prova de bundle não substitui validação de snapshot, processos, rede e revogação.
- Git de sincronização usa upstream e autenticação autorizada, sem force. Nunca registrar segredo; conflitos e sucesso parcial são explícitos. Testes remotos e de IA não enviam conteúdo sem autorização.
- Cada ferramenta apresenta origem/versão ou indisponibilidade; credenciais não são incluídas no pacote. IA exige prévia e confirmação, com mock para regressões.
- DMG de teste identifica commit, versão, arquitetura e ausência de notarização. Orientar instalação, Gatekeeper e remoção, sem desabilitar segurança global. Atalhos e foco respeitam macOS, IME, editor, terminal e diálogos.
