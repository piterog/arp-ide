# 004 · Área de IA e acesso rápido ao Git

Pedidos do proprietário de 17 e 18/12/2026, pontos 11 e 12. Proposta para revisão. Depende da aprovação das [ADR 021](../../docs/decisions/021-ia-ferramentas-da-conta.md) e [ADR 022](../../docs/decisions/022-git-remoto-do-projeto.md). Escopo local no Fedora, uma pasta por janela.

## US1 · P1 · Configurar a IA usada no PC

Ponto 11. Quero uma área de IA nas preferências para escolher a ferramenta que já uso no computador, Claude Code ou Codex, e o modelo. A área mostra se cada ferramenta foi encontrada e sua versão. Um aviso explica que modelos leves já dão conta de mensagens de commit, respondem mais rápido e consomem menos da cota.

Aceite independente — com as duas ferramentas instaladas, escolher cada uma, informar ou limpar o modelo e reabrir o ArP com a escolha preservada. Ferramenta ausente aparece como indisponível, com orientação. **Nenhuma** desativa a geração. A escolha pertence à conta do usuário: o projeto não define ferramenta, executável ou modelo. Abrir a área não envia nada a nenhum serviço.

## US2 · P1 · Gerar a mensagem de commit com a IA escolhida

Ponto 11. No painel de commit, quero gerar título e corpo a partir do diff staged com a ferramenta e o modelo configurados. Quero ver o que será enviado, acompanhar a geração, cancelar e editar o resultado antes de confirmar o commit.

Aceite independente — em demonstração descartável com arquivos staged, abrir a prévia, que mostra ferramenta, modelo, destino (Anthropic ou OpenAI) e o contexto filtrado. Enviar só após confirmação. Receber título e corpo editáveis. Cancelar uma geração em andamento sem deixar processo. Alterar o índice e ver a sugestão invalidada sem perder a edição manual. Sem ferramenta configurada, o botão indica o motivo. Falta de login, cota, saída inválida e tempo esgotado aparecem com orientação. A IA nunca faz commit, push ou executa comandos. Registrar o tempo com modelo leve e diff de cerca de 800 tokens. A meta do proprietário é de 5 a 10 s.

## US3 · P1 · Ver a branch e sincronizar pelo rodapé

Ponto 12. Em projeto confiável, quero ver no rodapé a branch atual e acionar Pull e Push sem abrir o painel Git. Clicar na branch abre o painel de branches.

Aceite independente — trocar de branch pelo terminal e ver o rodapé atualizar. Executar Pull e Push, acompanhar o andamento e ver sucesso, rejeição sem force ou conflito encaminhado ao painel Git. HEAD destacado e branch sem remoto aparecem com texto explicativo. Sem confiança, o rodapé não mostra ações Git. Tudo operável pelo teclado, com nomes acessíveis.

## US4 · P1 · Sincronizar com o remoto real do projeto

Pré-requisito do ponto 12. Hoje Pull e Push aceitam só um remoto bare local escolhido pelo seletor, sem rede nem autenticação. Quero usar o remoto da branch atual, como o `origin` no GitHub ou GitLab, com a autenticação que já configurei no sistema. O ArP não guarda credenciais.

Aceite independente — Pull e Push com remoto de demonstração por SSH e por HTTPS. Recusar configuração do repositório que troque o comando SSH, o helper de credenciais ou a URL. Senha ou frase de acesso só pelo agente do sistema, nunca pela WebView. Host desconhecido recusado com orientação. Cancelar e limitar o tempo sem deixar processo. Diagnósticos sem credenciais.

## Limites e qualidade

Respeitar a [constituição](../../.specify/memory/constitution.md), principalmente o princípio IV, e os requisitos R06, R07, R08 e R10. O código só sai do PC com prévia e confirmação a cada geração. Não instalar ferramentas, fazer login por elas nem alterar sua configuração. As regressões usam executáveis falsos de Claude e Codex e remotos descartáveis. Chamadas reais aos serviços só com autorização do proprietário e conteúdo sintético. Registrar erros, cancelamento, processos residuais e sigilo de caminhos e credenciais.
