# Decisão do proprietário — continuação da PoC

**Decisão do proprietário em 2026-12-14: PoC aceita para avanço incremental.** A PoC demonstra as
superfícies principais no Fedora e a matriz preserva 80/80 casos obrigatórios aprovados em duas
rodadas, com 24 falhas exploratórias ainda visíveis. Recomendo continuar a evolução em incrementos
pequenos. O proprietário aceita a PoC conhecendo as limitações abaixo e autoriza avançar
incrementalmente para a fundação. O aceite G02/I01–I07 foi concluído nas condições documentadas; a medição de RSS/PSS do
auxiliar é amostrada e não representa high-water mark do kernel. O smoke desktop e a consolidação
T048 estão concluídos dentro dos escopos documentados; IME CJK, fechamento nativo com buffer sujo/
recuperação e oito cenários desktop condicionais continuam sem evidência. A comparação com
PhpStorm foi dispensada; não há conclusão comparativa de desempenho.

Para G05, a [ADR 012](../decisions/012-git-branches-commits-conflicts.md) foi aprovada para
leitura de branches/comparação e, após aceite específico, criação e troca local de branches (G05.4).
A ADR 013 para resolução visual limitada de conflitos foi aprovada em 2026-12-14 e G05.5 foi implementada e passou no smoke da fixture; aceita pelo proprietário em 2026-12-16 dentro do escopo e das limitações registradas na [evidência](evidence/git-conflict-resolution.md).

**Estado atualizado em 2026-12-14:** T047 e T048 concluídas com limites descritos em
[`results.md`](results.md), [`desktop.md`](evidence/desktop.md) e [`git-isolation.md`](evidence/git-isolation.md).
G02/I01–I07 também foram concluídas dentro do escopo declarado. T050 foi concluída com esta
decisão explícita do proprietário; as limitações registradas continuam valendo para cada etapa.

**Registro histórico — 2026-12-08:** o proprietário dispensou a comparação de desempenho com
PhpStorm e priorizou terminal, comparação de arquivos e evolução Git. Terminal com abas e
comparação entre dois arquivos foram implementados e passaram em smoke desktop com seletor
simulado. ADRs 007 e 008 foram aprovadas e implementadas; validação de morte abrupta continua
passou em teste desktop de SIGKILL com analisador e descendente descartáveis; outras condições
e limitações estão registradas na ADR. A matriz offline alcançou 80/80 casos obrigatórios somando a repetição documentada,
com 24 falhas exploratórias preservadas. T047/T048/T050 continuam abertas; ainda não há aceite
final da PoC. As atualizações anteriores abaixo registram o estado nas respectivas datas.

**Atualização posterior em 2026-12-08:** T018 foi concluída nas amostras; navegação e
diagnósticos PHP, duas janelas, isolamento de canais e Git local passaram offline. O seletor
automatizado foi simulado, com seleção nativa real já registrada anteriormente. Onze processos
Phpactor de testes interrompidos foram encontrados e encerrados após identificação; correção de
encerramento inesperado proposta na [ADR 007](../decisions/007-analyzer-crash-cleanup.md). T047
permanece aberta. T048 e a decisão final T050 não foram concluídas.
O teste com servidor LSP descartável também confirmou ausência de resposta a uma solicitação
do servidor com ID concorrente; a correção está proposta na [ADR 008](../decisions/008-lsp-server-requests.md).

**Retomada em 2026-12-08**: o proprietário autorizou continuar. O smoke integrado ampliado
passou online e em rede isolada após resolver a inicialização GTK; navegação LSP offline falta.
O PhpStorm estava em uso em projeto profissional, sem alterações. T018/T047/T048/T050 seguem
abertas. Detalhes em [desktop](evidence/desktop.md); registros anteriores abaixo são históricos.

O aceite da matriz LSP não decide o aceite geral nem recomenda avanço automaticamente.

**Pausa solicitada em 2026-12-07**: o proprietário pediu concluir a etapa corrente e parar por
enquanto. A rodada manual online terminou: conflito/diff, recuperação após falha, arquivo de
8,1 MB, save/reabertura e proteção de fechamento documentados. O arquivo grande preservou todo
o prefixo original e o processo encerrou com exit 0. T018 continua parcial pelo fluxo offline;
T047/T048/T050 permanecem pendentes. Nenhuma dessas etapas posteriores foi iniciada após a pausa.

**Progresso em 2026-12-07**: T001–T017, T019–T046 e T049 concluídas. Editor, LSP, terminal,
Git, busca/watch e IA mock estão implementados e possuem testes de serviços/componentes.
A consolidação final ainda não permite recomendar avanço: o smoke integrado passou com seleção
nativa do proprietário, mas T018/T047 seguem parciais até os cenários gráficos restantes.
A rodada manual confirmou atalhos no editor e revelou sobreposição de linhas por bloqueio
dos estilos dinâmicos do Monaco. A correção de CSP foi aprovada na
[ADR 005](../decisions/005-monaco-inline-styles.md) e aplicada à configuração nativa;
foi recompilada e passou no teste nativo de posição/tema com scripts bloqueados. A repetição
completa do smoke ampliado ainda está pendente, mas o proprietário já confirmou visualmente
a colagem correta no arquivo manual reaberto. Essa aprovação não corresponde ao aceite geral da PoC.
T049 executou os checks e ambas as auditorias, corrigindo duas vulnerabilidades serde_json e o
aviso de pacote yanked. Restou um aviso informativo de chrono opcional sem manutenção, registrado
na evidência de qualidade. T048 depende dos cenários anteriores e da comparação real em três
repetições. Na última verificação o PhpStorm estava em uso; sua disponibilidade para coleta
isolada deve ser confirmada na retomada. A sessão profissional não foi alterada.

O [relatório atual](results.md) continua sendo parcial e referente à matriz PHP/Laravel,
com as 24 falhas exploratórias preservadas. Os [checks de qualidade](evidence/quality.md) e
o [smoke desktop parcial](evidence/desktop.md) complementam esse relatório, sem preenchê-lo
com benchmarks ou aprovações inexistentes. A fundação do produto permanece bloqueada.
Próximo passo: concluir os testes gráficos e as medições pendentes, consolidar T048 e então solicitar
a decisão explícita de seguir ou revisar (T050).

**Registro histórico — 2026-12-03**: a primeira rodada de T023 usou janela de indexação curta e
produziu 16 falsos negativos de completion. A rechecagem com indexação aguardada passou os 80/80
casos required; os 24/32 exploratórios restantes falharam sem incidente de segurança ou integridade.
O proprietário autorizou continuar após a investigação, o que liberou a sequência de implementação;
essa autorização não representou aceite final da PoC. As limitações Eloquent/Facades continuam
documentadas sem alegação de cobertura.
