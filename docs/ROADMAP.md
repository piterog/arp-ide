# Roadmap

## US1 Git diário e remoto · aceita em 30/12/2026

O proprietário aceitou a entrega US1 no Fedora com o
[escopo, evidências e limites registrados](../specs/009-fedora-git-ia-1-0/us1-git-diario/aceite.md).
T049–T064 e T006–T009 concluídas após a confirmação explícita “Sim”.
Não é declaração de conclusão da 1.0 ou publicação de release. As seções datadas
abaixo preservam o histórico dos marcos anteriores.

Status/comparação, stage/unstage observados, revisão/commit e Fetch/Pull/Push foram
validados em fixtures Fedora. T057/T058 passaram 28 cenários sintéticos SSH/HTTPS;
a T060 validou dois envios e recebimentos por SSH real pela interface no repositório
de testes autorizado. A T063 passou frontend, suítes Rust pertinentes, segurança,
análise estática, build e quatro casos desktop, com o mesmo hash de release da T060.
Detalhes em [evidência 012](evidence/012-fedora-1-0.md).

Permanecem explícitos os riscos das configurações confiáveis da ADR 045, ausência de
rollback/atomicidade geral, comparação não validada no executor com namespaces externos,
leitor de tela e benchmarks amplos não realizados. HTTPS real e configurações além
do cenário SSH autorizado não são presumidos. US2–US6, matriz geral de formatos, IA,
relação de versões e RPM continuam nas respectivas tarefas.

## Prioridade corrente · US5 · 31/12/2026

US5 permanece priorizada após o aceite da US1. T025 concluída no recorte mock;
T026 aberta. O proprietário aprovou G1 da ADR 035: identidade fs-verity em cache
privado e orçamento. Captura supervisionada, política interna, autorização por
prévia, DTOs e interface estão integrados e exercitados com executáveis sintéticos.
Política de produção segue vazia; nenhuma versão instalada foi qualificada.

Separação aprovada em 31/12/2026: [desenho de fixture desktop T093](../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/fixture-desktop.md)
implementada em T094. T085/T092 e T094–T096 concluídas; G2 demonstrado offline com
dois testes desktop e 32 verificações do ai_start pelos dois provedores falsos.
Release normal bloqueado/manual validado separadamente; G3 exige autorização do roteiro de chamada real,
G4 aceita cada registro e G5 encerra US5. Não reabrir aprovação G1 nem tratar testes
sintéticos como aceite de provedor real. A configuração existente permite continuar
sem concluir toda a US4; US2/US3 e chat não são pré-requisitos formais.

[ADR 035](decisions/035-versoes-ferramentas-ia.md) ·
[fila canônica](../specs/009-fedora-git-ia-1-0/tasks.md) ·
[plano US5](../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/plan.md) ·
[evidência 012](evidence/012-fedora-1-0.md).

### Melhoria posterior de preferências · P2 · planejada em 31/12/2026

Pedido sem urgência após os prints: modelo em select, remoção de coautoria de IA,
idioma, identificação de branch/tarefa e controles de descrição/emoji/Conventional
Commits/limite de título. Opções de basear em títulos/conteúdo de commits anteriores
foram retiradas pelo proprietário. [Plano complementar](../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/preferencias.md)
e T108–T120 na fila 009, ainda sem implementação. T094–T096 já concluídas; o foco
corrente é preparar T097–T099 para qualificação real, preservando os portões G3/G4.

## IDE diária em desenvolvimento em 15/12/2026

O [plano 002](../specs/002-ide-diaria/plan.md) avançou até uma versão local com abas,
busca textual, navegação PHP, comparação, terminal e revisão Git na mesma janela.
Ver [demonstrações e limitações](evidence/002-ide-diaria.md).
A árvore, a busca por nome, a criação e a persistência foram integradas após aprovação das ADRs 014 a 016. A próxima etapa é a verificação final e o piloto pessoal. A [fila](../specs/002-ide-diaria/tasks.md) e o
[roteiro dos agentes](../specs/002-ide-diaria/agentes.md) registram as dependências.
G05.5 foi aceita pelo proprietário em 2026-12-16, com as limitações registradas na [evidência Git](poc/evidence/git-conflict-resolution.md). O piloto pessoal começa hoje; registrar seus resultados após o relato de uso.

## Base disponível em 14/12/2026

O proprietário aceitou a PoC (T050) e autorizou avançar incrementalmente.
Superfícies da PoC implementadas no Fedora, com testes de
serviços/componentes e 20 alvos PHP/Laravel avaliados na matriz parcial. O registro Rust de
workspace por janela mantém um descritor da raiz autorizada para abertura de arquivos no Linux.
O registro de operações limita concorrência e recursos, vincula IDs a janela/workspace e encerra
grupos de processos no cancelamento. O histórico T001–T050 consta nas
[tarefas da PoC](../specs/001-poc-fedora/tasks.md).

Retomada em 2026-12-08: smoke integrado passou online e offline; dois terminais em janelas
distintas passaram. O bloqueio ACL da integração LSP motivou o canal IPC aprovado na ADR 006;
diagnósticos offline passaram; isolamento nativo e navegação LSP offline aguardam validação.
T047 e T048 foram consolidadas em 2026-12-11; T050 foi concluída com o aceite do proprietário.
Ver [evidência desktop](poc/evidence/desktop.md) e [relatório](poc/results.md).

Retomada em 2026-12-14: G02 e I01–I07 foram aceitas no escopo documentado; a medição de memória
do auxiliar usa RSS/PSS amostrados pelo PID exato. O painel Git separa staged/unstaged/não
rastreados/conflitos (G03), e o histórico paginado do HEAD com grafo, merges e cursor isolado
passou testes e smoke desktop Fedora (G04, ADR 011). Ver
[evidência G04](poc/evidence/git-history.md) e [evidência de isolamento](poc/evidence/git-isolation.md).

| Etapa | Entrega                                                  | Estado                                                                                                                                                                                                              |
| ----- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 0     | Documentação e PoC Fedora                                | T001–T050 concluídas; aceite do proprietário registrado em 2026-12-14                                                                                                                                               |
| 1     | Fundação Tauri/Rust/Vue, layout, IPC, Monaco e workspace | Avanço incremental autorizado após T050; escopo completo do MVP ainda não concluído                                                                                                                                 |
| 2     | PHP LSP e navegação                                      | T019–T023 concluídas; 80/80 required passaram; limitações Eloquent/Facade documentadas                                                                                                                              |
| 3     | Pesquisa, sessões, atalhos e configurações               | US3 em andamento: T033–T042 concluídas nos serviços/componentes; smokes desktop T047 concluídos com limitações registradas                                                                                          |
| 4     | Terminal, Git e comandos                                 | Terminal e Git integrados; G02/I01–I07 aceitos nas condições documentadas; G03/G04 validados no Fedora; G05.1–G05.4 passaram; G05.5 aceita pelo proprietário em 2026-12-16 no escopo da ADR 013 |
| 5     | IA, prompts por projeto, resumo e commit                 | T043–T046 concluídas com mock local; smokes desktop T047 concluídos com limitações registradas                                                                                                                      |
| 6     | Segurança, testes, desempenho, RPM                       | US4, instrumentação, T049 e consolidação T048 concluídas; limitações e comparação dispensada documentadas; T050 aceita; RPM futuro                                                                                  |
| 7     | ArP v0.1.0 — primeira versão pessoal utilizável          | Pendente                                                                                                                                                                                                            |

O marco MVP foi encerrado por decisão do proprietário; R01–R10 permanecem no catálogo, com itens não demonstrados pendentes ([ADR 027](decisions/027-encerramento-marco-mvp.md)). V2: Composer avançado, Docker, estrutura avançada de símbolos, histórico Git avançado, resolução de conflitos além do escopo G05.5, revisão/edição IA, backup/sincronização de preferências e multi-root. V3: Xdebug, banco de dados, HTTP client, plugins externos, agentes de programação, autocomplete generativo, Windows/macOS validados. Não prometer datas antes de PoC. Atualizar estados com evidências.

## Piloto 003 · dezembro de 2026

A rodada integra alvo PHP/Laravel por pasta, menus, shell da conta, altura do terminal e a marca aprovada. [Fila e evidências](../specs/003-melhorias-piloto/tasks.md)

## Piloto 004 e 005 · 18/12/2026

A 004 trouxe sugestão de commit pelo Claude Code ou Codex da conta (ADR 021) e Pull/Push pelo rodapé (ADR 022). A validação posterior de fetch por SSH/HTTPS usou servidores e credenciais sintéticos em loopback; serviços e contas de terceiros não foram testados. [Fila 004](../specs/004-ia-e-git-rapido/tasks.md) · [Evidência](evidence/012-fedora-1-0.md)

A 005 lembra a confiança por pasta (ADR 023), embute a busca sem ripgrep (ADR 024), leva o Git para a direita com ícones e põe ícones e esmaecimento na árvore (ADR 025). [Fila 005](../specs/005-confianca-busca-git-arvore/tasks.md)

Depois disso, o título da janela passou a mostrar `branch · pasta — ArP`, e o lançador associa o ícone no GNOME. Em 21/12/2026, o proprietário relatou não ter encontrado bloqueios no piloto e autorizou seguir; há melhorias ainda não especificadas. [Relato](evidence/002-ide-diaria.md). A etapa 7 continua pendente. Fetch e descarte integram a fila 009; operações de arquivo na árvore, hover, estrutura PHP e autosave ainda requerem triagem individual e decisão de prioridade.

## Piloto macOS Apple Silicon · proposta

O proprietário solicitou um teste completo com um colega, usando GitHub e sem conta Apple Developer; em 22/12/2026 escolheu pré-release pública quando validada. O workflow de diagnóstico ARM64 foi executado no GitHub e apontou falhas de compilação; parte dos metadados ainda não foi informada. A portabilidade e o pacote não foram implementados ou validados; decisões e etapas estão no [plano do piloto macOS](tasks/002-piloto-macos.md) e na [evidência do diagnóstico](evidence/007-diagnostico-macos.md).

A [ADR 026](decisions/026-piloto-macos.md) foi aprovada pelo proprietário. O primeiro [experimento de descritores](evidence/008-macos-descritores.md) passou no Fedora e no runner macOS, demonstrando também limites que ainda exigem solução; portabilidade e segurança no Mac ainda não foram validadas.

Uma segunda rodada testou hardlinks concorrentes e a [prova de XPC](evidence/009-macos-xpc.md) no runner macOS: leitura pelo descritor passou e os acessos experimentais por caminho e rede local foram recusados. Ainda falta validar Git real, snapshots e os demais limites de contenção.

Em uma rodada posterior, o auxiliar listou a branch de um bundle Git sintético no runner macOS; a [evidência XPC](evidence/009-macos-xpc.md) distingue esse resultado da leitura segura de repositórios reais, ainda não validada.

O log completo identificou que os executáveis Git diretos das ferramentas Apple passaram no sandbox, mas o wrapper `/usr/bin/git` falhou. A distribuição de um Git compatível continua em análise para que o piloto não dependa de instalação manual.

Uma prova posterior compilou Git reduzido para ARM64 e o executou dentro do XPC no runner macOS com bundle sintético. HTTPS, dependências e licenças completas e o uso em repositórios reais permanecem pendentes. [Evidência](evidence/011-macos-git-empacotado.md).

O [plano 008](../specs/008-piloto-macos-completo/plan.md) e a [fila](../specs/008-piloto-macos-completo/tasks.md) organizam a portabilidade completa e o instalador. Os portões de segurança e as validações no Mac real continuam abertos; a fila não representa funcionalidades implementadas.

## ArP 1.0 Fedora · planejamento 009

Em 22/12/2026, o proprietário definiu Git completo e IA para mensagens de commit e chat contextual como foco da 1.0, com configuração inicial e posterior de Codex e Claude Code. Fedora vem primeiro; o piloto macOS segue separado. O encerramento do marco MVP foi registrado na ADR 027 e na constituição, sem afirmar implementação de todos os requisitos R01–R10. [Especificação](../specs/009-fedora-git-ia-1-0/spec.md) · [plano](../specs/009-fedora-git-ia-1-0/plan.md) · [tarefas](../specs/009-fedora-git-ia-1-0/tasks.md).

O proprietário priorizou **fetch** (T006–T008) e escolheu a direção de Git e SSH do
sistema em projetos confiáveis, com os riscos registrados na ADR 045. Implementação
e validações da US1 foram aceitas pelo proprietário na T064, com os limites da atualização
de 30/12 acima; isso não encerra as demais histórias. Seleção parcial, descarte/stash,
histórico, configuração e recursos de IA continuam na fila. Itens originais não demonstrados
serão relacionados a evidências e priorizados individualmente, sem inclusão automática na 1.0.
A relação entre v0.1.0, 1.0 e RPM ainda precisa de decisão. [Triagem e decisões](tasks/003-fila-e-jamirx.md).

O **JamirX** é uma frente planejada de cliente externo para testar funcionalidades pela
interface e produzir avaliações críticas. Seu piloto, tecnologia e eventual repositório separado
ainda precisam ser definidos; a implementação completa não bloqueia automaticamente as demais
entregas. [Planejamento inicial](tasks/003-fila-e-jamirx.md).
