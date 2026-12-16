# ADR 008 — Solicitações do servidor no protocolo LSP

**Estado: implementada e aprovada pelo proprietário em 2026-12-08.**

## Contexto

Durante a matriz offline, o Phpactor enviou uma solicitação `window/showMessageRequest` e o
executor de testes respondeu com um objeto inválido. A falha foi corrigida no executor e a
repetição de Laravel 11 passou nos quatro casos obrigatórios. O resultado inicial foi mantido.

A inspeção do backend da aplicação encontrou um risco relacionado: `read_responses` encaminha
toda mensagem com `id` à fila de respostas, mesmo que contenha também `method` e seja uma
solicitação do servidor. A rotina de requisição compara IDs sem distinguir os dois sentidos.
Isso pode confundir uma solicitação do servidor com uma resposta quando os IDs coincidirem,
ou deixá-la sem resposta. O teste nativo `tests/desktop/language-server-request.spec.ts`,
com servidor descartável `tests/fixtures/lsp-server-request.py`, reproduziu o problema em
2026-12-08: o servidor recebeu a consulta e enviou `window/showMessageRequest` com o mesmo ID;
o cliente não respondeu dentro de 10 s e o teste falhou (exit 1). Foi executado em namespaces
de rede e PID e D-Bus privados, com seletor simulado. Essa é uma falha distinta da do executor.

## Proposta

Ampliar a regressão descartável para uma solicitação enquanto o cliente estiver ocioso.
Distinguir solicitações de respostas no leitor, responder aos métodos de
servidor suportados com formatos JSON-RPC corretos e rejeitar métodos desconhecidos com erro
estruturado. Reutilizar o writer serializado, a fila limitada e os prazos existentes; não
expor métodos LSP arbitrários ao frontend nem adicionar permissões. Testar concorrência,
encerramento e backpressure com processos de demonstração.

Uma mudança no tratamento concorrente da comunicação deverá preservar os limites de 1 MiB,
cancelamento e coleta de processos. A aprovação não implica aceite final da PoC.

## Implementação e validação

O leitor distingue mensagens que contêm `method` e `id` (solicitações do servidor) de respostas.
Uma fila limitada separada encaminha métodos suportados para um writer serializado com limite de
1 MiB e prazo de 1 s; métodos desconhecidos retornam `-32601` e parâmetros ausentes em
`workspace/configuration` retornam `-32602`. `workspace/workspaceFolders` informa a raiz
autorizada. A regressão descartável confirmou que uma solicitação com o mesmo ID da consulta não
a satisfaz e que a resposta permite receber a definição; testes unitários cobrem respostas,
configuração e método desconhecido. Requests além da capacidade encerram o canal com erro.
O teste desktop com o build de produção também passou, usando seletor simulado e rede isolada.
