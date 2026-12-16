# ADR 006 — Recepção de eventos do analisador PHP

**Estado: revisão por canal IPC aprovada pelo proprietário em 2026-12-08; validação em andamento.**

## Contexto

Em 2026-12-08, teste de duas janelas identificou a mensagem “análise PHP indisponível”.
Uma sonda na WebView real, na janela principal, tentou registrar `language-notification`
pelo comando Tauri `plugin:event|listen` e recebeu `Command plugin:event|listen not allowed by ACL`.
A função `connectLanguageDocument` registra o listener antes de iniciar o analisador; assim,
essa recusa impede a conexão pelo editor. A matriz anterior validou Phpactor diretamente,
não este fluxo completo. A causa observada se refere à janela principal; ambas as capabilities
atualmente omitem permissões de eventos.

## Proposta

Conceder explicitamente apenas `core:event:allow-listen` e `core:event:allow-unlisten`
às capabilities `poc` e `workspace`, sem conceder comandos de emissão de eventos.
Acrescentar teste na WebView real para registrar e remover listener nas duas janelas, testar
isolamento das notificações por workspace e executar navegação/diagnósticos PHP de ponta a ponta,
inclusive offline. Revisar o alvo de escuta e a filtragem das notificações para evitar exposição
entre janelas antes de concluir a implementação.

## Consequências e limites

As permissões ampliam os comandos disponíveis à WebView para registrar e remover listeners;
elas não são limitadas ao nome de evento por padrão. É necessário avaliar seu alcance e
confirmar o isolamento efetivo antes do aceite. A alternativa de substituir eventos por um
canal IPC tipado exige alterações mais extensas e também exige avaliação da fronteira.
Nenhuma capability foi alterada para habilitar eventos. A aprovação desta ADR não equivale ao
aceite da PoC; T018, T047, T048 e T050 seguem abertas até suas evidências e decisão.

## Revisão após aprovação — 2026-12-08

A revisão da implementação Tauri 2.13.0 mostrou que `window.emit` envia eventos a todas as
WebViews. Também mostrou que `emit_to` corresponde a listeners com alvo `Any` em qualquer
WebView, inclusive quando o alvo de emissão é uma janela específica. Portanto, habilitar
`listen` permitiria que outra janela recebesse diagnósticos de um workspace: a filtragem por
workspace feita no frontend não é uma fronteira contra uma WebView que registre seu próprio
listener. A proposta inicial aprovada não satisfaz o requisito de isolamento.

**Proposta revisada:** substituir `window.emit` e `listen` por um `Channel<LanguageNotification>`
passado ao comando `language_start` pela janela proprietária. O backend já valida janela e
workspace antes de criar a sessão, e entregará as notificações pelo canal dessa chamada. A
interface compartilhará o canal por sessão e encaminhará diagnósticos somente ao documento
correspondente; fechamento e revogação de confiança removerão os registros locais. Não
adicionar permissões de eventos. Incluir regressões para associação janela/workspace,
fechamento e entrega, além de teste real com duas janelas, navegação e diagnósticos offline.

**Trade-off:** muda o contrato IPC `language_start` e requer mais alterações e testes que a
proposta original. A atribuição do canal à janela precisa ser verificada em teste nativo, não
inferida apenas da filtragem frontend. O proprietário aprovou esta revisão em 2026-12-08.
