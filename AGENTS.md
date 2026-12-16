# Instruções obrigatórias para agentes de desenvolvimento
- Ler README, requisitos, arquitetura, segurança, desempenho, roadmap e especificação do módulo antes de editar.
- Respeitar ArP (Artisan PHP), Fedora primeiro, Tauri 2 + Rust, Vue 3 + TypeScript e arquitetura modular. Mudanças relevantes exigem ADR e aprovação do proprietário.
- Implementar apenas a tarefa corrente; preferir componentes maduros; evitar dependências, abstrações e serviços desnecessários.
- Não ignorar erros, esconder falhas, inventar resultados ou declarar testes não executados como aprovados.
- Não executar comandos destrutivos, publicar código, enviar arquivos para serviços externos ou alterar credenciais sem autorização.
- Validar entradas IPC, caminhos e permissões; não expor shell genérico ao frontend; proteger dados e segredos.
- Testar em repositórios de demonstração; manter testes de regressão, documentação e changelog atualizados.
- Usar interfaces tipadas, erros estruturados, cancelamento e limites de recursos. Respeitar padrões de código.
- Ao entregar: listar mudanças, testes executados e resultados, pendências, riscos, decisões e próximo passo. Manter o usuário no controle.
