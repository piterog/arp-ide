# Modelo · piloto macOS

| Entidade e campo | Restrição canônica |
| --- | --- |
| `Workspace.owner` | Identidade da janela criada pelo backend; cada acesso IPC verifica vínculo. |
| `Workspace.root` | Raiz selecionada e fixada por descritor; caminhos relativos validados, sem traversal ou links; operações sem garantia demonstrada falham fechadas. |
| `Workspace.trustGeneration` | Geração vinculada ao workspace, invalidada por mudança de confiança ou fechamento. |
| `Capability.state` | Uma de `available`, `unavailable`, `running`, `failed`; indisponibilidade e falha têm motivo visível. |
| `File.revision` | Identidade/revisão esperada e verificação antes de salvar; conflito nunca sobrescreve silenciosamente. |
| `Operation.limits` | Prazo, cancelamento, saída e número de processos limitados conforme contratos existentes; encerrar/relatar falha de coleta. |
| `Tool.provenance` | Origem, versão, arquitetura, integridade, licenças e dependências verificadas antes de incluir no pacote. |
| `Git.snapshot` | Cópia temporária privada limitada, formatos validados e vínculo a janela/workspace/geração; sem fallback ao repositório original. |
| `AI.consent` | Contexto visualizado e envio explicitamente aprovado; credenciais no cofre e nenhum envio automático. |
| `Package.identity` | Versão, commit, arquitetura ARM64, hash e estado de assinatura/notarização informados; sem segredos. |

Esses campos descrevem contratos e garantias, não definem novos formatos de persistência ou permissão para acessos mais amplos.
