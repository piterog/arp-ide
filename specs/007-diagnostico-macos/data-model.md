# Modelo de diagnóstico

| Entidade | Campos | Regras |
| --- | --- | --- |
| Execução | `Run.commit`, `Run.os`, `Run.arch`, `Run.node`, `Run.rust`, `Run.status` | Identificam a revisão, ambiente e resultado real no log; sem entrada de usuário ou segredos. |
| Estado | `Run.status` | GitHub informa sucesso ou falha real; falha não é mascarada. Nenhum artefato de aplicativo. |

Não existe armazenamento próprio nem contrato IPC novo.
