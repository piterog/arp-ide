# Modelo · US1 Git diário e remoto

Este modelo descreve comportamento a validar; não introduz novos tipos ou contratos IPC.

| Entidade | Campos e relações relevantes | Regras |
| --- | --- | --- |
| Workspace | ID, janela proprietária, geração de confiança, raiz autorizada | Operação pertence à janela e ao workspace; confiança e estado são revalidados conforme operação. |
| Visão Git | HEAD/branch e upstream, status, índice, alterações em disco, revisão observada | Dados antigos são identificados; mutação ou troca externa exige atualização ou recusa quando aplicável. |
| Operação | ID, tipo, proprietário, estado, limite, resultado e possível alteração | Estados observáveis: pendente/em andamento → sucesso, falha ou cancelamento. Timeout é falha explícita. Cancelamento após início não implica rollback. |
| Comparação | Caminho relativo, escopo staged/unstaged, lados e revisão | Lados precisam indicar o que representam; caminhos e formatos inseguros devem ser recusados explicitamente. |
| Upstream | Branch local, remoto e ref determinados pelo backend | Sem upstream válido, impedir ou explicar a operação; frontend não fornece comando arbitrário. Fetch mantém os limites documentados na ADR 045. |
| Evidência | Revisão, ambiente, cenário, comando, resultado, limites e limpeza | Cada cenário tem resultado rastreável; ignorado, indisponível e não executado permanecem distintos de sucesso. |

Relações: uma janela possui o workspace autorizado; operações ficam vinculadas a ambos. A confiança pode ser revogada durante uma operação, solicitando encerramento; a interface deve comunicar qualquer resultado incerto ou possível alteração.
