# Inventário de evidências · US1 Git diário e remoto

**Data:** 2026-12-29. **Referência Git:** HEAD `368e84ae8c6977878b89befd24038ad16694c344`, branch `003-melhorias-piloto`, com alterações locais e arquivos não rastreados, inclusive Git e testes; o hash sozinho não identifica esta árvore. A tabela inicial preserva o inventário de 29/12; as seções datadas abaixo registram atualizações, sem constituir aceite da US1. O plano está em [US1](../../specs/009-fedora-git-ia-1-0/us1-git-diario/plan.md).

## Estado por operação

| Operação | Evidência ou teste localizado | Limite e próxima verificação |
| --- | --- | --- |
| Status, diff, stage/unstage por arquivo | `service_runs_status_diff_staging_and_commit` passou nesta rodada; teste adicional `status_diff_stage_unstage_and_commit_report_expected_local_state` localizado em [git.rs](../../src-tauri/tests/git.rs); comparação e escopo em [módulo Git](../modules/GIT.md). | Confrontar cenários, estado de erro e preservação de alterações com T051/T054. |
| Commit | `service_runs_status_diff_staging_and_commit` e `commit_identity_uses_local_then_global_without_global_hooks` passaram nesta rodada; política em [ADR 044](../decisions/044-identidade-commit.md). | Identidade ausente e efeitos em caso de falha ainda devem ser conferidos em T051. |
| Pull e Push | A suíte local e as regressões ampliadas de upstream passaram nesta rodada, incluindo ausência de upstream, conflito e rejeição de push; ver matriz abaixo e [ADR 022](../decisions/022-git-remoto-do-projeto.md). | A cobertura SSH/HTTPS real e sintética permanece para T058. A política difere da de Fetch. |
| Fetch · serviço | Nove testes existentes `fetch_upstream_` passaram nesta rodada, detalhados abaixo; cobrem refs, restrições, confiança e cancelamento em fixtures. | Transporte sintético autorizado e prazo integral foram ignorados nesta execução. Não demonstra SSH ou serviço remoto real; T006–T008 permanecem abertas. |
| Fetch · interface/IPC | [Evidência 012](012-fedora-1-0.md) registra desktop anterior. Nesta rodada passaram testes IPC, componentes e o [teste desktop](../../tests/desktop/git-status-bar.spec.ts) com build atualizado, conforme registro abaixo. | Leitor de tela e acessibilidade automatizada não foram validados; transporte real e aceite permanecem pendentes. |
| SSH/HTTPS | [Evidência 012](012-fedora-1-0.md) registra sete cenários SSH sintéticos e teste anterior SSH/HTTPS em loopback. | Não demonstra a configuração SSH da conta; validar cobertura por operação e autorização em T057–T060. |

## Regressão Fetch executada nesta rodada

Execução em `/home/piterortiz/dev/ArP` por Python `subprocess`, com `HOME`, `XDG_CONFIG_HOME`, `XDG_DATA_HOME` e `XDG_CACHE_HOME` apontando para diretório temporário; `CARGO_HOME` e `RUSTUP_HOME` mantidos para usar o cache local. Fixtures Git são temporárias e os testes de cancelamento usam apenas servidor local em `127.0.0.1`. O comando executado foi:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git fetch_upstream_ -- --test-threads=1
```

**Resultado:** 9 passaram, 0 falharam, 2 ignorados, 52 filtrados; 2,46 s de execução dos testes. Ignorados: `fetch_upstream_authorized_loopback_transport` (requer fixture e autorização específica) e `fetch_upstream_full_production_deadline_collects_process` (prazo integral). A bateria incluiu testes de conexão local interrompida, revogação, upstream ausente, destino recusado e preservação de trabalho no fetch. O teste `fetch_operation_cancel_is_scoped_to_its_window_and_workspace` não corresponde ao filtro e não foi executado nesta rodada. A duração integral e cenários autorizados têm resultados históricos separados na [evidência 012](012-fedora-1-0.md); não foram repetidos aqui.

## Seis regressões locais adicionais

Com o mesmo isolamento de HOME/XDG e Cargo offline, foram executados individualmente, com `--exact --test-threads=1`, os testes abaixo de `src-tauri/tests/git.rs`. Cada execução usou `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git NOME -- --exact --test-threads=1`.

- `service_runs_status_diff_staging_and_commit`: passou.
- `commit_identity_uses_local_then_global_without_global_hooks`: passou.
- `service_syncs_local_remote_and_preserves_commit_when_push_fails`: passou.
- `service_reports_merge_conflict_and_preserves_local_commit`: passou.
- `upstream_head_pull_and_push_follow_the_branch_upstream_without_force`: passou.
- `upstream_sync_explains_detached_head_and_missing_upstream`: passou.

São seis cenários de serviço em fixtures locais, não evidência de cobertura completa de T051–T052, UI ou transporte remoto real.

## Matriz de Pull e Push por upstream · remoto bare local

| Cenário | Resultado e estado observado na fixture |
| --- | --- |
| Pull com avanço remoto | `upstream_head_pull_and_push_follow_the_branch_upstream_without_force`: HEAD igual à ref remota e conteúdo recebido igual no índice e no disco. |
| Push aceito | Mesmo teste: ref remota igual ao HEAD; HEAD, bytes do índice e arquivo local preservados pela operação. |
| Push rejeitado por divergência | Mesmo teste: erro explícito e ref remota preservada; outro teste de commit e push confirma preservação do commit local em caso de sucesso parcial. |
| Upstream ausente ou HEAD destacado | `upstream_sync_explains_detached_head_and_missing_upstream`: erro explícito para Push sem upstream e Pull com HEAD destacado. |
| Pull com conflito textual | Nova regressão `upstream_pull_reports_conflict_and_preserves_local_commit`: erro e indicação de possível alteração, HEAD local preservado, índice em estado de conflito e marcadores com ambos os conteúdos no disco. |

As duas últimas regressões de sucesso/confirmação e conflito por upstream foram executadas após sua inclusão, junto às demais com o filtro `upstream_`: **13 passaram, 0 falharam, 2 ignorados e 50 filtrados**. Comando: `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git upstream_ -- --test-threads=1`, com HOME/XDG temporários e fixtures locais. Os dois ignorados são o transporte autorizado e o prazo integral de Fetch. A bateria não valida SSH/HTTPS externos.

## Suíte local e interface · continuação em 2026-12-29

Foi executado `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git -- --test-threads=1`, com HOME e XDG temporários e fixtures descartáveis: **60 passaram, 0 falharam e 3 foram ignorados** em 39,61 s. Os ignorados são a fixture SSH/HTTPS autorizada, a prova integral de 120 s e a medição de histórico. A suíte inclui comparação staged/unstaged entre HEAD, índice e disco; identidade de commit ausente; serialização entre janelas; Pull/Push local, rejeição, conflito e upstream ausente; e testes de Fetch. Os testes de serviço não demonstram todos esses resultados pela interface.

Foi acrescentada `stage_and_unstage_preserve_other_files_and_fail_on_locked_index` em `src-tauri/tests/git.rs`: a fixture verifica que o conteúdo staged e unstaged de outro arquivo é preservado, e que uma tentativa com `index.lock` retorna erro sem modificar o índice, o lock ou os arquivos de trabalho. O teste isolado passou. A suíte de 60 testes acima foi executada antes da adição desse caso; não se deve relatar 61 como uma única execução.

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib ipc::tests -- --test-threads=1` passou 4 testes, incluindo autorização de Fetch por janela/confiança e resposta obsoleta após revogação. `npx --no-install vitest run tests/unit/git.spec.ts tests/unit/git-status-bar.spec.ts` passou 19 testes em dois arquivos. O primeiro `cargo fmt --check` apontou formatação do teste novo; após formatação, a verificação passou.

Na comparação com a seção ADR 045 da evidência 012, os cenários descritos permanecem representados no teste desktop atual, mas a evidência anterior não registra identidade completa da árvore e há alterações locais significativas em Git, IPC, componentes e testes desde HEAD. Assim, sua correspondência exata com esta árvore não foi estabelecida e o desktop foi repetido conforme abaixo.

## Desktop de sincronização · continuação em 2026-12-29

O build `CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked` passou em 5m02s, incluindo typecheck; o Vite avisou sobre chunks superiores a 500 kB. O executável de release produzido tinha SHA-256 `123108d21d4d6ae75325bb6537bdff801023bbef7bded9223d34b0627f051329`. O HEAD permanece o indicado acima, com árvore de trabalho modificada; o hash do executável identifica o artefato exercitado, não todas as fontes.

Uma fixture criada por `python3 scripts/poc/prepare-manual-demo.py` foi usada com HOME/XDG temporários, `ARP_DESKTOP_SESSION` e `bash scripts/poc/run-desktop-isolated.sh tests/desktop/git-status-bar.spec.ts <repo-demo>`. A rede e os processos ficaram em namespaces privados, com D-Bus e portal simulados. **Resultado: 1 teste passou**, cobrindo Push do rodapé, Fetch do painel, Pull, branch sem upstream e revogação de confiança durante Fetch em conexão HTTPS local sintética. A fixture foi removida ao término. O ambiente registrou falha de montagem GVfs, avisos de processos filhos do D-Bus e falha de acesso ao barramento AT-SPI. O teste não valida leitor de tela, autenticação SSH real ou comportamento de serviço externo.

## Feedback visual de sincronização · 2026-12-29

Fetch, Pull e Push passaram a compartilhar o estado entre rodapé e painel: o botão ativo apresenta loading e, após sucesso, check verde por três segundos seguido de animação de saída. Outra sincronização cancela o check anterior; os controles de sincronização e as ações do painel que dependem do estado ocupado ficam bloqueados durante a execução, com cancelamento disponível. Erros e aviso de reescrita de refs permanecem visíveis. O progresso é anunciado em região acessível e a animação respeita movimento reduzido.

`npm run test:unit` passou 151 testes em 26 arquivos, com um caso marcado como todo; jsdom informou que `HTMLCanvasElement.getContext()` não está implementado. Os testes específicos de Git cobrem timer, substituição por nova ação, bloqueio entre painel e rodapé, falha e resposta incompatível. `npm run lint`, `npm run typecheck`, `npm run format:check` e `git diff --check` passaram.

`CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked` passou; Vite avisou sobre chunks maiores que 500 kB. `tests/desktop/git-status-bar.spec.ts` passou em fixture local e ambiente isolado, verificando os checks no Push/Pull do rodapé e no Fetch do painel. Houve aviso inicial transitório de conexão do driver, falha de montagem GVfs e falha de acesso ao barramento AT-SPI; leitor de tela não foi validado. A fixture descartável foi removida. Não foi usado o repositório real do proprietário.

## Pendências e divergências

### Execução T054 · isolamento e estado · 2026-12-29

O registro `WorkspaceRegistry::get` vincula a identidade à janela. O serviço exige
confiança e serializa pelo dispositivo/inode da raiz. A execução encontrou dois pontos
que aplicavam a geração de confiança apenas a parte das requisições/respostas: a espera
na fila e a entrega IPC. A correção estende a recusa de geração divergente às operações
comuns e a autorização da entrega aos demais resultados de sucesso. Erros existentes
são preservados; sucesso mutável recusado na entrega informa possível alteração.

| Cenário | Evidência executável |
| --- | --- |
| ID de workspace de outra janela | `service_denies_untrusted_cross_window_and_unsafe_paths`, ampliado para status, diff, stage/unstage, commit e sincronização; dois repositórios e índices preservados. |
| ID de operação e cancelamento cruzados | `operation_ids_cannot_cross_window_or_workspace_boundaries`, incluindo workspace errado sob o mesmo rótulo; operação do dono continua acessível. |
| Revogar e conceder confiança novamente | `fetch_success_is_stale_after_trust_is_revoked_and_granted_again`, ampliado para respostas comuns e execução com geração capturada antiga; testes existentes de Fetch enfileirado e revogação permanecem na suíte. |
| Resultado obsoleto na interface | Três regressões de `STALE`, `UNTRUSTED` e `UNAUTHORIZED` no rodapé: sem loading persistente nem check de sucesso; erro visível. |
| Alteração externa após status | `whole_file_stage_uses_live_content_after_status_snapshot` demonstra stage sobre conteúdo vivo. A [ADR 046](../decisions/046-revalidacao-visao-git.md) propõe uma decisão de contrato; a garantia de rejeição geral ainda não existe. |

Os controles existentes de sessões de comparação e branches revalidam revisões próprias;
isso não permite extrapolar a mesma garantia para stage/unstage por arquivo inteiro.
T054 permanece aberta até decisão e validação da política descrita na ADR 046.

- A ADR 045 permite configurações Git/SSH de projeto confiável que podem influenciar destino e executar comandos; as restrições de Pull/Push seguem a ADR 022. Não presumir isolamento nem rollback.
- O inventário inicial de `docs/modules/GIT.md`, a tabela T005 de `specs/009-fedora-git-ia-1-0/contracts/interface.md` e `scripts/poc/fetch-loopback/README.md` descrevem Fetch como bloqueado. Essa descrição histórica conflita com a ADR 045 e a seção mais recente da evidência; reconciliar por T062 após revisão do código, sem apagar histórico.
- A busca anterior não encontrou testes sintéticos de Pull/Push por SSH ou HTTPS; a fixture de Fetch é somente leitura. Posteriormente o proprietário relatou sucesso do roteiro manual pelo ArP com o repositório de teste, incluindo Push com mensagens de progresso e sucesso; ver [relato](012-fedora-1-0.md). Não houve observação independente nem detalhes de versão ou commit final. A [matriz de transporte](../../specs/009-fedora-git-ia-1-0/us1-git-diario/validacao-transportes.md) distingue testes e lacunas.
- A publicação inicial da fixture foi feita pela CLI Git e não testou o ArP. O relato posterior é evidência manual positiva, mas erros de autenticação/host, HTTPS, acessibilidade e aceite integral da US1 permanecem pendentes.

### Resultados executados da T054

- `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git -- --test-threads=1`: 62 passaram e 3 ignorados; HOME/XDG temporários. Foi antes das últimas ampliações de teste.
- `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ipc -- --test-threads=1`: 6 passaram, incluindo o cancelamento por workspace errado.
- `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib ipc::tests -- --test-threads=1`: 4 passaram, incluindo respostas e geração antiga ampliadas.
- As regressões `whole_file_stage_uses_live_content_after_status_snapshot`, `service_denies_untrusted_cross_window_and_unsafe_paths` e `fetch_upstream_rejects_a_queued_request_after_trust_is_regranted` passaram separadamente após as ampliações. A última cobre Fetch, status, Pull e Push enfileirados após revogação/reconcessão.
- `npx --no-install vitest run tests/unit/git.spec.ts tests/unit/git-status-bar.spec.ts`: 27 passaram.
- `cargo clippy --manifest-path src-tauri/Cargo.toml --offline --locked --all-targets -- -D warnings`, formato Rust, lint frontend e `git diff --check` passaram. Testes ampliados posteriormente foram formatados e executados separadamente.
- Build release offline passou, incluindo typecheck, com aviso de chunks grandes do Vite.
- `two-workspaces.spec.ts` e `git-status-bar.spec.ts` passaram com duas fixtures locais, HOME temporário, portal/D-Bus e rede isolados. A primeira adiciona recusa `UNAUTHORIZED` de status com ID do workspace da outra janela; a segunda mantém o caso de revogação durante Fetch. Avisos GVfs/AT-SPI continuam como limitação de acessibilidade. Fixtures removidas ao final.

T065–T072 e a consolidação T074–T075 foram executadas; T073 está parcial. A ADR 046 exige decisão sobre mudança de contrato para concluir a garantia de estado observado. Esta rodada não alterou credenciais nem usou remoto externo.


### ADR 046 aprovada e primeira fatia implementada · 2026-12-29

O proprietário aprovou a direção. Stage/unstage pela interface agora exigem a revisão
opaca emitida no status; as variantes legadas são recusadas no IPC. A demonstração
anterior de stage sobre estado vivo permanece válida somente para a API Rust interna,
não é mais o caminho disponível ao frontend. O registro de decisões e limites está na
[ADR 046](../decisions/046-revalidacao-visao-git.md).

A suíte Git passou 65 testes e ignorou três especiais; quatro testes de `ipc::tests`
passaram. Os testes observados cobrem mudança externa de conteúdo, índice e HEAD,
reutilização, confiança revogada/restaurada e limpeza de workspace. A suíte completa
frontend passou 154 testes com um todo antes da última regressão; a bateria final de
Git frontend passou 28, incluindo envio do token e bloqueio após STALE.
Clippy, lint, typecheck, formatação e build offline passaram. O build apresentou o
aviso conhecido de chunks grandes do Vite.

O desktop `git-sync.spec.ts` foi ampliado e passou: mudança externa após status,
recusa e preservação dos bytes do índice, atualização, stage com revisão nova e unstage.
Também preservou o fluxo de commit/sincronização com bare local. Usou fixture, HOME,
D-Bus e rede isolados, com seletor simulado. Houve avisos de GVfs/AT-SPI, conexão
transitória do driver e referência DOM obsoleta recuperada pelo WebDriver. Leitor de
tela não foi validado. Fixture removida; nenhum remoto externo foi usado.

T054/T073 concluídas no escopo validado de janela/confiança e da primeira fatia
observada de stage/unstage regular. A captura é conservadora e tem limites explícitos;
não há garantia de atomicidade contra alterações posteriores à última conferência,
nem extensão automática do token a commit, comandos remotos ou seleção parcial.


Verificações finais: 155 testes frontend passaram, com um todo. As duas regressões
`observed_` passaram na revisão final, incluindo captura acima do limite com status
visível, diagnóstico e ausência de token. Nenhuma via legada de fallback é exposta
pelo IPC. Os testes Rust especiais de transporte, prazo integral e medição continuam
ignorados na suíte geral e não foram usados como evidência dessa fatia.


### T055 concluída · 2026-12-30

Ampliadas as provas de cancelamento e revogação para Fetch, Pull e Push; a suíte Git
passou 66 testes com três especiais ignorados. A prova explícita de prazo integral
executou as três operações em paralelo e passou em 120,19 s, exigindo erro de timeout,
possível alteração e fechamento de conexão em cada caso. Serialização por raiz,
cancelamento de espera e independência de outro repositório passaram em teste ampliado.
Também passaram seis testes IPC e quatro do registro de operações, incluindo coleta de
grupo com descendentes. Clippy, formato e diff check passaram. Sem mudança de serviço
em produção. Detalhes, comandos e diferença entre watchdog IPC e timeout direto em
[evidência 012](012-fedora-1-0.md).


### T056 concluída · 2026-12-30

Corrigidos alerta de falha de solicitação de cancelamento e aviso de possível alteração
para Pull/Push. Acrescentada matriz de TIMEOUT/CANCELLED e resposta tardia; o backend
não distingue todas as causas de CANCELLED e a interface comunica essa incerteza.
Suíte frontend: 163 passaram, um todo. Typecheck, lint, formatação e build passaram.
Desktop com fixture local passou: navegação Tab e foco visível, Enter/Espaço nas ações,
cancelamento de conexão parada sem falso sucesso e revogação pelo IPC. Houve avisos
GVfs/AT-SPI; leitor de tela não validado. A primeira execução de testes revelou uma
expectativa incorreta de evento após desmontagem e mock de editor incompleto, ambos
corrigidos antes da repetição aprovada. Detalhes em [evidência 012](012-fedora-1-0.md).


### T057 concluída · 2026-12-30

README da fixture Fetch reconciliado com a ADR 045 e com a autorização vigente.
Prévia, compilação Python e isolamento passaram. A execução completa autorizada
passou dez cenários do serviço: sete SSH (host, chave, precedência local e agente
sintético) e três HTTPS (credencial ausente, válida e recusada), com código zero.
Somente loopback e dados temporários, sem credenciais reais ou serviços externos.
Não houve mudança de produção. Não cobre desktop nem Pull/Push; estes transportes
continuam na T058. Resultados e limites em [evidência 012](012-fedora-1-0.md).


### T058 concluída · 2026-12-30

Criados o teste especial de PullUpstream/PushUpstream em `src-tauri/tests/git.rs` e a
[fixture independente de escrita](../../scripts/poc/sync-loopback/README.md), conforme
ADR 022. Passaram 18 cenários do serviço: oito SSH e dez HTTPS, com sucesso, conflito
no Pull, Push rejeitado, host desconhecido, autenticação ausente/recusada e TLS inválido.
Refs, HEAD, índice e arquivos foram conferidos conforme cada resultado. Nenhuma mudança
na política ou código de produção, nenhum serviço externo ou credencial real.

A primeira execução passou os testes, mas revelou BrokenPipe no servidor na recusa de
TLS; a fixture passou a contabilizar somente essas desconexões esperadas no cenário
de CA inválida e a falhar para exceções inesperadas. A repetição passou os 18 casos,
contabilizou duas desconexões esperadas e nenhum erro inesperado. As duas rodadas
confirmaram remoção dos temporários e ausência de outros processos visíveis no
namespace, exceto o roteiro e supervisores.

Regressão Git: 66 passaram e quatro especiais ignorados, em 58,61 s. Clippy all-targets,
formato Rust e compilação Python passaram. O teste especial de transporte Pull/Push foi
executado explicitamente nesta prova; ignorado na suíte geral não significa não executado.
Os especiais de Fetch, prazo integral e medição não foram repetidos. Desktop não repetido.
Comandos, hashes e limites em [evidência 012](012-fedora-1-0.md).

O item amplo da checklist sobre formatos/operações avançadas segue aberto; houve
solicitação explícita do proprietário para prosseguir nesta fatia definida pela ADR 022.
T059–T060 continuam responsáveis pelo ambiente SSH real, sem extrapolar loopback para
conta ou serviço externo. A finalização e o aceite integral da US1 continuam pendentes.


### T059 concluída · preparação SSH real · 2026-12-30

O proprietário solicitou concluir a próxima parte. Preparado o
[roteiro concreto da T060](../../specs/009-fedora-git-ia-1-0/us1-git-diario/validacao-ssh-real.md),
com alvo `github.com/piterog/test_arpi`, conta, caminhos, conteúdo exato, duas mensagens
propostas de commit, sequência de ações pelo ArP, limites, parada e limpeza.

Consultas SSH somente de leitura, usando a configuração existente da conta, BatchMode,
StrictHostKeyChecking e ConnectTimeout=10: `git ls-remote --exit-code` limitado à main
retornou `e12f0f4e120b12acf60b635619e77e1c7a6175f6`; `ssh -T git@github.com` confirmou `piterog`
e retornou 1, código esperado da resposta de autenticação sem shell do GitHub.
Não houve modificação de credenciais ou de known_hosts. Essas consultas não são
execução das operações de sincronização pelo ArP.

Os dois clones históricos foram encontrados limpos e em `e12f0f4e120b12acf60b635619e77e1c7a6175f6`,
contendo somente `teste-arp.txt`. Permaneceram intactos. Criada dupla independente em
`/tmp/arp-us1-ssh-ocobl1qm`: `principal` e `secundario`, com main/origin/main,
três commits e somente o caminho sintético no histórico alcançável conferido. A raiz
é privada 0700 e contém manifest fora dos clones. Ambos foram comparados com a ref
remota consultada; o principal recebeu somente o arquivo novo `validacao-ssh-arp.txt`
com a prévia exata da etapa 1, sem stage, commit ou Push. O secundário permanece limpo.

A fixture foi conservada para T060. A limpeza futura está delimitada à raiz nova,
após encerramento e conferência do estado; os clones históricos e o remoto não são
removidos automaticamente. Nenhum envio foi feito nesta rodada. O roteiro prevê ações
de commit e Push iniciadas pelo proprietário no ArP ou explicitamente autorizadas
para execução assistida com o conteúdo concreto revisado. Não há aprovação presumida
de resultado da T060, nem aceite da US1. A visibilidade do remoto não foi inferida.

Verificações desta etapa: identidade da conta via SSH, ref remota, branch/upstream,
HEAD, status, caminhos/arquivos do histórico e preparação da prévia. Não houve mudança
no código do aplicativo; as suítes Rust/frontend e o desktop não foram repetidos.


### T060 concluída · SSH real pela interface · 2026-12-30

Após autorização explícita do proprietário para os dois commits e envios delimitados,
passou o [teste desktop opt-in](../../tests/desktop/git-ssh-real.spec.ts), em 50,7 s,
operando o release de SHA-256 `65df1677ea1cb69e95ea56b7c251123172547087f4ef04fd5adb292f0e2af6ac`.
Stage/revisão/Commit, dois Push, dois Fetch e dois Pull foram feitos pela interface.
CLI só conferiu estado e alvo. A conta GitHub existente foi usada sem alterar credenciais;
identidade dos commits foi sintética e local aos clones descartáveis.

Foram publicados `119a865d9903e879caceadbb245ffbf690c47cd2` e `041f91094969be34ba369d4ccffd95b375a5a0cb` em
`piterog/test_arpi`, main, contendo somente o novo `validacao-ssh-arp.txt` aprovado.
As seis sincronizações verificaram loading, bloqueio dos três botões, check e sua saída.
Fetch preservou HEAD/índice/disco nos dois sentidos; Pull recebeu o conteúdo exato.
A conferência final confirmou ambos os clones limpos, HEAD/origin/main e ref remota
no segundo commit, sem force e sem alteração dos clones históricos.

Typecheck, ESLint, Prettier do teste e compilação Python passaram. Persistidos
[eventos](assets/us1-ssh-real/result.json) e capturas selecionadas na evidência 012.
Avisos de driver/portal/GVfs/AT-SPI foram registrados; leitor de tela não validado.
Aplicativo conhecido, driver/perfil e portal encerrados; a fixture limpa foi conservada.
Sem repetição de suíte Rust/build, pois a mudança foi no harness e na documentação.
T061–T064 e aceite US1 permanecem abertos. Detalhes e limites em
[evidência 012](012-fedora-1-0.md).


### T061 concluída · revisão de lacunas demonstradas · 2026-12-30

Confrontados o contrato US1, as ocorrências T051–T060 e os caminhos atuais do serviço,
IPC e interface. **Não foi identificada falha funcional demonstrada ainda pendente de
correção nesse recorte.** As correções ocorreram nas tarefas anteriores e permanecem
no código; esta revisão não introduziu alteração de produção, contrato ou ADR.
Não se conclui ausência geral de bugs nem aceite integral da história.

| Ocorrência revisada | Situação atual e decisão |
| --- | --- |
| Stage sobre conteúdo vivo após status e resposta sob confiança antiga (T054) | Tratadas pela ADR 046 aprovada e revalidação de geração na fila/entrega. O frontend envia stageObserved/unstageObserved e não usa a API Rust legada. Duas regressões observed_ e a entrega IPC foram conferidas e repetidas nesta revisão. |
| Falha/possível alteração em Pull/Push e erro ao solicitar cancelamento (T056) | Aviso preservado para as três sincronizações; cancelamento recusado mantém loading até resposta real. Matriz TIMEOUT/CANCELLED e recusa de confiança permanecem nas regressões frontend repetidas. |
| Expectativa de evento após desmontagem e mock de editor incompleto (T056) | Correções de teste já registradas; não constituem uma falha de produção ainda aberta. Suíte completa frontend passou posteriormente na T056. |
| BrokenPipe no servidor de fixture com certificado recusado (T058) | Tratado no harness: desconexão esperada somente no caso de CA inválida; exceções inesperadas invalidam a rodada. Repetição dos 18 casos já registrada, sem erro inesperado. Não exige mudar a política do produto. |
| Evidência ausente de Pull/Push autenticados (T058) e de SSH real pelo ArP (T060) | Lacunas de validação preenchidas pelos 18 casos sintéticos e pelo desktop real com dois commits/Push e duas rodadas Fetch/Pull. Não extrapolar para HTTPS real ou configurações não exercitadas. |
| Fetch descrito como bloqueado no inventário/contrato antigo | Divergência documental ainda existente e explicitamente atribuída à T062. Não é uma falha nova do comando implementado. O README de loopback já foi atualizado na T057. |
| Watchdog e serviço podem produzir CANCELLED ou TIMEOUT; mutação pode preceder falha | Limite já registrado nas T055/T056 e tratado sem atribuir causa não informada nem prometer rollback. Não modificar o contrato para inventar diagnóstico. |
| Corrida após última revalidação, limites de captura e confiança em configurações | Limites das ADRs 045/046, não garantias de atomicidade ou sandbox. Preservados, sem extensão da revisão observada a commit/remotos. |
| Avisos GVfs/portal/AT-SPI, leitor de tela e medições amplas | Permanecem limitações da evidência. Teclado foi validado na T056; consolidação de verificações/desempenho fica na T063, e aceite no proprietário pela T064. Não declarar acessibilidade completa. |

Identidade: SHA-256 de `src-tauri/src/services/git.rs` e `src-tauri/tests/git.rs`
conferidos iguais aos da T058; executável release igual ao registrado na T060.
As provas autenticadas e o desktop não foram repetidos, pois não houve nova alteração
nesses caminhos nem falha que justificasse novos envios ao GitHub.

Regressões efetivamente repetidas nesta revisão:

```sh
npx --no-install vitest run tests/unit/git.spec.ts tests/unit/git-status-bar.spec.ts
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git observed_ -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib ipc::tests -- --test-threads=1
```

Resultados: **36 testes frontend**, **duas regressões observed_** (68 filtradas) e
**quatro testes do filtro ipc::tests** (116 filtrados) passaram, sem falhas ou ignorados.
O último filtro inclui três casos de Git e um caso existente de preferência de IA;
não foi criada nem alterada funcionalidade de IA. Rust executado com HOME/XDG temporários
e cache Cargo/Rustup preservado, offline. São verificações pontuais, não repetição da
suíte inteira nem substituição da T063.

T061 concluída como revisão das falhas demonstradas e confirmação das correções já
existentes, sem patch de produção adicional. Próxima etapa: reconciliar documentação
na T062; T063–T064 e o aceite US1 permanecem abertos.


### T062 concluída · reconciliação documental de Fetch · 2026-12-30

Conferidos `fetch_upstream`, caminho de execução de rede, tipos GitRequest/GitResponse
e liberação/autorização de git_start no IPC, em confronto com ADR 045 e evidências
T055–T060. Atualizados os três documentos da tarefa:

- [Módulo Git](../modules/GIT.md): inventário atual separa Fetch disponível de stash
  ainda pendente, com referência explícita ao inventário inicial superado. Detalha
  contrato, opções fixas, validação preliminar, limites e risco de configuração confiável.
- [Contrato 009](../../specs/009-fedora-git-ia-1-0/contracts/interface.md): removida a
  indicação de bloqueio atual e de auxiliar proposto como requisito; documentados
  fetchUpstream/fetchCompleted, autorização, escopo de refs, 120 s e limites de saída.
- [README da fixture](../../scripts/poc/fetch-loopback/README.md): separadas condições
  de isolamento do teste e política do produto; variantes montadas permanecem pesquisa
  histórica. Não se extrapola o SSH com configuração isolada da fixture ao aplicativo.

Histórico preservado por referências às ADRs 029/043, registro do estado inicial e
seções anteriores da evidência. A ADR 045 não se estende a Pull/Push, que conservam a
ADR 022. Mantidos os limites: configurações podem executar comandos/redirecionar,
revalidação não fixa endpoint, cancelamento não implica rollback; o token da ADR 046
não é requisito de Fetch. Provas T055/T056/T057/T060 vinculadas sem afirmar validação
de HTTPS real, todas as configurações ou aceite final da US1.

Alteração exclusivamente documental. Conferência estática de contratos/código, links
locais e diff check; não houve nova bateria funcional, build ou operação de rede.
T062 concluída; T063–T064 permanecem responsáveis pela consolidação e aceite.


### T063 concluída · verificações finais · 2026-12-30

Frontend: 163 passaram, um todo do editor; tipos, lint e formato passaram.
Rust selecionado: Git 66 passaram/quatro especiais ignorados; IPC seis, filtro IPC
quatro, registro de operações quatro e segurança seis passaram. Clippy e rustfmt
passaram. Build offline passou em 59,222 s e reproduziu o hash de release da T060.
Nenhuma mudança no código do aplicativo durante a rodada.

Passaram quatro specs desktop: git-sync, git-status-bar, git-file-comparison e
two-workspaces. A primeira tentativa de sync falhou por omissão do remoto no portal
da fixture, corrigida no roteiro temporário. Comparação recusou o executor com namespaces;
passou no modo Fedora/D-Bus antes documentado, mantendo Landlock/seccomp, com essa
limitação de ambiente explícita. Não houve fallback de segurança nem nova operação
Git externa. Avisos Vite/jsdom/driver/portal/GVfs/AT-SPI registrados; leitor de tela não
validado. Suíte inteira Rust, IA real, auditorias e empacotamento não executados.

Amostras PSS/RSS das árvores do aplicativo foram coletadas nos quatro casos aprovados,
sem apresentá-las como pico, benchmark de startup/idle ou comparação com PhpStorm.
Nenhum PID observado persistiu ao final; sete raízes de fixture foram conferidas e
removidas, incluindo as tentativas falhas. A fixture SSH real permaneceu intacta.
Provas especiais T055/T057/T058/T060 reaproveitadas, sem novos envios.

Comandos, faixas de memória, tentativas, ignorados e limites na seção T063 da
[evidência 012](012-fedora-1-0.md); dados em
[verification.json](assets/us1-final/verification.json).
T063 concluída; T064 permanece aberta para consolidação do estado e aceite US1.


### T064 · consolidação pronta, aceite pendente · 2026-12-30

Reunida a [proposta de aceite US1](../../specs/009-fedora-git-ia-1-0/us1-git-diario/aceite.md),
com matriz por critério, versão/hash, resultados e limitações T051–T063. Roadmap,
changelog e descrições atuais de T006–T008 foram reconciliados: a entrega técnica está
consolidada, mas T064 e T006–T008 só serão marcadas concluídas após a decisão do
proprietário sobre esse resumo. Não há aceite da 1.0 ou encerramento de outras histórias.

Sem alteração de produção, novos testes ou envios. Hashes/resultados finais, links e
estados foram conferidos. Decisão ainda pendente; detalhamento em
[evidência 012](012-fedora-1-0.md).


### Aceite US1 e conclusão da T064 · 2026-12-30

O proprietário respondeu **“Sim”** à aprovação do encerramento da US1 com o escopo
e os limites apresentados no [resumo de aceite](../../specs/009-fedora-git-ia-1-0/us1-git-diario/aceite.md).
Registrada a decisão, atualizados roadmap/changelog e concluídas T064 e T006–T008.
T049–T064 e T006–T009 estão concluídas. As limitações técnicas e demais histórias
continuam explícitas; não há aceite da 1.0 ou autorização de publicação por inferência.
Somente registros atualizados; nenhum teste ou envio remoto repetido.
