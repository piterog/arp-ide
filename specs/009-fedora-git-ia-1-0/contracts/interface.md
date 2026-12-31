# Contratos de interface propostos · 009

- **Git:** UI recebe IDs e estados emitidos pelo backend, não comandos, paths arbitrários, refs nem patches executáveis. Backend valida workspace, confiança, caminho, estado e formato; mutação confirma intenção e revalida antes de operar; relata falha e sucesso parcial. Detalhes de seleção, stash e histórico aguardam ADRs.
- **Configuração IA:** detecção e orientações são explícitas; escolha ou ausência de ferramenta não envia conteúdo, não instala automaticamente nem altera credenciais. Não afirmar verificação de login sem prova.
- **Gravação condicional IA (proposta):** leitura retorna `PreferenceSnapshot` e gravação recebe a `revision` observada; o backend compara e grava sob coordenação comum e devolve conflito estruturado para revisão divergente. Ausência, `none`, corrupção, recusa de acesso e resultado incerto são distintos. O formato IPC e mecanismo permanecem pendentes de desenho e prova; comandos não recebem caminho ou executável. A autorização da janela principal para fluxo sem workspace requer contrato próprio.
- **Prévia/envio IA:** cada envio é vinculado à janela/workspace e à prévia exata de pergunta, contexto e histórico, destino e ferramenta. Qualquer alteração relevante exige nova prévia e consentimento. Respostas e código são dados; execução de comandos e edição automática são proibidas.
- **Ciclo de vida:** erros tipados, limites, prazo, cancelamento, limpeza e revogação valem para cada operação; conteúdo sensível não aparece em logs. Números e formatos concretos devem ser decididos antes de implementação.

## Limites observados na base existente · T005 parcial

Esta tabela inventaria código existente; não aprova automaticamente os mesmos limites para funções novas nem comprova desempenho ou limpeza em todos os cenários.

| Operação ou recurso | Limite atual observado | Estado para a 009 |
| --- | --- | --- |
| Registro de operações | Até 4 operações ativas por workspace; mensagem de controle de 1 MiB; orçamento de fila de 4 MiB. | Aplicabilidade a novas operações deve ser testada com concorrência, janela e revogação. |
| Git de ponto / upstream | Prazos de 60 s / 120 s, incluindo fila e subprocessos; saída combinada limitada a 4 MiB; diagnóstico redigido limitado a 8192 caracteres. | Fetch disponível sob ADR 045; prazo integral do serviço e coleta exercitados para Fetch/Pull/Push na T055. No IPC, o watchdog pode retornar CANCELLED. Os limites de novos recursos continuam sujeitos à T005. |
| Cópia Git de comparação | Até 32 MiB e 4096 entradas; prazos próprios de cópia e verificação. | Válido para comparação existente, não automaticamente para o fetch ou histórico ampliado. |
| Contexto de sugestão de commit | Diff permitido de até 256 KiB após exclusões e redação; prompt de projeto de até 8192 bytes e configurações de até 16 KiB. | Não define limites de chat, mensagens, histórico, arquivos individuais ou contexto total por conversa. |
| Processo de ferramenta de IA | Prazo de 120 s e limite de 256 KiB por leitor de saída; detecção de versão com prazo de 5 s. | Testar novamente para cada fluxo aprovado; não presumir que uma resposta parcial ou cleanup falho seja sucesso. |
| Status de ferramenta de IA | `available` indica executável encontrado; `version` é informativa; `validated` indica autorização para geração. | Atualmente `validated` é sempre falso e o backend recusa geração até validar versão e identidade fixada; prévia e edição manual permanecem disponíveis. |
| Cancelamento registrado | Espera de até 2 s de encerramento gracioso e 3 s forçados no registro. | Confirmar coleta de todos os processos e recursos temporários em cada implementação; cancelamento não reverte alterações já feitas. |

Antes de encerrar T005, definir e aprovar, para seleção parcial, stash, histórico ampliado e chat, os limites de entrada, saída, contexto, concorrência, tempo e recursos temporários, além de medições reproduzíveis, limpeza após falha e comportamento com estado parcial. Não usar os números acima como promessa para recursos ainda não implementados.


## Fetch upstream vigente · ADRs 028 e 045 · T062

Conferência documental em 30/12/2026. A indicação anterior de Fetch bloqueado e de
auxiliar proposto na tabela T005 descrevia uma direção histórica das ADRs 029/043,
substituída para Fetch pela ADR 045; não descreve o contrato atual. O histórico e
as provas anteriores permanecem na [evidência 012](../../../docs/evidence/012-fedora-1-0.md).
Não há novo contrato aprovado para stash, seleção parcial ou outras histórias por
consequência desta atualização.

| Aspecto | Contrato atual observado |
| --- | --- |
| Entrada | `git_start` recebe workspace autorizado e `request: { type: 'fetchUpstream' }`, sem URL, refspec, caminho, remoto ou comando escolhido pela WebView. Retorna Operation e entrega GitEvent pelo canal existente. |
| Acesso | Workspace confiável e pertencente à janela; geração de confiança conferida antes da execução, após espera e na entrega de sucesso. Sem upstream ou em HEAD destacado há erro, sem inferir destino. |
| Sucesso | `GitResponse` com `type: 'fetchCompleted'` e `forced: boolean`; informa reescrita observada, sem lista de refs alteradas. |
| Escopo | Branches do remoto upstream para refs/remotes desse remoto. Não busca tags, faz prune, recorre em submódulos ou altera deliberadamente HEAD, índice e worktree. Refs removidas podem permanecer. |
| Configuração e confiança | Git/SSH do sistema e configuração do projeto/conta, inclusive includes, podem alterar destino ou executar comandos. A revalidação local não é snapshot nem garantia do endpoint final. Sem confirmação individual de destino ou auxiliar de configuração montada em produção. |
| Processo | `/usr/bin/git`; remove GIT_* herdadas e define opções fixas, incluindo GIT_TERMINAL_PROMPT=0, transportes SSH/HTTPS/file, hooks e fsmonitor desativados e alternateRefsCommand fixado. Não equivale a herdar integralmente o terminal. |
| Destinos preliminares | Recusa userinfo/query/fragmento HTTPS e, em URL SSH, senha mesmo vazia e usuário codificado com %. Essa conferência não fixa os redirecionamentos da configuração confiável. |
| Falhas e limites | Fila por repositório, 120 s, cancelamento e limites da tabela acima. Erros após início podem ter mayHaveChanged; cancelamento/revogação não presumem rollback. Watchdog pode produzir CANCELLED em vez de TIMEOUT. |
| Interface | Ação manual no painel/rodapé, loading e bloqueio compartilhados; check temporário após sucesso; erros e aviso de reescrita preservados. Não há Fetch automático. |
| Provas e limites | Serviço SSH/HTTPS sintético na T057; prazo/coleta T055 e feedback T056; caminho positivo SSH real pelo ArP na T060. Não valida HTTPS real, todas as configurações ou o aceite US1. |

Pull/Push preservam a política própria da ADR 022, incluindo recusa de configuração
local de comandos/autenticação e transporte nos casos ali definidos. Não extrapolar
as permissões de Fetch a essas operações. O token da ADR 046 é de stage/unstage,
não um requisito de Fetch. Referências: [módulo Git](../../../docs/modules/GIT.md),
[fixture de Fetch](../../../scripts/poc/fetch-loopback/README.md) e
[evidência 012](../../../docs/evidence/012-fedora-1-0.md).

## Stage/unstage por revisão observada · ADR 046

`status` retorna `entries`, `revision` opcional e `revisionError` opcional.
`stageObserved`/`unstageObserved` recebem `paths` e `revision` obrigatória.
Sem revisão válida não há mutação; estado alterado, token reutilizado ou nova consulta
causam recusa e exigem atualização. Limites e âmbito constam da ADR 046.
O contrato legado stage/unstage não é desserializável no IPC.


## Planejamento US5/T026 · geração e identidade

O [contrato lógico US5](../us5-mensagens-commit/contracts/interface.md) distingue o
ContextPreview/Generate atual de uma autorização contextual opaca proposta. Esquema
concreto depende de G1 e integração conjunta backend/IPC/UI. Status consultado não
substitui consentimento; lista de versões/artefatos não vem do projeto/frontend.
Geração real permanece bloqueada. Preferências atuais são reutilizadas sem afirmar
garantia de revisão ou A→B→A da US4; o planejamento não modifica contratos em produção.


## Extensão posterior de modelos e preferências · P2

[Contrato complementar US5](../us5-mensagens-commit/contracts/interface.md), seção
“Extensão planejada”: catálogo por ferramenta, campos tipados de preferências,
valores efetivos/referência na prévia e vínculo ao permit. T108–T120 são planejamento;
não são endpoints novos disponíveis nem autorização de envio. Histórico anterior
foi retirado pelo proprietário.
