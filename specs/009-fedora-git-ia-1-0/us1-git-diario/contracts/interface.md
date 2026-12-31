# Contrato de validação · US1

Complementa o [contrato 009](../../contracts/interface.md); prevalecem a spec e as ADRs aprovadas. Não define um novo endpoint.

| Fluxo | Resultado verificável | Falhas e limites a evidenciar |
| --- | --- | --- |
| Status e diff | Grupos staged/unstaged/não rastreados/conflitos e lados da comparação coerentes com a fixture. | Atualização falha ou estado obsoleto identificado; formatos não suportados recusados. |
| Stage/unstage por arquivo | Índice reflete o arquivo escolhido; mudanças não escolhidas são preservadas. | Caminho inválido, workspace/janela incorretos, índice bloqueado ou alteração externa resultam em erro ou estado obsoleto explícito. |
| Commit | Mensagem e identidade aplicáveis geram commit verificável; commit e push eventual têm resultados distintos. | Identidade ausente, falha e mudança de estado não viram sucesso; sem commit automático. |
| Fetch | Atualiza refs remotas de branches do upstream conforme ADR 045; exibe progresso e avisa reescrita ou possível alteração. | Sem upstream/confiança, host/auth/rede inválidos, cancelamento e timeout são explícitos. Não busca tags nem faz prune nesta fatia. |
| Pull/Push | Usa upstream e apresenta progresso e resultado; operações sem force. | Conflito, rejeição, falha de autenticação, host desconhecido e ausência de upstream têm resultado explícito, conforme ADR 022. |
| Ciclo de vida | Dono, confiança, serialização, limites e cancelamento respeitados; UI não trava. | Revogação/fechamento tentam encerrar processos; sucesso obsoleto não deve ser apresentado como atual e mutação parcial não é revertida por presunção. |

Comparar comportamento entre operações somente após conferir a política específica. Informar resultados sem credenciais, URLs sensíveis ou conteúdo privado. A acessibilidade por teclado e a disponibilidade offline dos fluxos locais integram a validação.
