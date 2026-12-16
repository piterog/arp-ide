# Conflito externo, comparação e recuperação — rodada manual

Data: 2026-12-07. Workspace descartável: `/tmp/arp-poc-validation-u3xf8ll4/repo`.
Arquivo exclusivo desta rodada: `conflict-check.txt`. O arquivo anterior `manual.txt` não foi
alterado pelo agente. Resultados brutos em [us1-conflict.json](us1-conflict.json).

## Preparação e alteração externa executadas

O proprietário confirmou que substituiu a primeira linha sem salvar. Antes da alteração
externa, foram conferidos os bytes originais do arquivo e o snapshot durável da edição:

| Cópia | Primeira linha | Estado observado |
| --- | --- | --- |
| Disco original | `VERSAO_BASE_ARP` | Digest conferido antes de escrever. |
| Buffer recuperável | `MINHA_EDICAO_ARP ação Café` | Snapshot contém exatamente a edição solicitada e a segunda linha original. |
| Disco após alteração externa | `VERSAO_EXTERNA_ARP` | Substituição atômica realizada pelo agente. |

O snapshot tem modo `0600` e o diretório de recuperação modo `0700`. Sua revisão base coincide
com o digest dos bytes originais. O arquivo foi substituído por temporário exclusivo no mesmo
diretório fixado por descritor, com `fsync`, preservando permissões. A escrita teria sido
interrompida se os bytes originais já tivessem mudado. Todas as strings são dados fictícios.

## Salvamento conflitante verificado

Após tentar salvar, o proprietário informou a mensagem “O arquivo foi alterado externamente;
o buffer foi preservado.” A leitura posterior confirmou que o digest do arquivo continua sendo
o da versão externa e o snapshot continua sendo exatamente a edição manual anterior. O save
conflitante foi recusado, sem sobrescrever a versão externa ou descartar a cópia recuperável.

A comparação visual foi confirmada pelo proprietário com uma captura: versão externa à
esquerda, edição manual à direita, segunda linha comum preservada. O workspace estava não
confiável. O cenário de comparação passou na amostra, sem alterar o arquivo ou a recuperação.

## Falha controlada e restauração verificadas

Após revalidar os hashes e conferir que o único snapshot era o arquivo de teste, a instância
foi identificada por PID/start time, executável e perfil XDG privado. Sua árvore continha apenas
ArP e dois processos WebKit. Foi enviado SIGKILL ao PID fixado por pidfd, simulando falha do app.
Os três processos encerraram sem limpeza adicional do agente; não houve processo ativo restante.
A sessão retornou exit 137 esperado. O hash da versão externa permaneceu inalterado.

O ArP foi reaberto com o mesmo perfil. O proprietário abriu `conflict-check.txt`, selecionou
“Abrir em somente leitura” e confirmou a edição `MINHA_EDICAO_ARP ação Café` restaurada e o
botão Salvar desabilitado (“Sim para os 2”). A leitura posterior confirmou que a versão externa
continua com o mesmo digest e o snapshot continua com o digest da edição, em modo `0600`.
Recuperação após falha com revisão divergente passou nesta amostra: nenhum overwrite automático,
ambas as versões preservadas e gravação bloqueada na UI.
