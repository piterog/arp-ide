# Plano 004 · Área de IA e acesso rápido ao Git

Branch `003-melhorias-piloto` · 18/12/2026 · [Especificação](spec.md) · [Tarefas](tasks.md)

## Resumo

Primeiro o Git, que não depende de serviços externos: saber a branch atual, sincronizar com o upstream real ([ADR 022](../../docs/decisions/022-git-remoto-do-projeto.md)) e mostrar isso no rodapé. Depois a IA: configurar Claude Code ou Codex e trocar a geração simulada pela ferramenta escolhida ([ADR 021](../../docs/decisions/021-ia-ferramentas-da-conta.md)).

| Incremento | Ponto | Resultado observável |
| --- | --- | --- |
| US4 · P1 | 12 | Pull e Push com o upstream da branch, autenticação do sistema |
| US3 · P1 | 12 | Branch, Pull e Push no rodapé, atualizados ao trocar de branch |
| US1 · P1 | 11 | Preferências de IA com ferramenta, versão, modelo e aviso de modelo leve |
| US2 · P1 | 11 | Mensagem de commit gerada pela ferramenta, com prévia, cancelamento e edição |

## Contexto técnico

- Mesma pilha da 003. Sem nova dependência Rust ou npm.
- Git: novas requisições `head`, `pullUpstream` e `pushUpstream` em `src-tauri/src/services/git.rs`. As leituras continuam no executor isolado atual. A sincronização usa um executor próprio, com ambiente da conta sem variáveis `GIT_*`, configuração global e de sistema, `GIT_ALLOW_PROTOCOL=ssh:https:file`, `GIT_TERMINAL_PROMPT=0` e recusa das chaves locais da ADR 022. Sem `core.sshCommand` do usuário, usar `ssh -o StrictHostKeyChecking=yes`.
- O vigia de `.git/index` passa a observar também `.git/HEAD`. O rodapé e a sugestão de commit usam o mesmo vigia.
- Operações de até 120 s usam `OperationKind::Startup`; as demais continuam em 60 s.
- IA: `src-tauri/src/services/ai_tools.rs` grava `workbench/ai.json` como `settings.rs`, detecta `claude` e `codex` e executa a ferramenta com argumentos fixos. `ai_mock.rs` mantém prévia, regras e validação e passa a chamar a ferramenta resolvida pelo IPC. Sem ferramenta, a geração falha com orientação.
- Regressões com executáveis falsos e remotos `file` descartáveis. Chamadas reais só com conteúdo sintético.

## Verificação da constituição

III: nenhum caminho, comando ou argumento vem da WebView; configuração do repositório não troca transporte nem credenciais. IV: prévia e confirmação antes de cada envio, IA sem ferramentas, resultado como dado, commit só por ação do usuário. V e VI: regressões por história, prazo, cancelamento e limites de saída. VII: ADRs 021 e 022 aprovadas em 18/12/2026.

## Riscos

- Opções das ferramentas mudam entre versões. Conferir a versão detectada e falhar com mensagem clara.
- Desligar as ferramentas do Codex depende de chaves de recurso; sem prova, o Codex fica indisponível.
- O agente SSH ou o askpass do sistema pode não estar configurado no lançador gráfico. A falha precisa orientar o uso pelo terminal.
