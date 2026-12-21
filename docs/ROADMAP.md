# Roadmap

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

MVP inclui todos os requisitos R01–R10. V2: Composer avançado, Docker, estrutura avançada de símbolos, histórico Git avançado, resolução de conflitos além do escopo G05.5, revisão/edição IA, backup/sincronização de preferências e multi-root. V3: Xdebug, banco de dados, HTTP client, plugins externos, agentes de programação, autocomplete generativo, Windows/macOS validados. Não prometer datas antes de PoC. Atualizar estados com evidências.

## Piloto 003 · dezembro de 2026

A rodada integra alvo PHP/Laravel por pasta, menus, shell da conta, altura do terminal e a marca aprovada. O aceite de uso diário depende do relato do piloto. [Fila e evidências](../specs/003-melhorias-piloto/tasks.md)

## Piloto 004 e 005 · 18/12/2026

A 004 trouxe sugestão de commit pelo Claude Code ou Codex da conta (ADR 021) e Pull/Push pelo rodapé (ADR 022). Falta validar remoto real por SSH e HTTPS. [Fila 004](../specs/004-ia-e-git-rapido/tasks.md)

A 005 lembra a confiança por pasta (ADR 023), embute a busca sem ripgrep (ADR 024), leva o Git para a direita com ícones e põe ícones e esmaecimento na árvore (ADR 025). [Fila 005](../specs/005-confianca-busca-git-arvore/tasks.md)

Depois disso, o título da janela passou a mostrar `branch · pasta — ArP`, e o lançador associa o ícone no GNOME. A etapa 7 continua pendente: o relato do piloto definirá a próxima spec entre as lacunas do MVP (operações de arquivo na árvore, hover e estrutura PHP, autosave, fetch e descarte Git, entre outras).
