# ADR 046 · revisão observada nas mutações Git

**Estado:** direção aprovada pelo proprietário em 2026-12-29. Data: 2026-12-29. Origem: execução da T054.

## Problema demonstrado

O contrato de stage por arquivo recebe caminhos e não a revisão vista pelo usuário.
`whole_file_stage_uses_live_content_after_status_snapshot` registra que, após consultar
status e modificar externamente o arquivo, stage seleciona a versão atual do disco.
Isso não satisfaz uma garantia geral de rejeitar mutação baseada em visão obsoleta.
A validação de identidade de janela e geração de confiança não resolve essa diferença.

## Decisão aprovada

Introduzir revisão opaca da visão Git nas mutações por arquivo que dependem da seleção
observada. O backend emite e vincula a revisão a janela, workspace e confiança, recaptura
os dados relevantes antes de executar e retorna estado obsoleto quando divergirem.
O frontend precisa recarregar e permitir nova revisão da seleção. A proposta ainda exige
definir precisamente os dados vinculados por operação, validade, consumo e limites.

## Alternativas e consequências

- Manter operações sobre estado vivo, esclarecendo essa semântica: menor mudança,
  mas requer decisão de produto sobre o requisito de obsolescência da US1.
- Usar revisão observada: melhora a detecção de divergência antes da ação, com mudança
  de contrato e interface; não elimina corridas posteriores à última verificação.
- Prometer atomicidade contra escritores externos: não demonstrada e não proposta.

A primeira fatia implementa revisão observada em stage/unstage por arquivo. A correção de geração de
confiança para operações enfileiradas e respostas IPC usa os mecanismos existentes.
A política foi aprovada e a primeira fatia de stage/unstage observado foi validada
em serviço, interface e desktop; a T054 foi concluída nesse escopo e nos limites abaixo.


## Primeira fatia e limites concretos

Status retorna `revision` e, se indisponível, `revisionError` explícito. A revisão é
um UUID opaco: uma por workspace, até 16 workspaces, validade de dez minutos e consumo
único inclusive em recusa. É vinculada à janela, geração de confiança, identidade da
raiz, HEAD simbólico/OID, índice semântico e conteúdo/modo/identidade dos arquivos
listados no status. Nova consulta substitui a revisão anterior; encerramento limpa o registro.
Apenas caminhos presentes nessa visão podem ser enviados.

`stageObserved` e `unstageObserved` recebem caminhos e revisão. As variantes antigas
stage/unstage ficam disponíveis somente para chamadas Rust internas e são recusadas
na desserialização IPC. O painel usa exclusivamente o contrato observado quando possui
revisão e exige atualização se ela estiver ausente ou obsoleta.

Capturas são limitadas a 1000 entradas, 1 MiB por arquivo e 16 MiB somados; arquivos
especiais, links ou falhas de captura impedem obter revisão, mas o status continua
visível com diagnóstico. A captura e a revalidação repetem a leitura para detectar
mudanças durante preparação. Esses controles não tornam atômica a janela entre a
última conferência e a execução Git, nem isolam hooks/configuração de projeto confiável.
Commit e operações remotas não recebem esse novo token nesta fatia.
