# Plano de implementação · US1 Git diário e remoto

**Referência Spec Kit:** 009-fedora-git-ia-1-0 · **Data:** 2026-12-29 · **Estado:** plano proposto; nenhuma execução ou aceite é presumido. [Especificação US1](../spec.md) · [fila 009](../tasks.md) · [plano geral](../plan.md).

## Objetivo e definição de 100%

Concluir a US1 no Fedora: inspecionar status e comparação, fazer stage/unstage por arquivo e commit, e executar fetch, pull e push do upstream, com estados de progresso, erro e obsolescência compreensíveis. O trabalho termina quando todos os cenários da matriz em [quickstart.md](quickstart.md) tiverem evidência verificável na revisão candidata, falhas forem corrigidas ou submetidas à decisão do proprietário, e o proprietário aceitar a US1. Um teste não executado não é aprovação. Este aceite é da US1, não da 1.0 inteira.

**Fora do escopo:** seleção por linha, descarte/stash, expansão de histórico/branches e IA (US2–US6); force push, reset e rebase. Não ampliar o escopo de tags, prune, formatos ou transportes por inferência.

## Contexto técnico

Aplicação desktop Fedora, Vue 3/TypeScript e Tauri 2/Rust, Git do sistema e IPC tipado. Usar serviços Git e registro de operações existentes, sem nova dependência ou serviço por padrão. Preservar a ADR 045 para Fetch e a ADR 022 para Pull/Push, que têm políticas distintas. Os limites atuais de operações remotas devem ser confirmados no código e evidências antes de qualquer ajuste; Fetch tem prazo integral de 120 s. Testes em repositórios e remotos descartáveis; não usar credenciais pessoais ou serviços externos sem autorização específica.

**Base observada:** status, diff, stage/unstage, commit, Pull/Push e Fetch têm implementação. A evidência 012 registra testes de Fetch via serviço e desktop e cancelamento em HTTPS sintético; prazo de 120 s passou em teste direto. Isso não demonstra SSH da conta ou provedor remoto real. T006–T008 permanecem abertas e T009 registra validação sintética. Fontes: [módulo Git](../../../docs/modules/GIT.md), [evidência 012](../../../docs/evidence/012-fedora-1-0.md) e [pesquisa](research.md).

## Constituição: revisão antes e depois do desenho

| Princípio | Decisão e condição para avançar |
| --- | --- |
| Escopo e arquitetura | Reusar módulos e contratos; manter a implementação incremental e restrita à US1. Mudança arquitetural ou de política relevante requer ADR e aprovação antes da implementação dependente. |
| Segurança e integridade | Associar janela, workspace e geração de confiança; validar entradas e alvos; revalidar estado; cancelar e coletar processos. Não prometer rollback. Preservar riscos explícitos da ADR 045: configuração confiável pode modificar destino e executar comandos. |
| Testes e desempenho | Fixtures isoladas, testes proporcionais, limites e responsividade, sem presumir proteção absoluta. Registrar falhas, ignorados, cleanup e limitações reais. |
| Dados e autorização | Não usar dados, credenciais ou remotos reais sem autorização específica. Fluxos em loopback também seguem as autorizações e condições existentes. |
| Pós-desenho | O desenho não altera a arquitetura aprovada; garante critérios de prova, não resultados. Falha ou evidência ausente bloqueia o aceite correspondente. |

## Sequência de entrega

1. **Inventário por operação.** Confrontar implementação atual, ADRs e revisão candidata; montar matriz de evidências para status, diff, stage/unstage, commit e operações remotas. Diferenciar teste antigo, comportamento observado e hipótese. Identificar divergências documentais, inclusive o inventário histórico de Fetch no módulo Git, o contrato 009 e o README antigo da fixture.
2. **Regressão local.** Em fixture descartável verificar comparações staged/unstaged, stage/unstage por arquivo, commit, identidade configurada e erro de identidade, sem perda de alterações não selecionadas. Conferir janelas e confiança, estado obsoleto e mensagens; preservar status e diff existentes.
3. **Remotos e falhas.** Validar Fetch, Pull e Push via upstream com remoto local e, conforme autorização, SSH/HTTPS sintéticos. Cobrir ausência de upstream, desconexão, host desconhecido, credencial inválida, rejeição e conflito aplicáveis a cada operação. Conferir as refs e os arquivos antes e depois; respeitar o escopo de Fetch sem tags/prune. Comparar com a matriz do contrato.
4. **Ciclo de vida e interface.** Exercitar fila por repositório, janelas, revogação durante operação, timeout e cancelamento, relatando possível mutação após início e verificando coleta dos processos. Conferir progresso, resultados e atualização após operações, teclado e estados estreitos na interface. Testes já existentes podem ser reutilizados se corresponderem à revisão candidata; registrar lacunas antes de repetir.
5. **Compatibilidade real sob controle.** Preparar roteiro separado para a configuração SSH real da conta ou serviço remoto, com dados sintéticos, delimitação de ações, credenciais e destino e resultados esperados. Esse cenário exige autorização específica antes da execução; não copiar credenciais para evidências. Se não for executado, permanece pendente para o critério de T006 e o aceite, salvo decisão explícita documentada do proprietário sobre o escopo.
6. **Consolidação e aceite.** Corrigir apenas lacunas demonstradas, com testes de regressão necessários. Atualizar documentação afetada e changelog sem reescrever histórico; reconciliar o README histórico da fixture. Registrar versão, comandos, resultados, ignorados, riscos e decisão do proprietário em `docs/evidence/012-fedora-1-0.md`, e só então fechar T006–T008 na fila 009 com referência à evidência. Não marcar outras histórias concluídas.

## Entregáveis de desenho

- [Pesquisa e decisões](research.md)
- [Modelo de estados](data-model.md)
- [Contrato de comportamento e matriz](contracts/interface.md)
- [Roteiro de validação](quickstart.md)

As tarefas detalhadas T049–T064 foram incorporadas à [fila 009](../tasks.md), preservando T006–T009. O [inventário inicial](../../../docs/evidence/027-us1-git-inventario.md) registra o estado e as primeiras regressões. Este plano não autoriza execução de testes com dados ou serviços externos, nem implementação que dependa de ADR ainda não aprovada.
