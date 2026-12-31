# Evidência 012 · 1.0 Fedora — fetch upstream

## Validação da listagem local do fetch · 26/12/2026

O serviço existente passou a validar os registros retornados por `git config --local --no-includes --null --list`: recusa saída truncada e chaves vazias, com caracteres de controle ou não UTF-8, além das opções já recusadas. A mensagem não reproduz a chave nem o valor. Booleanos sem valor, duplicatas, valores com quebra de linha e subseções Unicode válidas são aceitos no escopo testado. Chaves não UTF-8 são uma limitação explícita, mesmo quando o Git as aceita. O resultado é somente validação da listagem recebida: não fixa a configuração, a URL ou a identidade do alvo e não elimina a corrida da ADR 029. O IPC permanece bloqueado.

`cargo test --manifest-path src-tauri/Cargo.toml --lib fetch_local_config --locked -- --test-threads=1` passou 2 testes sintéticos. `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream --locked -- --test-threads=1` passou 8 testes de serviço com fixtures, incluindo formatos aceitos pelo Git; 2 testes permaneceram ignorados (transportes SSH/HTTPS sintéticos sujeitos ao roteiro de autorização específico e prazo integral de 120 segundos). `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings` e `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` passaram. Esses resultados não demonstram fetch por IPC, configuração fixada, autenticação real ou resistência a toda mudança concorrente.

## Continuação · feedback e respostas obsoletas · 26/12/2026

O painel e o rodapé mantêm Fetch desabilitado e informam que as referências remotas podem estar desatualizadas; Pull e Push continuam disponíveis conforme o estado anterior. O IPC continua recusando Fetch. A entrega de `FetchCompleted` revalida janela, workspace e geração de confiança; se a autorização mudar, o sucesso obsoleto é substituído por erro com `may_have_changed=true`. Erros originais não são substituídos. Essa verificação de entrega não implementa nem valida o mecanismo de fetch da ADR 029.

`cargo test --manifest-path src-tauri/Cargo.toml --lib ipc::tests --locked -- --test-threads=1` passou 4 testes; `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_operation_cancel_is_scoped_to_its_window_and_workspace --locked -- --exact --test-threads=1` passou 1. O segundo usa conexão HTTPS sintética de loopback e chama serviço/registro de operações diretamente: confirmou recusa de cancelamento por janela/workspace errados, cancelamento autorizado, possível alteração e fechamento da conexão. Não executa revogação de fetch em andamento pela janela/IPC.

`npm run test:unit -- tests/unit/git.spec.ts tests/unit/git-status-bar.spec.ts` passou 20 testes; `npm run typecheck`, ESLint e Prettier dos arquivos alterados, `cargo fmt --check` e `git diff --check` passaram. `npm run tauri -- build --no-bundle -- --locked` passou com aviso de chunks grandes do Vite. O teste `git-status-bar.spec.ts`, executado via `bash scripts/poc/run-desktop-isolated.sh` com D-Bus/rede isolados e repositório de demonstração recém-criado, passou: painel e rodapé desabilitados, mensagem, recusa IPC em workspace confiável e após revogação e refs inalteradas antes do Pull. A tentativa inicial de executar o script diretamente falhou com `Permission denied`; a execução por `bash` passou. Houve avisos de conexão inicial do driver, montagem GVfs e recusa do barramento AT-SPI; leitores de tela não foram validados nesta execução.

O fetch continua indisponível até os controles e a validação integrada das ADRs 028/029. Nenhum teste de fetch real pelo IPC foi executado nem deve ser inferido dos resultados acima.

**Data:** 22/12/2026. **Escopo:** primeira fatia de fetch da ADR 028; não representa conclusão da 1.0.

O proprietário aprovou a direção da ADR. A implementação está bloqueada no IPC até concluir as validações pendentes. O serviço implementado usa um remoto upstream resolvido no backend, refspec restrita, refs de acompanhamento, sem tags, prune ou submódulos; hooks e fsmonitor são desativados durante fetch. Um nome de remoto fora do subconjunto documentado é recusado. Ref de acompanhamento pode mudar em caso de histórico remoto reescrito; nenhuma dessas garantias é absoluta contra processos externos concorrentes.

## Verificações

- `python3 tests/integration/git_fetch_probe.py -v`: 1 teste passou; prova diretamente Git em repositório local descartável, não o aplicativo.
- `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_ --locked -- --test-threads=1`: 5 testes passaram. Incluem requisição enfileirada antes de revogar e restaurar confiança, fixture bare local, configuração/refspec adversas, bloqueio de hooks, autorização por janela e confiança, HEAD destacado, upstream ausente ou local `.`, cancelamento prévio e durante conexão TLS local que não responde, recusa de transporte `ext::`, detecção de reescrita em fixture e preservação de HEAD, índice, arquivo e ref remota antiga.
- `cargo test --manifest-path src-tauri/Cargo.toml --test git --locked`: primeira tentativa paralela falhou com 42 aprovados, 11 falhas por limite de cópias Git simultâneas e 1 ignorado. Repetição com `-- --test-threads=1`: 53 aprovados e 1 teste de medição ignorado. Após adicionar uma asserção ao teste de upstream local `.`, os testes de fetch foram repetidos e passaram; uma regressão adicional de confiança enfileirada também passou posteriormente.
- `npx vitest run tests/unit/git-status-bar.spec.ts tests/unit/git.spec.ts`: 19 testes passaram, incluindo ação do painel, ação do rodapé, aviso de reescrita e aviso quando erro pode ter alterado o repositório.
- `npm run typecheck`, `npm run lint`, `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings`, `cargo fmt --check` e `npm run format:check`: passaram nas verificações da rodada; mudanças posteriores no painel requerem nova conferência.
- Desktop `tests/desktop/git-status-bar.spec.ts` em builds provisórios sem bloqueio, com fixtures novas e portal simulado no D-Bus privado: 1 teste passou pelo rodapé e 1 pelo painel em execuções separadas, exercitando fetch antes do pull e verificando que HEAD permaneceu local. O ambiente registrou avisos de acesso ao bus de acessibilidade e ao mount GVfs. A verificação automatizada de acessibilidade não foi realizada. Na versão final bloqueada, o mesmo cenário desktop passou em nova fixture: o painel exibiu a indisponibilidade e a referência remota local e o HEAD não mudaram antes do pull.

## Pendências e riscos

A interface informa que houve reescrita, mas não identifica quais refs foram alteradas. A revisão completa de configurações concorrentes e teste integral do prazo de produção de 120 s não foram executados. Uma prova posterior da sequência de revogação e cancelamento no serviço está registrada abaixo. A execução posterior de SSH/HTTPS de fixture local está registrada abaixo; serviços e contas de terceiros não foram testados. A interface de branches remotas e a 1.0 completa continuam pendentes. O cenário desktop confirmou que a versão atual bloqueia o comando no IPC até concluir as validações; nenhum teste foi feito com código profissional. Estado externo pode mudar entre as revalidações e o subprocesso; falha ou cancelamento após início pode deixar objetos/metadados alterados, e a interface avisa. Atualizações de tags e prune são fora desta fatia, não uma validação do fluxo Git completo.

## Continuação · concorrência e prazo

Foram criadas regressões que mudam a branch ou a configuração local no limite de autorização. Antes do ajuste, ambas falharam: o serviço tentava iniciar o fetch e devolvia `ToolFailed`, em vez de reconhecer estado obsoleto. O serviço passou a conferir novamente a configuração e a branch/upstream após a autorização, além de repetir a autorização antes da execução.

`cargo test --manifest-path src-tauri/Cargo.toml --lib fetch_ --locked -- --test-threads=1`: 3 testes passaram, incluindo as duas mudanças simuladas e prazo de 2 s sobre uma conexão local que não responde. O prazo de 2 s é específico do teste; o prazo de produção de 120 s não foi exercitado integralmente. Não foi realizado SSH/HTTPS real ou transmissão de código.

Essas verificações reduzem a janela de corrida observada, mas não tornam atômicas a verificação e a execução do Git: outro processo ainda pode alterar o repositório ou sua configuração após a última leitura. A função continua bloqueada no IPC até concluir os portões da ADR 028.

## Roteiro de transportes locais preparado

O roteiro [fetch-loopback](../../scripts/poc/fetch-loopback/README.md) foi inicialmente preparado sem executar SSH/HTTPS, pois a ADR 028 exige autorização específica; a execução autorizada posterior está registrada abaixo. `python3 -m py_compile scripts/poc/fetch-loopback/run.py` passou; o comando sem argumentos produziu apenas a prévia. `python3 scripts/poc/fetch-loopback/run.py --check-isolation` confirmou um namespace de rede efêmero com apenas loopback, sem iniciar servidor ou criar credenciais. `cargo test --manifest-path src-tauri/Cargo.toml --test git --locked --no-run` compilou o teste de transporte ignorado sem executá-lo.

A suíte `cargo test --manifest-path src-tauri/Cargo.toml --test git --locked -- --test-threads=1` passou com 54 testes e 2 ignorados: medição de desempenho e transporte local que requer autorização. `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings`, `cargo fmt --check` e a compilação Tauri de release passaram. A execução paralela anterior e suas falhas por limite de cópias continuam registradas acima.

## Transportes SSH e HTTPS locais autorizados

Após autorização específica do proprietário em 22/12/2026, `python3 scripts/poc/fetch-loopback/run.py --run-authorized` terminou com saída 0. O roteiro usou namespace de rede privado com apenas loopback, repositório sintético, HOME isolado e credenciais/chaves/certificado temporários; executou Cargo offline e encerrou os servidores e diretórios de fixture ao final.

| Cenário | Resultado |
| --- | --- |
| SSH com host desconhecido | Aprovado: recusa com orientação de host. |
| SSH com chave autorizada | Aprovado: fetch no repositório de demonstração. |
| SSH com chave não autorizada | Aprovado: recusa de autenticação. |
| HTTPS sem credencial | Aprovado: recusa de autenticação. |
| HTTPS com credencial fictícia válida | Aprovado: fetch no repositório de demonstração com verificação TLS da CA de teste. |
| HTTPS com credencial fictícia inválida | Aprovado: recusa de autenticação. |

Cada caso executou `fetch_upstream_authorized_loopback_transport` no serviço e verificou preservação de HEAD, índice e arquivo local; as falhas exigiram a categoria de diagnóstico correspondente e não expuseram a senha fictícia na mensagem. Não foram acessados servidores externos, contas ou credenciais reais. O teste chama o serviço diretamente, pois o IPC continua bloqueado. Estas evidências não validam servidores, ambientes de autenticação ou repositórios reais de terceiros.

## Revogação durante conexão em andamento

`cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_collects_network_process_when_trust_is_revoked --locked`: 1 teste passou com uma conexão local que não responde. O teste revogou a confiança no registro e acionou o token de cancelamento, simulando a sequência de `stop_workspace_services`; o serviço retornou cancelamento com possível alteração, a conexão encerrou e a confiança permaneceu revogada. Essa prova não executa a revogação pela janela/IPC, que continua bloqueado para fetch.

## Revisão de concorrência · 23/12/2026

`cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_refuses_repository_alternate_ref_commands --locked -- --test-threads=1` passou: a configuração perigosa presente antes da operação foi recusada, sem executar o comando da fixture. A prova diagnóstica separada `cargo test --manifest-path src-tauri/Cargo.toml --lib fetch_config_change_after_last_check_can_run_repository_command --locked -- --ignored --test-threads=1` também passou, mas seu sucesso **confirma uma vulnerabilidade**: ao inserir `core.alternateRefsCommand` após a última verificação, o Git executou o comando sintético do repositório. A prova usa somente fixtures locais e invoca diretamente o serviço; não demonstra exploração pelo IPC atualmente bloqueado.

O fetch deve permanecer indisponível no IPC. É necessário definir e demonstrar uma proteção que não dependa somente da leitura antecipada da configuração, revisar as demais opções executáveis e repetir as regressões antes de qualquer liberação. A janela de concorrência não é apenas uma possibilidade abstrata. `cargo test --manifest-path src-tauri/Cargo.toml --lib fetch_ --locked -- --test-threads=1` passou com 3 testes e 1 diagnóstico ignorado; este último foi executado separadamente conforme acima. `cargo test --manifest-path src-tauri/Cargo.toml --test git --locked -- --test-threads=1` passou com 56 testes e 3 ignorados (transporte autorizado, prazo integral e medição). `npx vitest run tests/unit/git-status-bar.spec.ts tests/unit/git.spec.ts` passou com 19 testes. `npm run typecheck`, `npm run lint` e `npm run format:check` passaram.

O prazo integral também foi exercitado separadamente: `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_full_production_deadline_collects_process --locked -- --ignored --test-threads=1` passou em 120,07 s. A fixture local de conexão paralisada observou timeout, indicação de possível alteração e fechamento da conexão; o teste chama o serviço, não o IPC.

## Proteção pontual de configuração · 23/12/2026

O fetch passou a fixar `core.alternateRefsCommand` na invocação Git. A prova anterior foi convertida em regressão ativa: ao alterar essa opção após a última verificação em fixture local, a operação terminou e o comando do repositório não foi executado. `cargo test --manifest-path src-tauri/Cargo.toml --lib fetch_ --locked -- --test-threads=1`: 4 testes passaram, inclusive a regressão. `cargo fmt --manifest-path src-tauri/Cargo.toml --check` passou.

Esta proteção cobre a opção e a corrida exercitadas, não comprova que todas as demais configurações, includes, autenticação e mudanças concorrentes sejam seguras. O IPC permanece bloqueado, e a conclusão de T006–T008 depende dos outros portões da ADR 028 e de validação integrada.

Após a alteração, `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_ --locked -- --test-threads=1` passou com 7 testes e 2 ignorados. `python3 scripts/poc/fetch-loopback/run.py --run-authorized` repetiu os seis cenários de SSH/HTTPS isolados, todos aprovados com credenciais de fixture. `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings` e `git diff --check` passaram. O prazo integral não foi repetido após a alteração.

## Revogação com registro de operações · 23/12/2026

A regressão `fetch_upstream_registry_cancels_and_collects_after_trust_revocation` iniciou fetch em conexão local paralisada usando `OperationRegistry::spawn_task_for`. Depois de revogar confiança, chamou `cancel_workspace` e verificou estado cancelado, retorno do serviço, aviso de possível alteração e fechamento da conexão. Ela exercita os registros e o serviço juntos, mas não chama `workspace_set_trust`, `stop_workspace_services` ou `git_start` pelo Tauri; essa integração permanece pendente. A primeira compilação tentou acessar dois métodos privados e falhou; a regressão foi ajustada para a API pública e passou.

`cargo test --manifest-path src-tauri/Cargo.toml --test git --locked -- --test-threads=1` passou com 57 testes e 3 ignorados. `cargo fmt --manifest-path src-tauri/Cargo.toml --check` e `git diff --check` passaram.

## Bloqueio IPC e escopo de refs · 23/12/2026

A validação de entrada usada por `git_start` foi isolada para teste sem alterar a ordem das checagens: janela, confiança e bloqueio de fetch precedem a criação de operação. `cargo test --manifest-path src-tauri/Cargo.toml --lib ipc::tests --locked -- --test-threads=1` passou com 2 testes. A regressão confirma a recusa para janela indevida, workspace sem confiança e fetch em workspace confiável, além de preservar a aceitação de status; não substitui teste pelo Tauri.

`cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_updates_remote_refs_without_touching_local_work --locked -- --test-threads=1` passou com asserções adicionais de branch local, tag local e tag somente remota. `cargo test --manifest-path src-tauri/Cargo.toml --test git fetch_upstream_refuses_unsafe_local_configuration_and_protocol --locked -- --test-threads=1` passou incluindo uma configuração de credenciais vinda de arquivo incluído. As fixtures não demonstram uma cobertura exaustiva das opções de configuração; ver revisão na ADR 028.

Após `npm run tauri -- build --no-bundle -- --locked`, a execução de `tests/desktop/git-status-bar.spec.ts` com `scripts/poc/run-desktop-isolated.sh`, D-Bus privado, rede isolada e fixture recém-gerada passou: 1 caso, 0 ignorados. Ela verificou pelo Tauri a recusa de fetch bloqueado no workspace confiável e, depois de revogar confiança pela chamada IPC, a recusa `UNTRUSTED` para nova requisição. Também verificou que o fetch bloqueado não atualizou as refs antes do pull local. Essa execução não exercita revogação *durante* um fetch, pois a operação continua bloqueada. Houve aviso transitório de conexão recusada do driver e avisos de mount GVfs e barramento de acessibilidade; acessibilidade automatizada não foi validada. O build passou com aviso de tamanho de chunks do Vite. `npm run typecheck` e a verificação Prettier do teste desktop passaram.

## Pesquisa: fetch em cópia privada · 23/12/2026

`cargo test --manifest-path src-tauri/Cargo.toml --lib services::git_snapshot::tests --locked -- --test-threads=1` passou com 18 testes existentes, incluindo omissão de includes e hooks, limites, limpeza e detecção de mudanças. Uma prova adicional, `cargo test --manifest-path src-tauri/Cargo.toml --lib private_copy_can_fetch_from_a_local_fixture_without_changing_original_refs --locked -- --test-threads=1`, passou para fixtures SHA-1 e SHA-256: Git buscou uma branch local em cópia privada e a prova conferiu HEAD, índice, arquivo e ausência da ref no original.

A prova usa a CLI diretamente com configuração isolada e um remoto local de fixture. Ela não usa o serviço de fetch, não isola o processo contra acesso ao original e não transfere objetos nem refs de volta; portanto não demonstra segurança da solução de produto. Autenticação, concorrência na importação, formatos, limites e recuperação permanecem em aberto. A [ADR 028](../decisions/028-fetch-upstream.md) registra os critérios de pesquisa.

Uma segunda prova independente, `python3 tests/integration/git_fetch_import_probe.py -v`, exercita em fixtures locais SHA-1 e SHA-256 a importação de objetos seguida de atualização transacional de duas refs. No cenário de valor esperado obsoleto, nenhuma das duas refs mudou; com valores atuais, ambas foram atualizadas, preservando HEAD, índice e arquivo. Os objetos já importados permanecem após falha da transação. A prova chama diretamente a CLI, não utiliza o snapshot Rust, não impõe isolamento sobre o repositório original e não demonstra segurança, validação de objetos, quotas ou recuperação para uso em produção.

A prova foi ampliada com `symref-verify` de HEAD na transação: com HEAD mudado na fixture, a transação recusou as duas atualizações; depois de restaurar HEAD e os valores esperados, as duas foram aplicadas. Isso demonstra apenas a verificação transacional local na versão de Git testada. A criação breve de locks pode interagir com Git concorrente; o efeito parcial de `git switch` com `HEAD.lock`, documentado abaixo, continua relevante. Não há integração com fetch, confiança, snapshots ou contenção.

`python3 tests/integration/git_config_mount_probe.py -v` passou neste Fedora: num namespace privado de usuário e montagem, uma montagem de dois arquivos temporários permaneceu visível com o conteúdo da cópia enquanto uma escrita por descritor no arquivo original alterou somente o original. Após o processo sair, o arquivo original continuou visível fora do namespace. O experimento mostra apenas esse comportamento local; não usa Git, não protege contra alteração da cópia ou outras fontes de configuração, não demonstra portabilidade nem estabelece contenção de rede ou acesso a arquivos. Falha de suporte do namespace deve ser tratada explicitamente em qualquer solução futura.

Uma segunda fixture nesse roteiro executou `git config --local` dentro do namespace com uma configuração montada sobre `.git/config`, alterou o arquivo original por descritor e confirmou que a leitura continuou retornando o valor da cópia. Os dois casos passaram. A consulta é somente uma prova de leitura: não executa fetch, não testa includes condicionais ou configurações globais, não sela a cópia e não prova isolamento contra processos da mesma conta.

Uma terceira prova explícita, `python3 tests/integration/git_config_mount_probe.py --probe-sealed`, tentou montar sobre `.git/config` um `memfd` selado criado no namespace. As tentativas com e sem `mount --no-canonicalize` falharam com saída 32; a chamada direta a `mount` retornou `EINVAL` (22). A causa exata não foi estabelecida. A prova explícita atual usa a chamada direta, fica fora da execução padrão e retorna falha quando chamada; não é evidência de imutabilidade. Os dois casos padrão seguem disponíveis, e nenhuma alternativa foi implementada no produto.

Uma quarta prova criou um tmpfs privado, gravou uma configuração sintética, remontou-o somente para leitura e montou o arquivo sobre `.git/config`. Uma tentativa inicial de remontagem sem informar origem e tipo falhou com saída 32; ao informar ambos, `python3 tests/integration/git_config_mount_probe.py -v` passou com 3 casos. Após alteração do arquivo original por descritor, Git leu a configuração montada e buscou uma ref de um remoto `file` de fixture; HEAD, índice e arquivo de trabalho permaneceram iguais, e uma abertura para escrita no tmpfs retornou `EROFS`. O tmpfs não permaneceu montado fora do namespace. O teste não demonstra proteção contra remount ou acesso por outros processos fora do perfil testado, não cobre configurações globais, SSH/HTTPS, helpers, portabilidade ou integração com o serviço. A autorização e a limpeza após falhas ainda exigem desenho e provas próprios.

A mesma prova foi ampliada para mapear o usuário atual, remover as capacidades e aplicar `no_new_privs` ao processo que executa Git. Uma verificação separada com as mesmas opções observou `CapEff=0`, `CapPrm=0` e `NoNewPrivs=1`; a tentativa de remontagem por esse processo foi recusada. Os três casos passaram novamente. Isso não demonstra proteção contra outros processos, todas as syscalls, acesso por caminhos alternativos ou compatibilidade com os provedores de autenticação da conta.

Uma hipótese adicional de privacidade **falhou**: `python3 tests/integration/git_config_mount_probe.py --probe-proc-privacy` mostrou que o processo pai da mesma conta conseguiu ler o arquivo temporário montado através de `/proc/<pid>/root`, mesmo com `PR_SET_DUMPABLE=0` no filho. O caso permanece explicitamente reproduzível e retorna falha nesta máquina. Ao remontar o tmpfs como somente leitura, outro teste observou que a leitura ainda era possível, mas a abertura para escrita foi recusada; os 6 casos padrão do roteiro passaram. Isso não prova proteção contra todas as formas de escrita/remontagem nem confidencialidade da cópia. Não incluir segredos na configuração temporária nem tratar namespace de montagem como barreira de sigilo sem uma solução específica demonstrada.

`python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config` executou seis cenários de SSH/HTTPS de fixture em loopback isolado, com usuário mapeado, configuração local montada em tmpfs somente para leitura e capacidades removidas do Git. Passaram host SSH desconhecido, autenticação SSH válida e recusada, credencial HTTPS ausente, válida e recusada; as falhas tiveram diagnóstico compatível. O teste alterou a configuração original após a montagem e verificou HEAD, índice e arquivo de fixture preservados. HOME, chaves, certificados e helper eram sintéticos; global da fixture continuou habilitado. A prova usa Git diretamente, não o serviço nem a autenticação real da conta; não demonstra seleção segura do destino, todas as fontes de configuração, comportamento de outros processos, limites ou limpeza sob falha. `python3 -m py_compile` dos dois scripts e o dry run padrão passaram.

Após acrescentar a opção do protótipo, a execução original `python3 scripts/poc/fetch-loopback/run.py --run-authorized` também repetiu os seis cenários do serviço com sucesso. Os testes de montagem e importação em fixtures passaram novamente; `git diff --check` e `cargo fmt --manifest-path src-tauri/Cargo.toml --check` passaram.

Uma prova de diretório Git fixado por descritor, incluída em `python3 tests/integration/git_config_mount_probe.py -v`, substituiu o caminho `.git` de uma fixture após montar a configuração; `git config` continuou lendo a configuração do diretório fixado. Os 4 casos passaram. Em seguida, `python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config --probe-pinned-config` passou os seis cenários SSH/HTTPS sintéticos: a fixture substituiu `.git` antes do fetch e Git usou o diretório fixado; HEAD, índice e arquivo foram preservados e a ref não apareceu no diretório substituto. A prova não garante segurança contra todas as trocas de caminhos, não cobre a captura inicial do descritor ou da URL nem integra o ciclo de vida do serviço.

A prova de namespace ganhou um quinto caso: após montar um tmpfs de fixture, o grupo de processos de teste foi interrompido e o processo deixou de expor seu namespace em `/proc`; o ponto de montagem permaneceu vazio no namespace do teste pai. Os 5 casos passaram. Isso não verifica descritores de namespace que outro processo eventualmente mantenha abertos, falha de limpeza de diretórios de produto nem encerramento de Git e seus helpers.

`python3 tests/integration/git_config_snapshot_probe.py -v` passou: uma consulta `git config --file ... --no-includes` sobre fixture enumerou os campos de include sem importar seus valores, leu branch e remoto com ponto no nome, expôs ambas as URLs duplicadas com `--get-all` e recusou configuração malformada. A prova não valida a abertura segura do arquivo nem implementa a decisão de quais campos, includes ou URLs são aceitos; não substitui revisão da semântica Git ou proteção contra mudanças concorrentes.

O mesmo roteiro passou com três casos após acrescentar provas de abertura por descritor: uma troca do caminho após `open` não mudou o conteúdo lido pelo descritor, e `O_NOFOLLOW` recusou um link de fixture. Uma escrita no mesmo inode, porém, foi observada pelo descritor já aberto. Portanto fixar o descritor não congela o conteúdo; caminhos pais, limites, leitura concorrente e coerência do snapshot continuam exigindo projeto e testes.

`python3 scripts/poc/fetch-loopback/reflink_probe.py --directory .` criou fixtures no filesystem Btrfs deste workspace e observou 100 clones `FICLONE` coerentes durante mais de dez mil escritas na fixture, usando destino anônimo `O_TMPFILE` no mesmo filesystem. A mesma prova em `/tmp` (tmpfs neste ambiente) falhou explicitamente com `EOPNOTSUPP` (95). Conforme a [documentação Linux de FICLONE](https://man7.org/linux/man-pages/man2/ioctl_ficlonerange.2.html), a clonagem suportada é atômica em relação a escritas concorrentes; isso não valida este protótipo como produto nem resolve abertura segura, formato, alteração de branch ou portabilidade. Origem e destino precisam ser compatíveis; ambientes sem suporte exigem recusa ou outra solução aprovada, sem fallback silencioso.

Após ampliar a prova, nova execução no Btrfs confirmou também que o clone sem link manteve os bytes capturados depois de uma escrita posterior no original. Foram observados 100 clones consistentes durante 9755 escritas. Ainda não se mediu o custo de arquivos maiores nem se demonstrou a integração com montagem, captura de configuração ou IPC.

Uma prova combinada posterior passou nos seis cenários de loopback: `python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config --probe-pinned-config --probe-reflink-config`. No Btrfs do workspace, criou repositórios temporários de fixture, capturou a URL sintética de sua configuração em `O_TMPFILE` por `FICLONE`, consultou-a sem seguir includes e alterou o original depois da captura. Em seguida montou configuração sintética somente para leitura, substituiu o caminho `.git` da fixture e executou o fetch pelo descritor fixado, sem capacidades e com `no_new_privs`. As seis expectativas SSH/HTTPS passaram, com HEAD, índice e arquivo preservados. A prova usa Git diretamente e credenciais fictícias; não demonstra captura segura de caminhos pais, inclusão de configuração global real, limites sob carga, cleanup em todas as falhas, revogação nem integração com o serviço. Reflink não suportado continua sendo erro, não fallback.

Após as regressões desta rodada, `cargo test --manifest-path src-tauri/Cargo.toml --lib --locked -- --test-threads=1` passou com 88 testes e 1 medição ignorada; `cargo test --manifest-path src-tauri/Cargo.toml --test git --locked -- --test-threads=1` passou com 57 testes e 3 ignorados. Os cenários de transporte autorizados foram executados separadamente, conforme registrado acima; o prazo integral não foi repetido nesta rodada.

## Concorrência com HEAD.lock · 23/12/2026

Uma prova local examinou a hipótese de manter `HEAD.lock` durante o fetch. Quando as duas branches apontavam ao mesmo commit, `git switch` e `git symbolic-ref` foram recusados e HEAD, índice e arquivo permaneceram iguais. Com branches de conteúdo diferente, o teste que esperava a mesma preservação **falhou**: no Git 2.56.1 da fixture, `git switch` falhou e HEAD permaneceu na branch original, mas o índice e o arquivo já refletiam a branch de destino. A prova diagnóstica `python3 tests/integration/git_head_lock_probe.py -v` foi ajustada para verificar explicitamente esse efeito parcial e passou. Ela usa apenas fixture local e não demonstra o comportamento de todas as versões ou condições.

Não adotar `HEAD.lock` prolongado como solução de concorrência sem resolver esse risco e validar a interação com processos Git externos; o efeito observado pode produzir estado parcial para quem tenta trocar de branch. A estratégia de revalidação e a semântica quando HEAD muda continuam abertas.

## Revisão inicial de geração de commit · T025 parcial

As regressões mock passaram com `cargo test --manifest-path src-tauri/Cargo.toml --test ai_mock --locked -- --test-threads=1`: 9 testes passaram e 1 chamada real foi ignorada. Asserções adicionais confirmaram que prévia, pedido de outra janela, índice alterado antes do envio e cancelamento prévio não iniciam a ferramenta fictícia, e que o segredo sintético redigido não aparece no prompt. `npx vitest run tests/unit/commit.spec.ts tests/unit/ai-settings.spec.ts` passou com 6 testes. Não foram feitas chamadas reais de IA. T025 continua aberta: a matriz completa de índice alterado durante a geração, revogação e cancelamento em execução ainda requer revisão e testes.

Na revisão das preferências existentes, foram acrescentados casos para cancelar sem gravar nem iniciar geração, selecionar nenhuma ferramenta limpando o modelo, e falha de leitura impedir salvar. `npx vitest run tests/unit/ai-settings.spec.ts tests/unit/commit.spec.ts` passou com 9 testes. Esses casos não implementam nem demonstram o fluxo da primeira abertura previsto em T022–T024.

A regressão Rust de preferências foi ampliada: uma gravação de modelo inválido preservou a escolha anterior, um segundo workspace autorizado leu a mesma preferência de conta, e a escolha de nenhuma ferramenta no segundo workspace foi refletida no primeiro. `cargo test --manifest-path src-tauri/Cargo.toml --test ai_mock --locked -- --test-threads=1` passou com 11 testes e uma chamada real ignorada. Não foram testadas concorrência de gravação ou configuração sem workspace.

## Geração de commit · T025 concluída e T026 parcial

Uma regressão detectou que mudanças nas regras do projeto durante a execução ainda permitiam entregar a sugestão: o teste falhou antes da correção. O backend agora revalida tanto o índice quanto as regras após a ferramenta retornar. Também foi testada a alteração de índice durante a geração. O teste de cancelamento usou `OperationRegistry`, revogação simulada e executáveis falsos para ambos os provedores, confirmando estado cancelado e coleta dos processos; não chamou a revogação real pelo IPC.

No painel, duas novas asserções inicialmente falharam porque ainda era possível transferir sugestão obsoleta. A correção preserva a edição, bloqueia seu uso após alteração de índice/regras ou revogação, mantém o bloqueio após nova prévia e o libera somente após nova geração válida. Um rascunho inteiramente manual continua utilizável. A validação de preferência no IPC foi isolada e testada para recusar troca de provider ou modelo antes do envio.

`cargo test --manifest-path src-tauri/Cargo.toml --test ai_mock --locked -- --test-threads=1` passou com 11 testes e uma chamada real ignorada. `cargo test --manifest-path src-tauri/Cargo.toml --lib ipc::tests --locked -- --test-threads=1` passou com 3 testes. `npx vitest run tests/unit/commit.spec.ts tests/unit/ai-settings.spec.ts` passou com 12 testes; typecheck, lint, Prettier, Clippy e formato Rust passaram. Não houve chamada real de IA nesta rodada.

No desktop Fedora, `tests/desktop/ai-stale.spec.ts` passou com uma ferramenta Claude simulada, projeto de fixture, portal simulado e rede isolada: após alteração do índice, preservou o texto editado e bloqueou seu uso; nova prévia não o liberou, e uma nova geração simulada válida liberou. A primeira execução falhou por expectativa de teste sem o prefixo `demo:` configurado na fixture; a expectativa foi corrigida e a repetição passou. O ambiente registrou avisos de GVfs e do barramento de acessibilidade; não houve avaliação automatizada de acessibilidade nem chamada a provedor externo.

Uma regressão adicional de resposta do provedor falhou inicialmente porque o resumo retornado pelo IPC não passava pela mesma redação aplicada ao título e corpo. O resumo foi corrigido; `cargo test --manifest-path src-tauri/Cargo.toml --test ai_mock --locked -- --test-threads=1` passou com 12 testes e uma chamada real ignorada, incluindo segredo sintético nos campos da resposta. A redação é conservadora e não garante identificar todos os segredos.

`python3 scripts/poc/ai-cli-help-probe.py` consultou somente versão e ajuda das CLIs instaladas em namespace de rede privado, com HOME e diretórios XDG temporários e sem credenciais herdadas: Codex CLI 0.179.0 e Claude Code 2.1.357; as opções pesquisadas apareceram na ajuda. Nenhum prompt ou chamada de geração foi enviado. As versões diferem das provas de 18/12; o resolvedor então não recusava versões não validadas. A [ADR 035](../decisions/035-versoes-ferramentas-ia.md) registra a direção aprovada e o bloqueio provisório posterior; esta consulta não comprova segurança nem valida a geração nessas versões.

T026 foi reaberta após essa descoberta: as correções de regras, resumo e interface estão implementadas e testadas, mas o bloqueio provisório foi implementado, mas ainda não há versão e identidade validadas para geração. T025 permanece concluída apenas como revisão e ampliação das regressões mock descritas, sem inferir segurança das versões reais.

Pesquisa de identidade de executável: `python3 scripts/poc/ai-executable-pin-probe.py --directory .` passou com um script sintético no Btrfs do workspace. A prova clonou anonimamente o arquivo, copiou os bytes para `memfd` selado, alterou o arquivo original e observou que consulta de versão e execução usaram os mesmos bytes sintéticos; escrita posterior no `memfd` foi recusada. Em `/tmp`, a prova falhou com `EOPNOTSUPP` (95) no reflink. Não executa Codex ou Claude, não valida binários reais, dependências, autenticação, custo ou compatibilidade com distribuição, e não altera o produto.

Inspeção de metadados dos executáveis instalados encontrou 313.966.136 bytes para Codex e 326.443.696 bytes para Claude Code. Esses números são tamanhos de arquivo, não RSS, latência nem orçamento aprovado. Não foi feita cópia dos executáveis reais.

`python3 scripts/poc/ai-reflink-exec-probe.py --directory .` executou script de fixture a partir de reflink anônimo reaberto como somente leitura mesmo após alteração do original. Em seguida, o proprietário do inode conseguiu alterar permissões e reabrir a cópia para escrita; logo, somente `O_RDONLY` não sela a identidade. Essa prova não testa acesso de outro processo ou os executáveis reais.

### Bloqueio provisório das CLIs — ADR 035

A direção foi aprovada pelo proprietário. `AiTool::resolve` recusa geração para qualquer executável encontrado, com erro estruturado, pois nenhuma identidade foi fixada e validada. O status expõe `validated: false`; a interface explica o bloqueio sem confundir presença com autorização. A prévia, edição manual e Git local permanecem disponíveis. Isso também bloqueia as versões antigas candidatas; a consulta de `--version` não constitui autorização. Nenhuma chamada real foi feita. O teste desktop anterior de geração simulada está marcado como ignorado até existir uma fixture validada que não contorne o bloqueio de produção; suas observações anteriores permanecem históricas. T026 continua aberta até cumprir os portões da ADR.

Validação do bloqueio: `cargo test --locked validation_gate_tests --lib` passou (1 teste); `cargo test --locked --test ai_mock -- --test-threads=1` passou (12; chamada real ignorada); `npm run test:unit` passou (134; 1 todo), com aviso de canvas do jsdom. Typecheck, lint, formatação, Clippy e build Tauri sem bundle passaram; o build registrou aviso de chunks grandes. Desktop em fixture nova, rede isolada e D-Bus privado com `claude` sintético: 1 cenário passou e 1 cenário anterior de geração ficou ignorado. A ferramenta sintética não recebeu pedido de geração. O teste mostrou o bloqueio, prévia e texto manual; ocorreram avisos de GVfs e barramento de acessibilidade, que não foi validada. A primeira tentativa de iniciar o script diretamente retornou permissão negada; a execução com `bash` passou.

A prova local `python3 tests/integration/git_history_refs_probe.py -v` também passou com SHA-1 e SHA-256 após empacotar refs, acrescentar ref remota simbólica, incluir HEAD destacado explicitamente e criar clone `file://` shallow da fixture. A fronteira shallow omitiu o pai, como esperado; o resultado não demonstra indicação visual nem paginação do produto.

Prova sequencial adicional de stash: após a criação de outra entrada mudar `stash@{0}`, aplicar pelo OID antes capturado restaurou o conteúdo esperado e preservou as duas entradas. `python3 tests/integration/git_stash_probe.py -v` passou 3 testes. Não testa concorrência, remoção, permissões ou execução no ArP. A prova de histórico incluiu ainda um merge sintético com dois pais e verificou ordenação topológica em ambos os formatos.

Preferências de IA existentes: `cargo test --locked --test ai_mock ai_preferences -- --test-threads=1` passou 2 testes. A nova regressão confirmou que tentativa de gravar armazenamento dentro do projeto é recusada antes de criar diretório, e que leitura de JSON corrompido retorna erro preservando os bytes. Isso não implementa configuração inicial, migração nem concorrência entre janelas.

Seleção parcial: a prova de índice privado agora aplica e reverte também um patch fixo da última linha, incluindo marcador de ausência de newline, em LF/CRLF com e sem newline final; índice real e arquivo permaneceram iguais. A primeira execução da ampliação falhou porque a asserção esperava o resultado anterior à reversão de outro patch; a ordem foi corrigida e `python3 tests/integration/git_partial_index_probe.py -v` passou. Isso não implementa geração de patch nem resolve concorrência; ADR 030 ainda aguarda aceite específico.

No teste de preferências, uma nova instância do registro de workspaces leu a escolha salva; não foi reiniciado o processo do aplicativo.

A mesma regressão foi ampliada com link simbólico no arquivo de preferências: leitura e gravação foram recusadas e o arquivo sentinela permaneceu intacto. Os dois testes `ai_preferences` passaram novamente.

A prova de stash passou 4 testes após acrescentar um conflito em um arquivo e uma alteração independente em outro: `stash apply --index` falhou com conflito, preservou a entrada e alterou o segundo arquivo. O resultado confirma sucesso parcial nessa fixture, não uma garantia para todas as situações.

Pesquisa documental adicional da ADR 035: [fs-verity no kernel Linux](https://www.kernel.org/doc/html/next/filesystems/fsverity.html) pode tornar arquivos próprios somente leitura e suporta Btrfs em kernels adequados. Isso não autentica automaticamente a versão nem impede troca de caminho, e a ativação pode ter custo proporcional ao arquivo. Não foi executado teste nem alterado o filesystem; identidade, portabilidade, recursos e integração continuam por demonstrar.

A prova local de histórico incluiu HEAD nascente: nas fixtures SHA-1/SHA-256 há referência simbólica para a branch inicial, mas nenhuma ponta enumerada ou commit resolúvel. `python3 tests/integration/git_history_refs_probe.py -v` passou 2 testes; o comportamento não cobre a interface ampliada.

A análise de [fs-verity em Btrfs](https://git.zx2c4.com/linux-dev/commit/?id=146054090b0859b28fc39015c7704ccc3c3a347f) identificou possível alteração de compatibilidade do próprio filesystem ao ativar o recurso, não apenas do arquivo. Nenhuma ativação foi tentada; eventual prova deve usar filesystem descartável isolado.

Medição exploratória da implementação atual de histórico restrito a HEAD: `cargo test --locked --test git history_measure_first_page -- --ignored --exact --nocapture` passou em fixture local. Primeira página: 31,088 ms para 1 commit (28.582 bytes em `.git`) e 39,484 ms para 54 commits, retornando 50 (53.947 bytes em `.git`). Uma amostra, sem medição de RSS/PSS, aquecimento controlado ou limite de aceitação; não mede histórico ampliado nem representa projetos reais.

A regressão de leitura de preferências passou também para versão de esquema desconhecida, modelo inválido e campo desconhecido; em cada caso o erro é explícito e o registro não é alterado. Não comprova migração nem proteção contra escritas concorrentes.

Após as regressões adicionais, a suíte completa `cargo test --locked --test ai_mock -- --test-threads=1` passou 13 testes e ignorou a chamada real; `cargo clippy --locked --all-targets -- -D warnings`, formato Rust e `git diff --check` passaram novamente.

A prova de histórico passou 3 testes após acrescentar leituras de refs antes e depois de uma transação que atualiza ambas. O par observado mistura os dois instantes; consultas separadas não demonstram uma captura coerente. Não foram medidos estados intermediários da transação nem testado o snapshot do ArP.

A ampliação `python3 tests/integration/git_config_snapshot_probe.py -v` passou 4 testes. Uma gravação sintética em duas etapas deixou `https://exam` como valor temporário que o Git aceitou; a URL final era diferente. Não houve conexão. Isso expõe uma limitação de interpretação da captura, não uma solução para o fetch.

## Fetch: recusa inicial de includes locais

O serviço agora lê a configuração local inicial com `--no-includes` e recusa `include.path` e `includeIf` locais, inclusive inclusão benigna ou condição que não corresponde à fixture. A primeira execução da nova regressão falhou porque o código anterior permitia inclusão benigna; após a mudança, `cargo test --locked --test git fetch_upstream -- --test-threads=1` passou 8 testes e ignorou 2 cenários especiais. `cargo test --locked --lib fetch_ -- --test-threads=1` passou 6; Clippy passou. O roteiro autorizado `python3 scripts/poc/fetch-loopback/run.py --run-authorized` repetiu seis cenários SSH/HTTPS com serviços e credenciais sintéticos de loopback, todos aprovados pelo serviço. Não exercitou o IPC, que permanece bloqueado. A recusa inicial não fixa a configuração: alterações posteriores e outras consultas Git ainda podem observar um include ou demais opções, portanto esta etapa não resolve a corrida nem autoriza uso em repositórios reais.

`python3 tests/integration/git_config_snapshot_probe.py -v` passou 5 testes após incluir leitura de configuração sintética por stdin com Git e includes desligados; foi uma consulta local isolada em diretório vazio, sem integração ao fetch.

Uma extensão de `python3 tests/integration/git_config_mount_probe.py -v` passou 6 testes:
na fixture com tmpfs somente de leitura, o destino `file` veio da configuração montada,
e o Git recebeu somente o nome do remoto e a refspec nos argumentos. Antes da busca,
o arquivo original foi alterado para apontar a outro caminho inexistente; a ref obtida
correspondeu ao remoto de fixture montado, preservando HEAD, índice e arquivo. A primeira
execução falhou por uma asserção inserida no teste vizinho; após correção, os seis
passaram. A prova usa configuração sintética sem global e sem credenciais, não captura
ou confirma uma URL, não exercita SSH/HTTPS nem demonstra proteção contra outros
processos, roteamento indireto, contenção integral ou integração com o produto.

Na prova combinada de loopback, `python3 scripts/poc/fetch-loopback/run.py
--run-authorized --probe-mounted-config --probe-pinned-config --probe-reflink-config`
passou novamente os seis casos SSH/HTTPS sintéticos. O protótipo derivou a configuração
montada da URL obtida na cópia reflink e invocou Git pelo nome do remoto; a URL não
foi passada nos argumentos ou ambiente dessa invocação. O processo de teste recebeu a
URL sintética no próprio ambiente para montar a fixture, removendo-a do ambiente dos
subprocessos. Depois da captura, a configuração original foi alterada e o caminho
`.git` foi substituído. Os casos não inspecionam argumentos ou ambiente de todos os
descendentes do Git, não comprovam sigilo da montagem e não incluem configuração real
da conta, confirmação pelo usuário, revogação ou integração com o produto.

Após o proprietário priorizar SSH nesta etapa, `python3 scripts/poc/fetch-loopback/run.py
--run-authorized --ssh-only --probe-mounted-config --probe-pinned-config
--probe-reflink-config` passou cinco casos: host desconhecido, chave de fixture válida,
chave incorreta, chave válida em agente SSH temporário e agente temporário sem identidade.
O agente e o `HOME` são exclusivos da fixture; o processo do agente foi encerrado e
coletado pelo roteiro. O destino foi obtido da configuração montada após reflink e
troca de `.git`. A prova usa configuração SSH sintética e não consulta nem demonstra
compatibilidade ou contenção da configuração, agente ou chaves reais da conta. Ela
não fecha os portões de confirmação, roteamento, concorrência e IPC das ADRs 029/043.

Pesquisa adicional, OpenSSH 10.6p1: `python3 tests/integration/ssh_config_probe.py -v`
passou 3 casos sem conexão de rede e com arquivos de configuração sintéticos. Um
include alterou host, usuário, porta e proxy; opções de linha de comando prevaleceram
para os campos verificados naquela fixture. A consulta `ssh -G`, porém, executou um
`Match exec` sintético: consultar uma configuração arbitrária dessa forma não é uma
leitura segura. Não se deve generalizar a precedência observada a todas as opções.

Repetida a prova combinada com `--ssh-only`: os seis casos passaram. Um caso adicional
usou agente temporário com `ssh -F /dev/null`, opções explícitas e arquivo known_hosts
sintético; o fetch funcionou e uma configuração de fixture em HOME contendo `Match exec`
não foi executada. É uma pesquisa de compatibilidade restrita: ignorar configuração
não demonstra a recusa exigida pela ADR 043, não verifica se configurações ignoradas
alterariam intenção ou rota e não define como capturar known_hosts da conta, preservar
opções legítimas, impedir alterações concorrentes ou conter todos os subprocessos.

A ampliação de `python3 tests/integration/ssh_config_probe.py -v` passou 6 casos.
Com `HostName`, porta e proxies fixados por opções, `ssh -G` ainda executou o `Match
exec` da fixture; um include também introduziu o comando. Outra fixture verificou
ausência do arquivo, criou-o em seguida e observou que a consulta posterior o abriu e
executou o comando sintético. A sequência é deliberadamente coordenada e demonstra
uma corrida possível, não mede sua frequência. Nenhum caso acessou a configuração
real da conta ou realizou conexão. A candidata conservadora de recusa está na ADR 043
e continua sujeita a projeto, demonstração e aceite.

Uma prova adicional de presença relativa a descritor, em fixture, não abriu nem
interpretou o conteúdo de `.ssh/config`: a presença de arquivo regular, link ou FIFO
foi recusada; link em `.ssh` e erro simulado de acesso resultaram em erro. Os 12 testes
do roteiro passaram. Dois testes ilustram limites: um arquivo pode aparecer após a
checagem e o diretório `.ssh` pode ser substituído enquanto um descritor ainda aponta
para o anterior. É um protótipo Python, não um controle de produto; não cobre montagens,
identidade segura do HOME, todas as fontes SSH ou acesso concorrente integral.

Na inspeção somente de arquivos de sistema deste Fedora, `/etc/ssh/ssh_config` existia
e incluía `/etc/ssh/ssh_config.d/*.conf`; `50-redhat.conf` incluía
`/etc/crypto-policies/back-ends/openssh.config`, acessível no ambiente. Não foi lida a
configuração SSH pessoal. Isso mostra que recusar a mera presença da configuração de
sistema bloquearia este ambiente, enquanto `-F /dev/null` não demonstrou preservar a
política criptográfica Fedora. As alternativas ainda não foram validadas ou aceitas.

## Fetch com Git do sistema · ADR 045

Após a escolha do proprietário pela direção de PhpStorm e VS Code, Fetch passou a
aceitar configuração Git do projeto confiável, inclusive includes, e usar a configuração
SSH do sistema e da conta. A confiança agora abrange os riscos descritos na ADR 045;
os controles de captura e confirmação das ADRs 029/043 não são reivindicados.

`cargo test --locked --test git fetch_upstream_ -- --test-threads=1`: 9 passaram e 2
foram ignorados (transporte autorizado e prazo integral). O caso de transporte foi
executado separadamente por `python3 scripts/poc/fetch-loopback/run.py --run-authorized
--ssh-only`: sete cenários passaram, incluindo host desconhecido, chave válida e
incorreta, agente temporário com e sem identidade e `core.sshCommand` local prevalecendo
sobre configuração global sintética. Nenhum servidor, conta ou chave real foi usado.
`cargo test --locked --lib fetch_ -- --test-threads=1`: 11 passaram. `cargo clippy
--all-targets --locked -- -D warnings`, `cargo fmt --check`, `npm run typecheck` e
`npm run lint` passaram. `npx vitest run tests/unit/git.spec.ts
tests/unit/git-status-bar.spec.ts`: 19 passaram. O build Tauri release passou com aviso
de tamanho de chunks do Vite.

No desktop, com `scripts/poc/run-desktop-isolated.sh` e repositório descartável, o Fetch
pelo painel atualizou a ref remota sem mudar HEAD; Pull posterior funcionou e uma nova
solicitação após revogação foi recusada. A primeira execução falhou porque o teste
consultou o botão antes do término da atualização inicial; após aguardar o botão, a
repetição passou. Houve avisos de GVfs e barramento de acessibilidade; leitor de tela
e revogação durante Fetch pelo IPC não foram testados nessa primeira execução. O prazo
integral de 120 s ainda não tinha sido repetido. O proprietário ainda não testou esta implementação no
Interflora; a compatibilidade com sua configuração real não é presumida.

Na validação posterior, `cargo test --locked --test git -- --test-threads=1` passou
60 testes, com 3 ignorados (transporte autorizado, prazo integral e medição). O teste
de transporte autorizado já foi executado separadamente na rodada acima. `npm run
test:unit` passou 146 testes em 26 arquivos, com 1 todo; o jsdom avisou que
`HTMLCanvasElement.getContext` não está implementado.

O teste desktop foi ampliado para iniciar Fetch pelo IPC em conexão HTTPS sintética
de loopback que não responde e revogar confiança após o servidor aceitar a conexão.
O cliente fechou a conexão, a resposta identificou a operação, retornou `CANCELLED`
e informou `mayHaveChanged=true`; uma nova requisição foi recusada por falta de
confiança. O HOME e o D-Bus eram temporários, sem agente da conta e com rede isolada.
A primeira tentativa falhou porque o teste tratou o envelope interno do canal Tauri
como evento; após corrigir o tratamento, a repetição passou. Esta prova não usa SSH
real, não demonstra rollback nem valida acessibilidade; houve avisos de GVfs e AT-SPI.

O teste ignorado de prazo integral foi executado separadamente com HOME temporário:
`cargo test --offline --locked --test git fetch_upstream_full_production_deadline_collects_process
-- --ignored --exact --test-threads=1` passou em 120,05 s. Em conexão local que não
responde, o serviço retornou timeout com possível alteração e a conexão foi encerrada;
o teste chama o serviço diretamente, não o desktop.

## Seleção parcial: prévia em memória

O proprietário pediu a implementação a partir da seleção parcial, descarte e stash. A ADR 030 registra a autorização de implementação; seus portões continuam aplicáveis. Implementado cálculo limitado em `src-tauri/src/services/git_selection.rs`, sem IPC ou acesso a Git. A primeira compilação dos testes falhou como esperado porque o módulo ainda não existia. Em seguida, `cargo test --locked --test git_selection` passou testes de substituição, caminho inverso, BOM/CRLF/EOF, linhas repetidas, entrada inválida e limites, seleção integral sobre combinações de texto, ausência do conteúdo do projeto no debug e prévia em repositório descartável que compara os bytes do índice, arquivo e outra entrada staged. Não implementa stage/unstage, IDs vinculados a janela, sessões, detecção de alterações concorrentes, tratamento de atributos, nem escrita segura do índice; T010–T013 permanecem abertas.

A implementação parcial recebeu registro de sessões em memória com limite de quatro por workspace, 16 no total e expiração verificada no próximo acesso. Testes usam janelas, identidades e revisões sintéticas para verificar recusa entre janelas/workspaces, invalidação por geração e mudanças de estado, cotas e limpeza explícita. Ainda não há coleta real de revisões, criação de sessões pelo IPC ou mutação do índice; a limpeza foi ligada a `GitService::forget_workspace` e ao início do encerramento após revogar confiança, mas o fluxo completo pelo IPC precisa de validação com sessões reais; não se demonstra proteção do aplicativo por esses testes isolados.

A prévia interna passou a ter identificação própria e consumo único; uma nova tentativa invalida a confirmação anterior, inclusive em erro, e a sessão limita o total a 128 prévias. Testes adicionais exercitam essas propriedades sem gravar índice; falta a confirmação explícita e a revalidação no fluxo real do aplicativo.

Os IDs de linhas agora são agrupados em blocos contíguos de alterações, permitindo selecionar linhas individuais ou coletar as linhas de um bloco. Isso ainda não é navegação ou seleção disponível na interface.

No mecanismo existente de `index.lock`, uma fixture substituiu o lock por outro arquivo antes da confirmação: o teste falhou inicialmente porque o arquivo substituído era renomeado como índice. O mecanismo agora compara dispositivo e inode do lock aberto com o caminho e recusa múltiplos hardlinks antes do rename; mantém o descritor aberto durante a troca. `cargo test --locked --lib index_commit -- --test-threads=1` passou 2 testes de lock substituído e hardlink; `cargo test --locked --lib conflict_ -- --test-threads=1` passou 8 regressões de conflito e recuperação, e Clippy passou. Uma tentativa inicial com filtro `--exact` incompleto executou zero testes; o teste correto foi então executado e revelou a falha. A verificação de identidade não torna atômicos o teste e o rename contra um processo externo que ignore o protocolo de lock; a seleção parcial continua indisponível.

Após os testes de sessão, blocos, confirmação e lock, `cargo test --locked --test git_selection` passou 20 testes; `cargo test --locked --lib -- --test-threads=1` passou 94 e ignorou 1; Clippy passou. Uma execução intermediária da suíte de seleção falhou para texto idêntico enquanto a verificação estava sendo acrescentada; a repetição após recompilar passou. Os resultados não validam a jornada de seleção no aplicativo.

Após reforçar o lock compartilhado e ligar a limpeza interna de seleção à revogação, `cargo test --locked --test git -- --test-threads=1` passou 57 testes e ignorou 3 (loopback autorizado separado, prazo integral de 120 s e medição). A suíte não testa seleção parcial pelo aplicativo, ainda indisponível.

A primeira regressão para seleção da primeira linha com BOM falhou, pois o marcador estava unido à linha. O cálculo foi alterado para manter o BOM como prefixo do arquivo e recusar diferença de BOM entre os lados; os testes de seleção foram repetidos após a correção. A leitura de comparação passou a conservar identidade, modo, timestamps e digest do arquivo aberto, e revalida o caminho depois da leitura. Uma alteração após a última verificação ainda pode ocorrer; esta etapa não conecta a seleção ao índice.

A leitura do arquivo de trabalho foi extraída em uma estrutura interna que conserva identidade, modo, timestamps e digest; a comparação reabre o caminho de forma restrita após ler e recusa discrepância. Em fixtures locais, dois testes passaram para alteração de conteúdo, modo, substituição do arquivo e troca por arquivo ou symlink durante a leitura; os dez testes de comparação existentes passaram. A prévia isolada passou 21 testes, incluindo BOM e os limites de 128 KiB/512 linhas. A revalidação não impede mudanças depois da última verificação; índice, HEAD, atributos e integração à sessão ainda precisam ser ligados.

A cópia isolada passou a registrar a identidade do diretório `.git`, o digest do conteúdo de HEAD e o digest opcional do índice. Um teste com fixtures SHA-1/SHA-256 verificou esses valores e detectou alterações na cópia privada de HEAD e do índice. A verificação reabre esses arquivos por descritores restritos e volta a comparar a identidade do `.git` original. Não demonstra integridade de todos os objetos, elimina corridas ou valida ainda os atributos necessários à seleção.

A prova `python3 tests/integration/git_stash_probe.py -v` passou 4 testes após verificar que `git stash drop` recusa um OID de fixture e preserva as duas entradas. A identificação para remoção segura continua sem solução. Após as mudanças na cópia Git, a suíte da biblioteca passou 97 testes e ignorou 1; a suíte Git passou 57 e ignorou 3; Clippy e os 21 testes da prévia interna passaram.

Após a verificação adicional de HEAD e índice na cópia, a mesma medição exploratória de histórico passou: 29,462 ms para 1 commit (28.582 bytes em `.git`) e 27,439 ms para 54 commits, retornando 50 (53.966 bytes). É uma amostra sem controle de aquecimento ou RSS/PSS; não permite atribuir diferenças à mudança nem estabelecer limite de desempenho.

`python3 tests/integration/git_selection_sandbox_probe.py -v` passou com Bubblewrap 0.13.1 e Git 2.56.1, em fixtures SHA-1 e SHA-256: um blob foi criado e a entrada correspondente alterada numa cópia privada, preservando outra entrada staged; HEAD, índice, objetos e arquivo do repositório original permaneceram iguais. O caminho externo de fixture não estava visível na montagem. Trata-se de uma prova local, sem integração ao ArP, sem validação de ausência de execução auxiliar, atributos, concorrência, importação, cotas ou tratamento de falhas; Bubblewrap não foi adicionado como dependência.

O serviço Git passou a preparar candidatos internos de seleção usando cópia isolada e revisões reais de HEAD, índice e arquivo. Testes de fixture cobrem prévia para alterações staged e unstaged, recusa de janela incorreta, confiança revogada, symlink, cancelamento, tamanho excessivo, arquivo novo e mudança de modo. O pedido não é desserializável no IPC e a resposta não é serializável; a política de atributos está explicitamente não verificada e impede a confirmação. Ainda faltam coleta/revalidação de atributos, integração à interface e escrita segura.

A prévia interna agora reabre o alvo guardado pelo backend e compara revisões recapturadas antes de retornar bytes. Em fixtures, a prévia foi recusada após mudanças no arquivo, no índice, na referência de HEAD mantendo o mesmo commit e após revogação seguida de nova confiança. Os pedidos internos não são desserializáveis nem as respostas serializáveis no IPC. Os testes ainda não cobrem a política real de atributos, confirmação com escrita, interface ou a corrida após a última revalidação.

Após vincular o caminho ao backend e recapturar revisões, `cargo test --locked --test git_selection` passou 27 testes; `cargo test --locked --lib internal_selection -- --test-threads=1` passou 8 e Clippy passou. Os testes incluem que janelas diferentes não podem cancelar a prévia de outra sessão e que uma sessão sem alvo vinculado ou política validada não libera confirmação. Permanecem não exercitados pelo IPC a prévia, a confirmação e a escrita no índice.

A validação de relatório de atributos foi testada com saída sintética e com `git check-attr -z` em fixture: ausência das seis regras aceitas passou, e um filtro configurado foi recusado. Também foram recusados dados truncados, duplicados e de outro caminho. `cargo test --locked --test git_selection` passou 28 testes. A função ainda não está ligada à captura de atributos nem verifica configuração global ou sistema; não libera confirmação. O primeiro Clippy após a alteração apontou uma sugestão de iteração e foi ajustado.

O candidato interno recusa atributos existentes na árvore de trabalho, no índice ou no HEAD nos diretórios ancestrais, além de `.git/info/attributes` e links simbólicos. As regressões passaram em 10 testes internos de seleção, incluindo atributos somente no índice ou HEAD; os testes de limites de caminhos e de consultas também passaram. Essas verificações não são atômicas e não cobrem as fontes globais ou do sistema.

`python3 tests/integration/git_selection_attributes_probe.py -v` passou 4 testes locais com Git 2.56.1: `core.autocrlf=true` converteu CRLF apesar de `text` e `eol` não especificados; atributos globais configurados e do caminho XDG padrão foram reconhecidos sem arquivo local; `hash-object --no-filters --stdin` não executou um filtro clean da fixture, que foi executado ao usar `--path`. A prova usa Git diretamente e não valida o isolamento, a política completa ou escrita no ArP. A suíte Rust da biblioteca passou 109 testes e ignorou 1; a suíte Git passou 57 e ignorou 3; `git_selection` passou 28; Clippy passou. Seleção no aplicativo permanece indisponível.

O build `npm run tauri -- build --no-bundle -- --locked` passou, com aviso de chunks grandes do Vite. Na primeira tentativa desktop, `git-file-comparison.spec.ts` falhou ao iniciar a comparação pelo roteiro com namespace de usuário: nesse namespace, `stat` apresentou Git e bibliotecas do sistema como UID 65534, enquanto o isolamento exige proprietário UID 0. Em D-Bus privado sem namespace de rede, com fixture nova e o portal simulado configurado para as duas aberturas, o mesmo teste passou, incluindo preservação de índice, arquivo e HEAD. Uma tentativa intermediária foi interrompida porque o portal tinha somente uma resposta e a segunda abertura exibiu o seletor real. O ambiente emitiu avisos de GVfs e do barramento de acessibilidade; não houve validação automatizada de acessibilidade. A comparação existente foi exercitada, não a seleção parcial, ainda indisponível.

`python3 tests/integration/git_selection_index_flags_probe.py -v` passou para os dois sinalizadores: `update-index --index-info` numa cópia do índice eliminou `assume-unchanged` ou `skip-worktree` da entrada substituída, preservou outra entrada e deixou índice original e arquivo intactos; o Git gravou um objeto na fixture. O primeiro teste de recusa no serviço falhou porque o candidato aceitava a entrada; após acrescentar consulta isolada e recusa conservadora, os 11 testes `internal_selection` passaram. Não se demonstrou suporte aos demais sinalizadores, extensões, concorrência ou escrita de produto.

Em repetição da prova, a outra entrada também possuía `skip-worktree`: seus dados de estágio e sinalizador permaneceram iguais no índice privado, tanto ao substituir entrada com `assume-unchanged` quanto com `skip-worktree`. A prova isolada com Bubblewrap para SHA-1 e SHA-256 também passou novamente. São fixtures diretas, não demonstram preservação de todas as extensões nem implementam escrita no ArP.

Foi acrescentado um verificador interno e limitado para comparar relatórios `ls-files --stage -z` antes e depois do preparo: verifica o modo e OID esperado do alvo e que as demais entradas permanecem iguais, recusando registros malformados ou duplicados. A verificação isolada não captura flags ou extensões, não está ligada à preparação de produção e não autoriza escrita. A primeira compilação usou uma API instável e foi corrigida antes da repetição dos testes.

Os 29 testes de seleção passaram após a inclusão do verificador. Em seguida, uma fixture adicional produziu relatórios Git reais com um nome contendo newline e confirmou que uma atualização em índice privado preservou a entrada não selecionada e o índice original; os dois testes específicos do verificador e o Clippy passaram. A fixture não exercita o executor de produção nem comprova flags, extensões ou concorrência.

O parser do relatório deixou de alocar uma lista de campos para cada cabeçalho; regressões adicionais recusam registros duplicados, entrada em conflito e relatório maior que o limite. A suíte passou 30 testes; os dois testes específicos foram repetidos após a edição e passaram, assim como o Clippy. A integração do verificador ao preparo seguro continua pendente.

Na T023, `tests/unit/ai-settings.spec.ts` passou 9 testes, incluindo reabrir a escolha de cada ferramenta com IPC simulado e falha de gravação visível. `cargo test --locked --test ai_mock ai_preferences -- --test-threads=1 --nocapture` passou 4 testes, incluindo leitura em novo processo para ambas as escolhas e concorrência em fixture. A primeira versão do teste concorrente exigiu sucesso em todos os acessos e falhou com `Unauthorized`; a regressão registra explicitamente recusas e aceita apenas registro válido ou essa recusa, observando três recusas na execução repetida. Isso não comprova proteção contra sobrescrita de escolha obsoleta, nem simula primeira abertura ou adiamento, ainda dependentes da T024. Typecheck e ESLint do teste passaram; nenhuma ferramenta real foi executada.

Na T024, o serviço distingue ausência de registro de escolhas v1 existentes, inclusive `none`, sem suprimir erros de leitura; o acesso ainda exige workspace. Um componente Vue isolado emite decisões de configuração, escolha de nenhuma ou adiamento, sem executar ferramenta ou gravar dados. O teste inicial Rust falhou por API ausente e depois passou; o teste inicial Vue falhou por componente ausente e depois passou. A suíte filtrada Rust passou 5 testes; os testes Vue de configuração inicial e preferências passaram 13; typecheck, ESLint e Clippy passaram. O componente não foi integrado e não existe comando IPC de configuração inicial. Sobreposição do diretório de dados com projeto futuro e controle de escolha obsoleta seguem sem solução validada; não foi demonstrado fluxo desktop nem acessibilidade.

A suíte completa `cargo test --locked --test ai_mock -- --test-threads=1` passou 16 testes e ignorou uma chamada real. A regressão de reinício também confirma que uma escolha explícita `none` é reconhecida como completa pelo serviço com workspace em outro processo. Isso não valida configuração ou adiamento antes de abrir projeto.

Na T023, o componente isolado de configuração inicial ganhou regressões para adiar após escolher ferramenta sem emitir salvamento, exibir ferramenta ausente e bloquear controles durante gravação. `npm run test:unit -- tests/unit/ai-initial-setup.spec.ts tests/unit/ai-settings.spec.ts` passou 16 testes. O componente não está ligado ao aplicativo: essas verificações não demonstram persistência do adiamento, primeira abertura ou prevenção de escrita obsoleta, e a T023 permanece aberta.

Continuação da T023: a interface de preferências com IPC simulado testa a troca de Claude para Codex e a reabertura da nova escolha. A primeira execução falhou porque a fixture não fornecia opções de ferramenta; após correção, os dois arquivos de testes Vue passaram 17 testes. `cargo test --locked --test ai_mock ai_initial_absence_remains_pending_in_a_new_process -- --test-threads=1` passou: a ausência de registro foi reconhecida como pendente em outro processo, com workspace e sem criação de arquivo. Não é um teste do botão de adiamento nem de acesso sem workspace. ESLint, typecheck e `cargo fmt --all -- --check` passaram.

Outra regressão com IPC simulado verifica que uma falha ao trocar de ferramenta é apresentada sem fechar o diálogo e que a escolha anterior aparece ao reabrir. `npm run test:unit -- tests/unit/ai-settings.spec.ts` passou 11 testes; ESLint e `git diff --check` passaram. O armazenamento real não é exercitado nesse cenário.

Na leitura inicial vinculada a workspace, a regressão `ai_preferences_reject_project_storage_and_corrupt_records` também confirmou recusa de pasta de dados dentro do projeto sem criar diretório. O teste Rust filtrado passou. Essa verificação não resolve a seleção de projeto futuro nem autoriza acesso sem workspace.

Foi preparada a regressão `ai_preferences_reject_stale_choice`, temporariamente ignorada porque a gravação condicional não existe. Sua execução explícita com `cargo test --locked --test ai_mock ai_preferences_reject_stale_choice -- --ignored --test-threads=1` falhou: após duas leituras e uma gravação mais recente, a gravação seguinte foi aceita. A API atual não recebe a revisão observada; o teste deverá ser adaptado quando o contrato condicional for introduzido. Este cenário sequencial não demonstra corrida entre processos.

Uma prova do mecanismo candidato abriu duas descrições independentes do diretório privado já validado: `cargo test --locked --lib private_directory_locks_contend_and_release -- --test-threads=1` passou, mostrando recusa não bloqueante enquanto o primeiro descritor mantém `flock` e sucesso após seu fechamento. Ambos os descritores estão no mesmo processo; o teste não comprova comportamento entre processos, substituição de diretórios ou coordenação dos gravadores, e o bloqueio ainda não está integrado às preferências. `cargo fmt --all -- --check` passou.

Uma segunda prova iniciou outro processo do binário de testes, que recebeu recusa enquanto o pai mantinha o bloqueio e conseguiu adquiri-lo após liberação. Após a saída normal do filho, o pai voltou a adquiri-lo. `cargo test --locked --lib private_directory_lock -- --test-threads=1` passou os dois testes. Isso não valida morte abrupta, troca do diretório ou integração dos gravadores.

Uma terceira prova iniciou um processo de teste que adquiriu o bloqueio, confirmou a recusa no pai e então foi encerrado pelo próprio teste; após a coleta do filho, o pai adquiriu o bloqueio. A execução filtrada `cargo test --locked --lib private_directory_lock -- --test-threads=1` passou três testes. Não demonstra segurança contra troca do diretório, isolamento de outros escritores ou integração ao armazenamento de preferências.

Na prova de substituição, o diretório privado bloqueado foi renomeado e outro diretório privado criado no mesmo caminho. Foi possível adquirir simultaneamente um bloqueio sobre cada inode. `cargo test --locked --lib private_directory_lock -- --test-threads=1` passou quatro testes; o novo teste demonstra uma limitação, não uma proteção. O bloqueio de diretório sozinho não deve ser integrado como garantia de exclusão.

A mesma prova foi ampliada para gravar por cada `WorkspaceRoot` fixado depois da substituição. Os bytes escritos pelo descritor original permaneceram no diretório renomeado; os do novo descritor ficaram no caminho atual. Os quatro testes filtrados passaram novamente. Isso sugere que operações ancoradas podem evitar atingir o outro inode, mas uma gravação no diretório removido do caminho pode parecer bem-sucedida sem alterar as preferências atuais; a prova não estabelece recusa segura nem resolve a restauração concorrente do diretório anterior.

`python3 tests/integration/ai_lock_namespace_probe.py -v` passou duas provas locais de socket Unix abstrato: um segundo processo no mesmo namespace de rede recebeu `EADDRINUSE`, enquanto outro processo em namespace de rede distinto conseguiu vincular o mesmo nome. O subprocesso isolado foi criado com `unshare --user --map-root-user --net`; não houve chamada de rede externa. Esse experimento testa apenas a primitiva Linux, não o ArP, e não demonstra exclusão entre namespaces que compartilhem a pasta de dados.

## Relato do proprietário · sincronização SSH pelo ArP · 2026-12-29

Após o roteiro manual com o repositório de demonstração `piterog/test_arpi`, o proprietário relatou que tudo funcionou conforme descrito e destacou a apresentação de **Push em andamento** seguida de **sucesso**. O roteiro proposto incluía Push pelo ArP, alteração sintética em segundo clone e Fetch/Pull no primeiro workspace. Este registro reproduz o relato; não houve observação independente pelo agente, nem foram informados hash final, versão exata do executável ou detalhes de cada etapa.

O resultado é evidência manual positiva para o fluxo descrito, não cobre SSH com host desconhecido ou autenticação inválida, HTTPS, cancelamento, leitor de tela ou outros ambientes. Não equivale, por si só, ao aceite integral da US1. Detalhes e demais testes em [inventário US1](027-us1-git-inventario.md).

## Execução T054 · geração de confiança e estado vivo · 2026-12-29

Corrigida a revalidação da geração de confiança para requisições comuns enfileiradas e respostas de sucesso IPC. Testes de serviço, IPC e interface foram ampliados. A regressão de stage após mudança externa confirmou uso do conteúdo atual do disco; não há revisão observada nesse contrato. A ADR 046 é proposta pendente e T054 permanece aberta. Resultados e matriz em [inventário US1](027-us1-git-inventario.md).


## ADR 046 aprovada · seleção observada · 2026-12-29

Após aprovação do proprietário, implementado stage/unstage observado com token de
status e recusa de revisão divergente. Regressões de serviço, interface e desktop
passaram no escopo registrado no [inventário](027-us1-git-inventario.md). A lacuna
anterior de seleção sobre estado vivo não está mais exposta pelo IPC; limites e
corridas posteriores à conferência permanecem explícitos na ADR 046.


## T055 · ciclo de vida de Fetch, Pull e Push · 2026-12-30

A revisão confirmou prazo de 120 s definido antes de aguardar a trava por dispositivo/inode
do repositório, token de cancelamento comum e coleta do grupo de processos em
`Context::collect`. Falha de coleta retorna `CleanupFailed`; cancelar ou expirar não
promete desfazer efeitos já produzidos. O registro IPC usa o mesmo tipo de operação
longa para as três sincronizações e valida o dono do cancelamento.

Foram ampliados os testes existentes de conexão local parada e revogação: apesar dos
nomes históricos `fetch_upstream_*`, agora exercitam Fetch, Pull e Push em fixtures
independentes. A recusa após cancelamento informa possível alteração e a prova de
revogação exige EOF na conexão, sem serviços ou credenciais externos.

A prova `service_cancels_hook_and_serializes_across_windows` foi ampliada para status,
Fetch, Pull e Push esperando a mesma raiz em outra janela. Confere que não concluem
durante a mutação, que a espera é cancelável e que o hook é coletado; o conteúdo staged
continua presente, demonstrando ausência de rollback presumido. O teste ampliado passou
separadamente em 1,59 s.

A suíte Git passou 66 testes e ignorou três especiais em 26,03 s. A prova integral de
prazo foi iniciada explicitamente em seguida: o nome histórico
`fetch_upstream_full_production_deadline_collects_process` agora executa as três
operações em paralelo, em raízes e servidores locais distintos. O resultado
final é registrado na continuação desta seção.


### Resultado da prova integral e limites da T055

`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git fetch_upstream_full_production_deadline_collects_process -- --ignored --exact --test-threads=1`
passou: um teste com três operações/fixtures concorrentes em 120,19 s. Cada caso exigiu
`Timeout`, `mayHaveChanged=true`, duração entre 115 e 135 s e EOF na conexão local.
Não se trata de três testes independentes reportados pela suíte.

A prova final de serialização ampliada passou em 1,73 s, incluindo a consulta bem-sucedida
em outro repositório enquanto o primeiro permanece ocupado. As seis regressões de
`cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ipc -- --test-threads=1`
passaram: cancelamento idempotente, propriedade dos IDs, encerramento do workspace,
limites de concorrência e entrega após cleanup, entre os cenários existentes.
Clippy com `--all-targets -- -D warnings`, formatação Rust e `git diff --check` passaram.

As provas foram executadas por subprocessos com HOME/XDG temporários e Cargo offline.
Os testes de conexão usam somente loopback; os próprios testes descartam as fixtures.
Não foram usados GitHub, credenciais da conta ou projetos profissionais. Os testes de
transporte SSH/HTTPS autenticado e a medição de histórico continuam ignorados na suíte
padrão e não são critérios satisfeitos por esta prova de ciclo de vida.

O timeout acima chama o serviço diretamente. No IPC, o watchdog do registro de operações
também tem orçamento de 120 s e solicita cancelamento; conforme qual limite for observado
primeiro, o retorno pode ser `Cancelled` em vez de `Timeout`. A mensagem deve ser avaliada
na T056; esta rodada verifica o prazo e a coleta, não equivalência de diagnóstico entre
serviço e interface. Cancelamento não desfaz refs, índice ou arquivos já alterados.


As quatro regressões de `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib core::operation::tests -- --test-threads=1` passaram em 0,14 s, incluindo encerramento e coleta do grupo com descendente, limites e estados terminais. A T055 foi concluída no escopo dessas fixtures e mecanismos existentes; não foram necessárias alterações no serviço de produção.


## T056 · feedback, estado e teclado · 2026-12-30

A revisão corrigiu duas lacunas do rodapé: o aviso `mayHaveChanged` agora vale também
para Pull/Push, e falha da chamada de cancelamento aparece como alerta sem encerrar
artificialmente o loading. O indicador aguarda o resultado real. Sem solicitação local,
CANCELLED é apresentado como interrupção de causa não discriminada (cancelamento,
revogação ou limite de tempo); TIMEOUT preserva a mensagem específica de prazo.
Não se presume que o contrato atual informe a causa exata do watchdog.

| Cenário | Verificação |
| --- | --- |
| Progresso e sucesso | Loader no botão, região acessível, check de três segundos e substituição pelo loading seguinte; regressões existentes preservadas. |
| Erro e incerteza | Matriz TIMEOUT/CANCELLED para Fetch, Pull e Push, sem check e com aviso de possível alteração. |
| Obsolescência e autorização | STALE/UNTRUSTED/UNAUTHORIZED limpam o indicador e exibem alerta; seleção observada exige atualização após STALE. |
| Cancelamento recusado | Alerta de falha do pedido e loading mantido até a resposta real, sem declarar sucesso do cancelamento. |
| Revogação/desmontagem | Cancelamento solicitado e resposta tardia não entregue como sucesso à interface desmontada. |

A primeira execução completa falhou por expectativa de evento após desmontagem no
novo teste e por um mock antigo de EditorPanel sem `view()`, alcançado pelo temporizador
de sessão. O teste de desmontagem passou a observar o callback e a chamada de cancelamento;
o mock de workspace foi completado. A repetição de `npm run test:unit` passou **163 testes
em 26 arquivos, com um todo**, sem erro não tratado; jsdom manteve o aviso de canvas não
implementado. Typecheck, lint e Prettier passaram.


### Desktop e conclusão da T056

`CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked` passou; Vite
manteve o aviso de chunks grandes. `tests/desktop/git-status-bar.spec.ts` passou com
fixture descartável, HOME/XDG temporários, portal simulado, D-Bus e rede isolados:

- Tab entre branch, Fetch, Pull e Push no rodapé, com conferência de foco e outline.
- Push/Pull ativados por Enter; Tab entre Atualizar status e Fetch no painel e ativação
  de Fetch por Espaço. As âncoras iniciais de foco foram preparadas programaticamente;
  não se afirma navegação integral da aplicação sem mouse.
- Fetch em conexão local parada mostra loading e bloqueia os três controles; Cancelar
  recebe foco e é ativado por Espaço. A conexão fecha, o alerta aparece e não há loading
  remanescente nem check de sucesso.
- Mantidos os cenários de sincronização local, ausência de upstream e revogação durante
  operação pelo IPC, com resposta de cancelamento e aviso de possível alteração.

A execução apresentou avisos de montagem GVfs e falha de acesso ao barramento AT-SPI;
leitor de tela não foi validado. A duração do caso foi 8,3 s. A fixture foi removida
após o teste. Não houve uso de GitHub ou credenciais reais.

T056 concluída nesse escopo. O contrato ainda não distingue a origem de CANCELLED;
a interface preserva essa incerteza em vez de afirmar timeout ou cancelamento manual
sem evidência. Testes especiais de transporte e validações amplas de acessibilidade
permanecem nas frentes correspondentes.


## T057 · Fetch SSH/HTTPS sintético · 2026-12-30

O roteiro foi confrontado com a autorização do proprietário para concluir esta etapa
e com a ADR 045. O README agora descreve o serviço Fetch disponível e distingue as
variantes históricas das ADRs 029/043; configuração montada não é requisito nem garantia
do Fetch atual. Não houve alteração no código de produção ou na política aprovada.

Comandos executados:

```sh
python3 -m py_compile scripts/poc/fetch-loopback/run.py
python3 scripts/poc/fetch-loopback/run.py
python3 scripts/poc/fetch-loopback/run.py --check-isolation
python3 scripts/poc/fetch-loopback/run.py --run-authorized
```

Compilação Python, prévia e pré-verificação passaram; a pré-verificação confirmou
namespace de rede privado com somente loopback. A execução completa terminou com
código zero. Cada cenário abaixo executou explicitamente o teste especial
`fetch_upstream_authorized_loopback_transport`: **dez execuções, dez aprovadas,
nenhuma falha**, com os demais 68 testes filtrados em cada chamada Cargo offline.

| Transporte/cenário | Resultado esperado e observado |
| --- | --- |
| SSH: host desconhecido | Recusa com diagnóstico de host. |
| SSH: chave válida | Fetch concluído. |
| SSH: comando local sobre configuração global | Fetch concluído usando a precedência local. |
| SSH: chave incorreta | Recusa de autenticação. |
| SSH: agente temporário com identidade | Fetch concluído. |
| SSH: agente com configuração isolada | Fetch concluído e marcador de Match exec ausente. |
| SSH: agente temporário sem identidade | Recusa de autenticação. |
| HTTPS: credencial ausente | Recusa de autenticação. |
| HTTPS: helper e credencial fictícios válidos | Fetch concluído com verificação da CA sintética. |
| HTTPS: credencial incorreta | Recusa de autenticação. |

O teste confere o OID remoto nos sucessos, preservação de HEAD, índice e arquivo local,
e diagnóstico de host/autenticação nos casos negativos. Usaram-se HOME, chaves,
known_hosts, agente e certificado temporários; servidores em 127.0.0.1 no namespace
privado, sem credenciais reais ou serviço externo. O roteiro encerra seus serviços e
remove a fixture em blocos de limpeza. Ambiente: Git 2.98.0, OpenSSH 10.6p1,
OpenSSL 4.0.4 e Python 3.15.3.

T057 concluída nesse escopo. A prova chama o serviço Rust diretamente; não valida a
interface desktop, configurações reais da conta, Pull ou Push. Não estabelece snapshot
da configuração ou destino fixo: permanece o modelo de confiança da ADR 045.
As variantes históricas de montagem não foram executadas nesta rodada. A cobertura
SSH/HTTPS de Pull/Push permanece na T058.


## T058 · Pull/Push SSH e HTTPS sintéticos · 2026-12-30

O proprietário solicitou fechar esta parte após conhecer a lacuna da T058. A execução
foi limitada aos cenários sintéticos locais descritos no
[roteiro de transportes](../../specs/009-fedora-git-ia-1-0/us1-git-diario/validacao-transportes.md),
sem serviços externos ou credenciais reais. O item geral da checklist 009 sobre formatos
e operações avançadas continua aberto; esta execução não altera sua aprovação nem
introduz novos contratos. A ADR 022 continua aplicável a Pull/Push.

Implementados o teste especial `sync_upstream_authorized_loopback_transport` e a
[fixture de escrita separada](../../scripts/poc/sync-loopback/README.md). Não houve
mudança no serviço de produção, nas permissões IPC ou na autenticação da conta.
O HTTP desta prova existe somente no roteiro de testes, não no aplicativo.

### Ambiente e identidade

Fedora 45, Git 2.98.0, OpenSSH 10.6p1, OpenSSL 4.0.4, Python 3.15.3,
Rust/Cargo 1.100.1. Base Git `368e84ae8c6977878b89befd24038ad16694c344`, com árvore
local contendo alterações anteriores; o commit isolado não identifica o candidato.
SHA-256 dos arquivos exercitados:

| Arquivo | SHA-256 |
| --- | --- |
| `src-tauri/tests/git.rs` | `b61b78e38da9630d7dfffa28cfb9bf74577d237c1c14eb6794214ce13bc38284` |
| `src-tauri/src/services/git.rs` | `15f443e3442d4837d5fc848436cf9947a19f64df1622ac3ea929e30bf8473182` |
| `scripts/poc/sync-loopback/run.py` | `42436d3d3d7acfbb364d993cae5a7d20685a26fc8e11026a6f6e56455a51230d` |

### Execução e resultados

```sh
python3 -m py_compile scripts/poc/sync-loopback/run.py
python3 scripts/poc/sync-loopback/run.py
python3 scripts/poc/sync-loopback/run.py --check-isolation
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git --no-run
python3 scripts/poc/sync-loopback/run.py --run-authorized
```

Compilação Python, prévia, isolamento e compilação Rust passaram. A prévia não iniciou
serviços; a pré-verificação confirmou namespace privado com apenas loopback.
O roteiro executa Cargo offline com HOME/XDG temporários, explicitando `--ignored
--exact sync_upstream_authorized_loopback_transport` para cada cenário. A repetição
final terminou com código zero: **18 cenários aprovados, oito SSH e dez HTTPS**.
Em cada chamada, um teste passou e 69 foram filtrados.

| Transporte | Operação | Casos aprovados |
| --- | --- | --- |
| SSH | Pull | Avanço; conflito textual; host desconhecido; chave recusada. |
| SSH | Push | Avanço; rejeição por divergência; host desconhecido; chave recusada. |
| HTTPS | Pull | Avanço; conflito textual; credencial ausente; credencial recusada; certificado não confiável. |
| HTTPS | Push | Avanço; rejeição por divergência; credencial ausente; credencial recusada; certificado não confiável. |

Cada cenário usa seu próprio remoto bare. O setup popula o remoto e cria alterações
por CLI local; a operação avaliada usa PullUpstream/PushUpstream no serviço do ArP,
através do protocolo indicado. Push bem-sucedido confere ref remota e preserva HEAD,
índice e arquivos locais. Pull bem-sucedido confere HEAD, conteúdo em disco e índice
e status limpo. Recusas conferem preservação de HEAD, índice, arquivos e ref remota.
Conflito mantém o commit local, identifica MERGE_HEAD remoto, três estágios no índice
e marcadores contendo ambas as versões. Erros exigem diagnóstico e possível alteração;
as duas senhas sintéticas não aparecem na mensagem retornada.

A primeira rodada passou os 18 testes, mas o servidor emitiu duas exceções BrokenPipe
quando o cliente recusou o certificado TLS. O roteiro foi corrigido para contabilizar
BrokenPipe/ConnectionReset/SSLError como desconexão esperada somente durante o caso
de CA inválida, e para invalidar a execução em outras exceções do servidor. A repetição
final contabilizou duas desconexões TLS esperadas e nenhum erro inesperado.

### Isolamento, limpeza e limites

Somente 127.0.0.1 em namespace de rede privado, com capacidades descartadas; HOME/XDG,
chaves, known_hosts, certificado/CA e helper temporários, sem agente ou credencial da
conta. SSH permite apenas comandos exatos de upload-pack/receive-pack nos remotos da
fixture; não oferece shell, forwarding ou senha. HTTPS usa smart HTTP com TLS verificado
e rotas permitidas para os remotos conhecidos. Nenhuma verificação TLS/host foi desligada.

O encerramento coletou o sshd, fechou o HTTPS e aguardou sua thread. A auditoria final
não encontrou outros processos visíveis no namespace além do roteiro e supervisores;
o diretório temporário foi removido. A mesma conferência passou nas duas rodadas.
A observação é limitada aos processos visíveis e não prova isolamento contra processos
maliciosos da mesma conta ou limpeza sob toda falha possível.

Não valida desktop/IPC, conta real, GitHub ou todos os helpers/configurações existentes.
Cancelamento e prazo integral permanecem cobertos pelas provas da T055; não foram
repetidos nos transportes autenticados desta rodada. Não se presume rollback de erro.


### Verificações finais da T058

Com HOME/XDG temporários e cache Cargo/Rustup preservado, passaram:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git -- --test-threads=1
cargo clippy --manifest-path src-tauri/Cargo.toml --offline --locked --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
```

A suíte Git passou **66 testes, sem falhas, com quatro especiais ignorados**, em 58,61 s.
O novo especial de Pull/Push foi executado explicitamente nos 18 cenários acima; os
outros especiais (Fetch autenticado, prazo integral e medição) não foram repetidos
nesta rodada. Clippy all-targets passou em 4,36 s e formato passou. Não houve alteração
frontend e os testes desktop não foram repetidos. T058 concluída no escopo sintético;
a validação real da conta e o aceite US1 seguem nas T059–T064.


## T059 · preparação SSH real · 2026-12-30

Concluído o [roteiro revisável da T060](../../specs/009-fedora-git-ia-1-0/us1-git-diario/validacao-ssh-real.md).
Duas consultas SSH somente de leitura confirmaram a conta GitHub `piterog` e a main
em `e12f0f4e120b12acf60b635619e77e1c7a6175f6`, sem prompts nem alteração de credenciais.
Os dois clones históricos estavam limpos e sincronizados com essa ref. Foi preparada
uma dupla independente em `/tmp/arp-us1-ssh-ocobl1qm`, preservada para o teste,
com uma alteração textual sintética exata e ainda não commitada no principal.
O secundário permanece limpo; ambos rastreiam origin/main no alvo escolhido.

A preparação não executou commit, Push, Fetch ou Pull pelo ArP e não conclui a T060.
O roteiro identifica executável/hash observado, paths, conteúdo, mensagens propostas,
ações do proprietário, verificações de refs/índice/disco, riscos e condições de limpeza.
As consultas CLI não comprovam a interface. Sem alteração de produção, não foram
repetidas suítes do aplicativo. Detalhes em [inventário 027](027-us1-git-inventario.md).


## T060 · SSH real pelo ArP · 2026-12-30

**Concluída no caminho positivo SSH do alvo autorizado.** Após informar que seriam
criados dois commits sintéticos e enviados a `piterog/test_arpi`, o proprietário
solicitou explicitamente concluir a execução. O conteúdo e as mensagens estavam
previamente delimitados no [roteiro T059](../../specs/009-fedora-git-ia-1-0/us1-git-diario/validacao-ssh-real.md).
Nenhuma publicação de código do ArP, alteração de credenciais ou de known_hosts.

### Execução e identidade

O [teste desktop opt-in](../../tests/desktop/git-ssh-real.spec.ts) operou o executável
release pelo WebDriver existente. Stage observado, revisão e confirmação dos dois
commits, dois Push, dois Fetch e dois Pull foram iniciados por cliques na interface,
sem executar essas mutações pela CLI ou chamar git_start diretamente. CLI foi usada
para revalidar o alvo e conferir refs, estado e conteúdo. A única edição intermediária
foi acrescentar a linha sintética aprovada no clone secundário.

Executável: SHA-256 `65df1677ea1cb69e95ea56b7c251123172547087f4ef04fd5adb292f0e2af6ac`,
pacote 0.1.0; sem nova compilação nessa rodada. Teste desktop executado: SHA-256
`eb05497d56979b6d27414e20a67f642083cf25341394ec30901537f2b880cc43`.
Base fonte `368e84ae8c6977878b89befd24038ad16694c344`, com alterações locais anteriores;
o commit não identifica sozinho o candidato. Fedora 45, Git 2.98.0, OpenSSH 10.6p1,
WebDriver wry 0.58.2, Node/WebdriverIO já instalados. Conta SSH GitHub `piterog`,
usuário do serviço `git`, autenticação existente da conta. Os dois clones usaram
identidade de commit sintética local `ArP Demo <arp-demo@example.invalid>`.

D-Bus e diretórios XDG do aplicativo foram isolados pelo harness, preservando HOME e
acesso SSH da conta para esta prova real. Não foi usado namespace somente loopback,
pois o destino explicitamente autorizado foi GitHub. O portal simulado permitiu
somente a sequência principal → secundário → principal da fixture privada identificada
pelo manifest. A autorização e o manifest são obrigatórios no novo modo do portal e
no teste; a suíte comum não executa este teste externo sem opt-in.

Comando de entrada executado:

```sh
ARP_REAL_SSH_APPROVED=1 \
ARP_REAL_SSH_MANIFEST=/tmp/arp-us1-ssh-ocobl1qm/manifest.json \
GTK_USE_PORTAL=1 dbus-run-session -- python3 /tmp/arp-t060-session.py
```

O supervisor temporário iniciou `scripts/poc/test-file-portal.py` com os três caminhos
da sequência e executou `npx wdio run tests/desktop/wdio.conf.ts --spec
tests/desktop/git-ssh-real.spec.ts`, aguardando o resultado e encerrando/coletando o
portal em finally. O próprio wdio encerrou seu driver e removeu seu perfil XDG.

**Resultado: um teste desktop passou em 50,7 s; processo terminou com código zero.**
Os [eventos estruturados](assets/us1-ssh-real/result.json) foram preservados fora de
/tmp. Os valores de duração abaixo medem do clique até a detecção do check, incluindo
a observação pelo WebDriver; não são benchmark do subprocesso Git.

| Operação na interface | Resultado conferido | Duração observada |
| --- | --- | --- |
| Principal: Commit + Push | Primeiro commit `119a865d9903e879caceadbb245ffbf690c47cd2` presente na main remota; worktree limpo. | Push 2631 ms. |
| Secundário: Fetch | origin/main avançou; HEAD, índice, arquivo inicial e ausência do novo arquivo preservados. | 2339 ms. |
| Secundário: Pull | HEAD e índice receberam exatamente o primeiro conteúdo; worktree limpo. | 2070 ms. |
| Secundário: Commit + Push | Segundo commit `041f91094969be34ba369d4ccffd95b375a5a0cb` presente na main remota. | Push 2599 ms. |
| Principal: Fetch | origin/main avançou; HEAD, índice e conteúdo da primeira etapa preservados. | 2324 ms. |
| Principal: Pull | Conteúdo final recebido, HEADs/refs iguais nos dois clones e main remota. | 2221 ms. |

As seis sincronizações verificaram loading, os três botões bloqueados durante execução,
check de sucesso e seu desaparecimento, sem loading remanescente. Capturas persistidas:
[loading](assets/us1-ssh-real/principal-push-loading.png) e
[sucesso](assets/us1-ssh-real/principal-push-success.png). A prova observou a saída do
check dentro do prazo de espera; não mediu separadamente três segundos e a animação.

A conferência final local confirmou dois commits novos desde a base
`e12f0f4e120b12acf60b635619e77e1c7a6175f6`, somente `validacao-ssh-arp.txt` modificado,
HEAD/origin/main iguais a `041f91094969be34ba369d4ccffd95b375a5a0cb`, status limpo e bytes finais esperados nos
dois clones. Sem force, reset, rebase ou alteração dos clones históricos.

### Verificações, avisos e limpeza

Passaram `npm run typecheck`, ESLint do novo teste, Prettier do teste, compilação Python
do portal e conferências de preflight e estado final. Não houve alteração no código
do aplicativo; a suíte Rust e o build não foram repetidos. O teste real não foi
reexecutado após os dois envios: o preflight exige a base inicial para impedir
publicação repetida sobre uma fixture já avançada.

Houve aviso transitório de conexão do driver, interface Settings ausente no portal
simulado, aviso de montagem GVfs, falha de acesso ao AT-SPI e aviso de barramento no
encerramento. O caso e os comandos terminaram com sucesso; leitor de tela não foi
validado. A execução não comprova ausência de avisos nem compatibilidade universal.

O projeto foi fechado pela interface e o PID conhecido do aplicativo já não existia
na conferência final. O driver/perfil e portal foram encerrados pelo harness. A raiz
`/tmp/arp-us1-ssh-ocobl1qm` permanece intencionalmente com clones limpos e capturas;
não foi declarada removida. As evidências selecionadas foram copiadas para docs antes
de eventual limpeza de /tmp. O repositório remoto e os dois commits permanecem no alvo
sob controle do proprietário; nenhuma exclusão remota automática.

T060 concluída para esta conta/configuração e caminho positivo SSH. Falhas de host,
autenticação, conflito, rejeição e TLS mantêm as evidências sintéticas T057/T058; não
foram provocadas neste serviço real. Não é prova de HTTPS real, de todas as configurações
SSH ou de desempenho geral. A US1 ainda depende da revisão/consolidação T061–T064 e
aceite do proprietário; T006–T008 não foram encerradas por esta rodada isolada.


## T061 · revisão das lacunas US1 · 2026-12-30

Confrontados contrato, código atual e falhas registradas em T051–T060. As lacunas
funcionais demonstradas foram tratadas nas T054/T056; a exceção de servidor da T058
foi corrigida no harness, e a falta de evidência autenticada foi coberta por T058/T060.
Não foi identificada falha funcional demonstrada ainda pendente nesse recorte, e não
foi necessário alterar código de produção, contrato ou ADR.

Foram repetidos os dois arquivos Vitest de Git (36 passaram), duas regressões Rust
observed_ e quatro testes do filtro ipc::tests, todos aprovados. O filtro IPC inclui
um caso existente de IA; nenhuma mudança nessa funcionalidade. Rust com HOME/XDG
isolados e Cargo offline. Hashes do serviço/testes e release conferem com T058/T060.
Comandos e a triagem por ocorrência em [inventário 027](027-us1-git-inventario.md).

As provas remotas não foram repetidas nem houve novo envio ao GitHub. Persistem as
limitações aprovadas das ADRs, sem promessa de rollback/atomicidade, e as pendências
de reconciliação documental (T062), consolidação de verificações (T063) e aceite (T064).
T061 concluída nesse escopo; não é declaração de ausência geral de bugs ou conclusão
da US1.


## T062 · Fetch e ADR 045 na documentação · 2026-12-30

Reconciliados módulo Git, contrato 009 e README da fixture com a implementação atual.
Corrigidas as indicações de Fetch ausente/bloqueado e de configuração montada como
requisito de produção; preservados o registro histórico e as provas anteriores.
Documentados os tipos fetchUpstream/fetchCompleted, upstream definido pelo backend,
escopo de branches sem tags/prune, prazo de 120 s, limites e cancelamento incerto.

Distinguida a configuração confiável do produto do HOME/agente/SSH isolados na fixture.
Não há snapshot ou garantia do endpoint, nem promessa de rollback. Pull/Push continuam
na ADR 022; provas de serviço e interface e a rodada SSH real têm escopos distintos.

Conferência estática com código/contratos e ADR 045, links e diff check, sem mudança
funcional, nova bateria ou envio de rede. Detalhes em
[inventário 027](027-us1-git-inventario.md). T062 concluída; consolidação T063 e aceite
T064 continuam pendentes.


## T063 · verificação final da revisão candidata US1 · 2026-12-30

**Concluída no recorte US1 e nos ambientes descritos abaixo.** Resultados estruturados,
hashes de 11 arquivos do serviço/IPC/frontend/testes, tempos dos comandos, amostras de
processos e tentativas inicialmente falhas estão em
[verification.json](assets/us1-final/verification.json).
A árvore permanece local e não commitada: HEAD
`368e84ae8c6977878b89befd24038ad16694c344` sozinho não identifica o candidato.
Nenhum código de produção foi alterado durante esta verificação.

### Ambiente e comandos

Fedora 45 x86-64, kernel 7.3.11-300.fc45.x86_64, Intel Core i7-1355U, 12 CPUs lógicas,
MemTotal 32.526.964 KiB; Node 24.22.3, npm 11.8.0, Rust/Cargo 1.100.1, Python 3.15.3,
Git 2.98.0. WebDriver wry 0.58.2 já instalado. Não houve instalação/upgrade de dependências.

Frontend:

```sh
npm run test:unit
npm run typecheck
npm run lint
npm run format:check
```

Rust, com HOME/XDG temporários, cache Cargo/Rustup preservado, sem agente SSH e Cargo
offline; execução serial de cada suíte para respeitar os limites de cópias Git:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ipc -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib ipc::tests -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib core::operation::tests -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test security -- --test-threads=1
cargo clippy --manifest-path src-tauri/Cargo.toml --offline --locked --all-targets -- -D warnings
cargo fmt --manifest-path src-tauri/Cargo.toml --check
CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked
```

| Verificação | Resultado |
| --- | --- |
| Frontend completo | 163 passaram, um todo, 26 arquivos; Vitest 6,48 s. |
| Tipos, ESLint e Prettier | Passaram. |
| Serviço Git | 66 passaram, quatro especiais ignorados; 18,51 s de testes. |
| IPC integração | Seis passaram. |
| Filtro ipc::tests | Quatro passaram; inclui um caso existente de IA, sem mudar essa funcionalidade. |
| Registro de operações | Quatro passaram, incluindo limites, escopo, estados terminais e coleta do grupo. |
| Segurança | Seis passaram: contratos JSON, permissões, traversal e symlinks com corrida. |
| Clippy all-targets e formato Rust | Passaram. |
| Build release offline | Passou; 59,222 s do comando, incluindo frontend e Rust. Sem empacotamento. |

O build gerou novamente o mesmo SHA-256 do executável validado na T060:
`65df1677ea1cb69e95ea56b7c251123172547087f4ef04fd5adb292f0e2af6ac`.
Os hashes de fontes capturados antes da rodada foram conferidos ao final e não mudaram.

O todo é o caso de clipboard/IME/atalhos nativos do editor, não um teste Git reprovado.
O jsdom avisou que getContext de canvas não está implementado. Vite repetiu o aviso de
chunks maiores que 500 kB. Não se instalaram pacotes nem alteraram limites para ocultar
avisos. A suíte Rust inteira, auditorias de dependências, IA real e empacotamento não
foram executados nesta rodada de US1.

### Desktop da revisão candidata

Fixtures criadas com `python3 scripts/poc/prepare-manual-demo.py`, identificadas por
session.json, em diretórios novos /tmp/arp-poc-validation-*, HOME temporário, perfil
XDG privado e portal simulado. Os testes terminaram com código zero:

| Spec | Escopo conferido | Duração reportada pelo teste |
| --- | --- | --- |
| git-sync.spec.ts | Stage observado, recusa de conteúdo alterado e preservação do índice, atualização, stage/unstage, revisão/commit e sincronização com bare local. | 4,3 s. |
| git-status-bar.spec.ts | Push/Fetch/Pull locais, feedback, foco/Tab/Enter/Espaço, cancelamento e revogação durante conexão parada. | 3,1 s. |
| git-file-comparison.spec.ts | Comparação staged/unstaged somente leitura e preservação de dados; revogação/reabertura e fluxos locais de branches já contidos na spec. | 10,1 s. |
| two-workspaces.spec.ts | Dois projetos/janelas, recusa de ID Git cruzado, independência dos terminais e fechamento. | 3,8 s. |

Sincronização, rodapé e dois workspaces usaram
`bash scripts/poc/run-desktop-isolated.sh <spec> <caminhos-da-fixture>`, com rede/PIDs
em namespaces privados e D-Bus separado. Para git-sync, a sequência do portal foi
repo → remote.git. Dois workspaces usaram uma fixture independente por janela.

A comparação de arquivos passou em D-Bus separado e HOME/XDG temporários, com a
sequência repo → repo e rede normal do host, conforme o ambiente anteriormente
validado em [evidência de isolamento](../poc/evidence/git-isolation.md). O teste usou
somente repositório local de demonstração; Landlock/seccomp do aplicativo permaneceram
ativos, sem fallback de comparação irrestrita. Não houve nova operação Git externa.

Ocorrências antes das execuções aprovadas:

1. O primeiro git-sync falhou ao aguardar Push local habilitado: o roteiro desta rodada
   havia passado apenas repo ao portal, omitindo remote.git. Corrigida a sequência no
   supervisor temporário e repetido com fixture nova; não houve mudança no aplicativo.
2. A comparação recusou isolamento seguro no executor com namespaces externos e o teste
   falhou. Essa limitação já constava na evidência de isolamento; a causa de baixo nível
   não foi estabelecida nesta rodada. A repetição no modo Fedora/D-Bus anterior passou,
   mantendo as proteções internas. Isso não valida comparação nesse executor com namespaces.

Ambas as tentativas inicialmente falhas ficaram distintas dos resultados aprovados.
Não se declarou sucesso para a execução recusada nem se modificou a segurança do
produto. Houve avisos transitórios do driver, portal Settings não implementado, GVfs,
AT-SPI e filhos do D-Bus; leitor de tela não validado. O npm mostrou aviso de versão
mais recente no caso com rede normal; nenhuma atualização foi executada.

### Desempenho observado e limpeza

O supervisor temporário reutilizou `scripts/poc/measure.py`: enumerou somente processos
descendentes do harness desta rodada, selecionou o processo arp-poc mais amostrado de
cada caso e capturou a árvore incluindo WebKit e filhos a intervalos nominais de 0,5 s.
A leitura tem custo próprio, portanto os intervalos reais podem ser maiores. Confirmou
PID/startTicks e UID, sem gravar argumentos de processos. As métricas abaixo são
mínimos/máximos **observados em amostras durante o teste**, não pico garantido ou
medição de idle, startup, projeto PHP médio ou comparação com PhpStorm.

| Cenário aprovado | Amostras | PSS somado observado (MiB) | RSS somado observado (MiB) |
| --- | --- | --- | --- |
| git-sync | 8 | 144.60–366.38 | 268.68–541.20 |
| status-bar | 6 | 142.71–263.59 | 268.98–441.52 |
| file-comparison | 18 | 167.84–387.25 | 321.18–566.82 |
| two-workspaces | 8 | 33.95–526.03 | 52.77–870.20 |

PSS esteve disponível nas amostras finais listadas. RSS pode contar páginas compartilhadas
mais de uma vez e não deve ser comparado diretamente ao PSS. Os mínimos incluem início
da aplicação, antes de toda a interface estar carregada. Dois workspaces incluem duas
janelas, editores e terminais; as faixas não são metas ou prova de regressão/ausência de
vazamento. Não houve benchmark de startup/idle nem comparação de hardware/cenário com
PhpStorm; os limites propostos de PERFORMANCE não foram declarados aprovados.

Nos quatro casos aprovados e nas duas tentativas falhas, nenhum PID observado com a
mesma identidade permaneceu após encerramento (conferência por até três segundos).
Isso é observação da árvore amostrada, não prova sobre processos nunca observados.
Os sete diretórios de demonstração, incluindo os dois preservados inicialmente para
análise, foram removidos após conferir origem/session.json e encerramento; HOME/XDG
privados também encerrados/removidos pelo supervisor e WebDriver. A fixture SSH real
da T060 e os clones históricos não foram tocados.

### Evidências especiais reaproveitadas e conclusão

Os quatro especiais Git ignorados nesta suíte foram: Fetch SSH/HTTPS autorizado,
Pull/Push SSH/HTTPS autorizado, prazo integral de 120 s e medição de primeira página
do histórico. Os três primeiros têm execuções explícitas nas T055/T057/T058, com
código e contratos conferidos nesta rodada; não foram repetidos sem necessidade.
A medição de histórico não foi executada na T063. A T060 permanece prova de SSH real
pela interface com o mesmo hash de release, incluindo dois Push, dois Fetch e dois Pull.
Nenhum novo commit/Push foi enviado ao GitHub nesta rodada.

T063 concluída como consolidação verificável da US1 no escopo e ambientes registrados.
Limitações de namespaces externos, acessibilidade completa, medições amplas e cobertura
real de outros protocolos permanecem explícitas. A decisão de aceite e encerramento
T006–T008 pertence à T064 e ao proprietário; essa rodada não encerra a 1.0 ou US2–US6.


## T064 · consolidação para decisão de aceite US1 · 2026-12-30

Preparada a [proposta de aceite](../../specs/009-fedora-git-ia-1-0/us1-git-diario/aceite.md)
com escopo por critério, evidências T051–T063, identidade do release, resultados e
limitações. Roadmap e changelog atualizados para indicar entrega técnica consolidada,
sem atribuir aceite ainda não fornecido. O proprietário solicitou concluir a etapa;
a decisão sobre o resultado agora apresentado permanece pendente.

O resumo inclui comparação/stage/unstage/commit, Fetch/Pull/Push, erros e revogação,
28 cenários sintéticos de transporte e SSH real pela interface no alvo autorizado.
Verificações finais preservadas: 163 testes frontend e um todo; Git 66 passaram e quatro
especiais ignorados; IPC, registro de operações, segurança, análise estática, build e
quatro specs desktop aprovados nos ambientes da T063.

Riscos e pendências explicitamente apresentados: configurações confiáveis podem
executar/redirecionar no Fetch; sem rollback ou atomicidade geral; comparação recusada
no executor com namespaces externos e aprovada no modo Fedora documentado; leitor de
tela e benchmarks amplos não validados; HTTPS real e todas as configurações de conta
não comprovados. US2–US6 e a matriz geral de formatos permanecem fora deste aceite.
Não se declara a 1.0 concluída nem autorização para publicação/empacotamento.

A revisão candidata foi conferida contra hashes e resultados estruturados da T063;
sem novo teste funcional, alteração de produção ou operação Git remota nesta etapa.
A conferência documental abrange links, estados das tarefas e diff check.

**Decisão do proprietário:** pendente. T064 e T006–T008 continuam abertas até aceite
explícito do escopo e limites do resumo. Após a decisão, registrar data e texto do
aceite e atualizar tarefas/roadmap/changelog; se houver ressalva, manter as tarefas
afetadas abertas. Este registro não antecipa a decisão do proprietário.


## Aceite do proprietário · US1 encerrada · 2026-12-30

Após a consolidação T064, o proprietário recebeu o resumo da entrega, resultados e
limites e a pergunta: “Você aprova o encerramento da US1 nesse escopo e com esses
limites?”. Sua resposta foi **“Sim”**. Este é o aceite explícito do resultado
apresentado, distinto da autorização anterior para executar as tarefas.

Registrado o aceite em [aceite.md](../../specs/009-fedora-git-ia-1-0/us1-git-diario/aceite.md),
roadmap e changelog; marcadas T064 e T006–T008 como concluídas. T009 e T049–T063 já
estavam concluídas. A US1 de Git diário e remoto fica encerrada no Fedora com as
limitações apresentadas, sem modificar contratos ou políticas aprovadas.

Permanecem os riscos de configurações confiáveis, ausência de rollback/atomicidade
geral, limite de namespaces externos da comparação, acessibilidade/benchmarks amplos
não validados e escopo limitado da prova SSH real. US2–US6, matriz geral de formatos,
versões/empacotamento e outras plataformas não são encerrados por este aceite.

Alteração exclusivamente de registro de decisão: sem novo teste funcional, mudança
no aplicativo, commit ou envio remoto. Conferidos links, marcadores das tarefas e
diff check. As seções anteriores de decisão pendente permanecem como histórico da
apresentação anterior à resposta do proprietário.


## Planejamento US5/T026 · Spec Kit · 2026-12-30

Após priorizar US5, o proprietário solicitou speckit-plan e depois speckit-tasks.
Executados os scripts setup-plan e setup-tasks com feature 009 explícita e sem persistir
novo seletor. A branch Git real `003-melhorias-piloto` foi preservada; o identificador
009 retornado pelo setup é contexto de feature, não criação/troca de branch.

Gerados [plano](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/plan.md), pesquisa,
modelo lógico, contrato proposto e roteiro de validação. A fila canônica tasks.md recebeu
31 tarefas pendentes T076–T106: uma de preparação, cinco de fundamento/prova, 23 US5 e
duas de documentação/aceite. Seis tarefas têm oportunidade P em arquivos independentes,
com dependências/gates explícitos; não é autorização de agentes, rede ou chamadas paralelas.
T025 e o aceite US1 foram preservados; T026 permanece aberta.

Duas pesquisas delegadas de somente leitura foram conferidas pelo agente principal.
Leitura do código confirmou bloqueio atual, PathBuf sem handle validado, consulta de
versão não vinculada e ausência de prova de revogação de geração pelo comando IPC
completo. As entidades e extensões de prévia/permit são propostas, não implementação.
A pesquisa consultou documentação primária de fexecve, memfd e fs-verity, sem executar
provas nem selecionar uma delas como mecanismo aprovado.

A primeira entrega executável é pesquisa/prova sintética e orçamento antes do aceite G1.
Sem esse aceite, integração dependente não avança. Qualificação real e promoção de
cada provedor exigem prévia/autorização e decisão próprias; não há bypass para testar
no release nem aprovação automática de versões históricas. Nenhuma CLI real, consulta
--version/--help de provedor, instalação, montagem, alteração de credenciais ou envio
foi executado nesta entrega. Não foram executados testes funcionais: a validação desta
entrega é documental (formato, campos, dependências, links e diff check).


A revisão documental do planejamento também corrigiu o filtro do módulo de testes
validation_gate_tests (evitando validar por zero testes), a ordem da fixture desktop
para demonstração de G2 e a custódia do handle após consumo do permit: token consumido
não fecha o recurso antes da geração; a operação o libera após encerramento/coleta.
Essas correções são de desenho/tarefas; nenhuma alteração funcional foi executada.


## US5 · entrega A iniciada · T076–T080 · 2026-12-30

O proprietário solicitou iniciar o desenvolvimento do plano. Executadas baseline,
definição de ameaça, matriz de experimentos, provas sintéticas e medições, sem integrar
um mecanismo ainda não aprovado. T081/G1 é o próximo portão de decisão do proprietário;
T026 e a geração de produção continuam bloqueadas.

### Baseline e escopo da execução

[baseline.json](assets/us5-identity/baseline.json) registra branch
`003-melhorias-piloto`, HEAD `368e84ae8c6977878b89befd24038ad16694c344`, árvore local
já alterada, kernel e hashes de 12 arquivos de produção/testes/probes. Os dez arquivos
que não são probes permaneceram com os mesmos hashes ao final. Nenhum código do
aplicativo, contrato IPC ou versão aceita foi alterado nesta entrega.

Inspeção somente de metadados encontrou codex e claude por symlinks, com destinos
regulares da conta de 317.412.152 e 326.460.080 bytes. Rótulos dos diretórios de
instalação não foram tratados como versões consultadas. Não executados --version,
--help ou geração das CLIs reais; nenhum login, credencial, instalação ou envio de IA.
Workspace Btrfs e /tmp tmpfs, confirmados por stat -f. Foram mantidos os ignores de
segredos/build/cache e o item geral de formatos Git da checklist, sem alterar marcadores.

Com HOME/XDG temporários, sem agente SSH e Cargo offline:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ai_mock -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib services::ai_tools::validation_gate_tests -- --test-threads=1
npx --no-install vitest run tests/unit/commit.spec.ts tests/unit/ai-settings.spec.ts
```

Passaram **17 testes Rust com mocks**, com dois ignorados, **um teste do bloqueio de
identidade/versão** e **19 testes frontend em dois arquivos**. Os ignorados são gravação
de preferência obsoleta (US4) e chamada real de IA; não foram acionados como validação
US5. O teste do gate selecionou um teste, não zero. Resultados dos comandos Rust em
[baseline-tests.json](assets/us5-identity/baseline-tests.json).

### Provas implementadas nos scripts, não em produção

Ampliados `scripts/poc/ai-executable-pin-probe.py` e
`scripts/poc/ai-reflink-exec-probe.py`. Fontes são criadas exclusivamente em diretórios
privados descartáveis, nunca nos caminhos de Codex/Claude. O script principal usa
snapshot por reflink anônimo, cópia limitada para memfd e selos conferidos antes de
executar o programa sintético. O proprietário do inode continua uma ameaça para um
reflink somente de leitura: o segundo script demonstra a alteração dos bytes executados.

Comandos executados:

```sh
python3 -m py_compile scripts/poc/ai-executable-pin-probe.py scripts/poc/ai-reflink-exec-probe.py
python3 scripts/poc/ai-executable-pin-probe.py --directory /home/piterortiz/dev/ArP --suite --json
python3 scripts/poc/ai-reflink-exec-probe.py --directory /home/piterortiz/dev/ArP --json
python3 scripts/poc/ai-executable-pin-probe.py --directory /tmp --expect-unsupported
```

**18 cenários passaram** no script principal: consulta/geração dos mesmos bytes,
troca do pathname, unlink, escrita in-place e troca do pai depois da captura, mutação
de imagem selada, escrita concorrente, artefato diferente com mesma versão, recusa
de symlink/grupo gravável/diretório/FIFO, tamanho excedido, cancelamento antes e durante
cópia, falha parcial injetada e coleta de filho cancelado/expirado. A corrida fez
30 snapshots enquanto outro thread gravava estados A/B; é observação finita, não
prova de todo escalonamento. O cancelamento do preparo é cooperativo entre etapas;
não foi demonstrada interrupção instantânea de syscall bloqueante.

O teste de identidade diferente usa comparação de digests de fixture; não implementa
ou valida um registro de produção. A falha de espaço é ENOSPC injetado depois de cópia
parcial, não filesystem realmente cheio. Selos impediram escrita/truncamento mesmo
após mudar permissões e reabrir o memfd para escrita. O controle negativo reabriu o
reflink O_RDONLY, alterou o inode e executou os bytes alterados pelo mesmo descritor.
Em tmpfs foi observado EOPNOTSUPP sem fallback. Compilação Python passou.

Dados: [suite.json](assets/us5-identity/suite.json),
[controle negativo](assets/us5-identity/readonly-counterexample.json),
[recusa de suporte](assets/us5-identity/unsupported.json) e
[summary.json](assets/us5-identity/summary.json), com hashes dos probes finais.
Todos os cenários conferiram liberação de descritores e remoção de seus temporários;
os filhos observados foram coletados e seus grupos não permaneceram.

### Recursos da captura · T080

Foram usados dados sintéticos de 64 KiB, 16 MiB e 320 MiB, três repetições por tamanho
em cada modo, sem rodar binários reais. Após uma série inicial bem-sucedida, a coleta
foi ampliada para registrar também metadados de alocação do arquivo e repetida: a série
final tem 18 execuções; a primeira foi preservada em arquivo separado, sem misturar
métricas de dois desenhos de observação. Não houve falha ocultada ou instalação de
ferramenta de medição.

O [supervisor executado](assets/us5-identity/resource-supervisor.py.txt) reutilizou
`scripts/poc/measure.py`, limitou worker a 1,5 GiB de espaço virtual, 15/20 s de CPU,
512 MiB por arquivo e 64 descritores; são limites do experimento, não de produção.
Cada worker tinha no máximo uma imagem e foi amostrado três vezes depois de pronto.
O modo mapeado lê uma posição por página para evidenciar o backing de memória; esse
mapeamento deliberado não representa automaticamente como a CLI real carregará páginas.

Ambiente: Fedora 45, kernel 7.3.11-300.fc45.x86_64, Python 3.15.3, Intel i7-1355U,
12 CPUs lógicas e aproximadamente 31 GiB de RAM. CapturaMs inclui snapshot, cópia,
selagem e hash; não inclui a criação da fonte, o mapeamento posterior ou custo de uma
geração real. As execuções não foram controladas como cache frio nem benchmark universal.

| Fonte sintética | Modo | Repetições | Captura observada (ms) | PSS observado (MiB) |
| --- | --- | --- | --- | --- |
| 64 KiB | Sem mapeamento da imagem | 3 | 2.999–3.405 | 10.59–10.62 |
| 64 KiB | Mapeada/tocada | 3 | 2.187–3.519 | 10.54–10.67 |
| 16 MiB | Sem mapeamento da imagem | 3 | 29.014–49.260 | 13.41–13.47 |
| 16 MiB | Mapeada/tocada | 3 | 31.955–39.212 | 29.45–29.46 |
| 320 MiB | Sem mapeamento da imagem | 3 | 483.675–524.940 | 13.45–13.46 |
| 320 MiB | Mapeada/tocada | 3 | 447.049–630.543 | 333.35–333.48 |

[resources.json](assets/us5-identity/resources.json) contém a série final, PSS/RSS,
PID/startTicks, bytes de backing/alocação e cleanup;
[resources-initial.json](assets/us5-identity/resources-initial.json) preserva a série
anterior. Na primeira série a captura de 320 MiB variou aproximadamente 0,63–1,46 s;
na série final, os valores estão na tabela. Não interpretar diferença entre séries
como melhoria de desempenho: cache, carga e instrumentação não foram equivalentes.

Em 320 MiB, fstat do memfd informou 335.544.320 bytes de blocos de backing. No modo
sem mapa, PSS do Python ficou perto de 13,5 MiB, mas isso **não elimina os 320 MiB de
backing RAM/swap**; as páginas do arquivo não aparecem integralmente no PSS até serem
mapeadas. Fonte e snapshot também informaram 320 MiB em st_blocks, o que não é consumo
físico exclusivo: reflink pode compartilhar extents. Não somar essas medidas para
alegar quota física extra ou memória total de uma CLI. RSS somado pode contar páginas
compartilhadas mais de uma vez. Dados sintéticos não qualificam compressibilidade,
loader, recursos, autenticação ou custo dos provedores reais.

Todas as execuções da série final tiveram exit zero, três amostras com PSS disponível,
processo coletado e raiz temporária removida; o teste de FD do worker também passou.
Nenhuma imagem ficou em cache no aplicativo. A coleta registra somente o experimento;
não demonstra cumprimento das metas gerais de memória/idle/startup do ArP.

### Resultado das tarefas e decisão necessária

T076–T080 concluídas no escopo de baseline, ameaça A1–A10, comparação, provas sintéticas
e proposta de orçamento, com os limites acima. A [ADR 035](../decisions/035-versoes-ferramentas-ia.md)
recebeu a proposta G1: reflink anônimo → memfd selado → identidade conferida → mesmo
handle, teto candidato de 384 MiB e uma imagem por processo, preparo de até 5 s e
retenção ociosa até 60 s. Limites são proposta, não código/aceite de produção.

O custo adicional é substancial para uma IDE leve e foi explicitado ao proprietário.
Resolvedor seguro de symlinks/pais, origem aprovada, runtime e compatibilidade das CLIs
precisam ser implementados/testados nos passos seguintes; não foram declarados prontos
por esses scripts. Nenhum registro de provedor real foi aceito e nenhuma instalação
ou feature de filesystem foi modificada. Fs-verity permanece hipótese não executada.

**T081/G1 aguarda decisão do proprietário sobre mecanismo, alcance e orçamento.**
T082 em diante não começou, T026 continua aberta e geração continua bloqueada. Se o
custo ou alcance forem rejeitados, manter bloqueio e definir a próxima pesquisa sem
inventar prova ou reduzir a garantia. Alterações desta entrega ficam nos probes,
documentação e evidências; fontes de produção preservadas pelos hashes do baseline.


Conferência final da entrega A: versões do ambiente adicionadas ao baseline e três
recusas do CLI do probe aprovadas (Python -O, tamanho acima do limite experimental e
combinação inválida), sem criar fixture nessas entradas. Dados em
[cli-guards.json](assets/us5-identity/cli-guards.json). Diff check, compilação Python,
links e consistência de evidências/tarefas conferidos. Nenhuma fonte de produção mudou.

## US5 · continuação de menor custo de RAM · T107 · 30/12/2026

O proprietário autorizou investigar a alternativa recomendada após explicação do
custo da imagem memfd. Criado `scripts/poc/ai-fsverity-probe.py`: imagem ext4 descartável
de 64 MiB, root_owner da conta, mkfs com verity, loop/mount via UDisks sem interação
por padrão, checagem do backing/montagem e oito casos sintéticos preparados. Modo
interativo separado é exclusivo do terminal do proprietário; não foi executado.

Execução observada: criação e formatação da imagem concluíram; UDisks negou loop-setup
com `org.freedesktop.UDisks2.Error.NotAuthorizedCanObtain`. Código do probe 2/status
blocked, zero casos de integridade, zero montagens, imagem removida e cleanupErrors
vazio. Não classificar isso como fs-verity funcional, incompatível ou benchmark de RAM.
[Registro JSON](assets/us5-identity/fsverity-disposable.json) contém erro e hash do probe.

Sem CAP_SYS_ADMIN inicial/acesso ao loop-control, user namespace não dá autoridade
sobre loops do host. QEMU/guestfish não disponíveis; nenhum pacote instalado, volume
real alterado, CLI real executada ou conteúdo enviado. Mantidos os resultados anteriores
como provas memfd, sem transferir garantias/medidas para a alternativa em disco.

Plano, pesquisa, roteiro, ADR e fila atualizados: T107 aberta antes de T081/G1; T082 e
integração dependente aguardam prova/aceite. Próximo passo concreto é a autorização
local do Fedora para o experimento descartável pelo comando do quickstart; depois
executar casos, completar adversários/cancelamento/medições e revisar proposta G1.

Verificações desta continuação: compilação sintática Python aprovada, modo interativo
sem terminal recusado antes de criar fixture, hash do probe consistente com resultado,
dez fontes de produção/regressão iguais ao baseline, nenhuma pasta temporária restante
e `git diff --check` sem erros. [Verificação estruturada](assets/us5-identity/fsverity-verification.json).
Suítes Rust/frontend não repetidas: esta continuação alterou apenas probe/documentos.

### US5/T107 · retorno EINVAL e correção do probe

Preservado [relatório enviado pelo proprietário](assets/us5-identity/fsverity-owner-failed.json),
hash `6e00e199…`, status failed/Errno 22, cleaned=true. O contador antigo perdia casos
parciais se exercise falhasse: não inferir ausência de execução somente de cases=[].
Não havia etapa ou traceback para identificar diretamente a syscall do retorno.

Reprodução local em imagem nova: mkfs sem `-b` seleciona blocos de 1024 bytes; o probe
solicitava ENABLE com 4096, acima do máximo aceito para esse filesystem. Corrigido
mkfs para `-b 4096`, compartilhando constante com o argumento; incluída verificação
do bloco efetivo antes de habilitar proteção e progresso/errno/etapa no relatório.
Regra documentada na [API do kernel](https://docs.kernel.org/filesystems/fsverity.html).

`python3 scripts/poc/test-ai-fsverity-probe.py -v`: duas regressões passaram (imagem
realmente formatada com bloco compatível e UAPI comparada aos headers por C compilado).
Execução corrigida sem interação continuou bloqueada pelo Polkit em loop-setup; imagem
limpa. Confirmar os oito casos no terminal do proprietário ainda é necessário antes
de prosseguir com provas ampliadas/medições/G1. Código de produção não alterado.

Artefatos da revisão corrigida: [tentativa automática](assets/us5-identity/fsverity-blocksize-fix.json)
e [regressões/verificação](assets/us5-identity/fsverity-blocksize-verification.json).
Compilação sintática, consistência do hash, dez fontes do baseline preservadas, ausência
de resíduos temporários e diff check aprovados. O bloqueio de montagem não é aprovação
nem reprovação dos casos de integridade; ainda requer execução montada.

### US5/T107 · oito casos confirmados pelo proprietário; extensão preparada

Recebido [JSON do proprietário](assets/us5-identity/fsverity-owner-passed.json): passed,
oito casos, stage complete, bloco 4096, 2.416 s, cleaned=true, cleanupErrors vazio e
hash `ac89a721…`, correspondente à revisão corrigida anterior. A fonte desta evidência
é a execução do proprietário. Tempo total não isola ENABLE e inclui preparação.

Preparado `--extended`: imagem própria de 512 MiB, 20 casos e nove medições previstas
(64 KiB/16 MiB/320 MiB). Novos casos: sete recusas de entrada/cancelamento antes do
ioctl, escritor já aberto, troca do pai, coleta de filho por cancelamento/timeout e
descritores. Métricas do supervisor, mmap/touch/unmap, alocação e ENABLE+MEASURE não
representam todo o cache do kernel/loop nem memória de CLI real.

Quatro regressões locais passaram: geometria, ABI, recusas sem ioctl/vazamento e coleta
real de processo nativo sintético. Os novos casos montados/medições ainda não executaram;
tentativa sem interação foi bloqueada pelo Polkit em loop-setup, com limpeza.
Roteiro permite salvar relatório diretamente em arquivo. T107/T081/G1 continuam abertos,
geração bloqueada, sem alterações de produção ou qualificação de ferramentas reais.

Artefatos desta ampliação: [tentativa do agente](assets/us5-identity/fsverity-extended-agent.json)
e [verificação local](assets/us5-identity/fsverity-extended-verification.json). Sintaxe,
quatro regressões, links locais, hashes da prova anterior e do probe atual, preservação
das dez fontes do baseline e ausência de resíduos conferidos; diff check sem erros.

### US5/T107 · rodada ampliada recebida e proposta G1 revisada

Após “rodou”, lido [relatório do workspace](assets/us5-identity/fsverity-extended-owner.json):
20 casos distintos e nove medições passaram, stage complete, cleaned=true, cleanupErrors
vazio, elapsedSeconds 4.506, hash `5b51410a…` igual ao probe. O proprietário executou a
montagem; o agente conferiu dados, hashes, repetições e consistência, sem refazer envios
ou CLI real. [Resumo estruturado](assets/us5-identity/fsverity-extended-summary.json).

320 MiB: ENABLE+MEASURE 219.026–281.448 ms (mediana 268.637); PSS após habilitar
13.226–13.237 MiB, mapa/touch 332.925–333.229 MiB, após liberar 12.990–13.237 MiB.
Alocação reportada 338.194.432–338.198.528 bytes; FDs 4→5→6→5→4 por repetição.
64 KiB: 0.146–0.169 ms; 16 MiB: 10.864–14.216 ms. Os tempos isolam ENABLE+MEASURE,
não captura inteira. PSS não cobre todo cache/metadata do kernel/loop ou CLI; mmap/touch
mostra que páginas acessadas ainda usam RAM. Não inferir meta PERFORMANCE aprovada.

T107 marcada concluída como pesquisa/prova sintética. Preparada proposta concreta
corrente na ADR 035 para G1: aquisição limitada em arquivo privado, fs-verity,
comparação de identidade aprovada antes de --version, mesmo descritor até coleta,
sem fallback por pathname/memfd e sem montagem/alteração de features do volume em
produção. Orçamento candidato de 384 MiB de dados, 400 MiB de admissão por st_blocks
onde reportável, 4 MiB de buffers, uma aquisição, preparo 5 s e retenção 60 s; consulta
5 s e geração 120 s preservados. Não é quota física global ou teto de memória total.

O pipeline completo (incluindo escrita concorrente/falha parcial, Btrfs privado e
supervisor para operações bloqueantes) precisa de testes na integração após G1.
Corrupção, interrupção no meio de ENABLE, origem/runtime/compatibilidade de CLI real
não demonstrados; alcance explicitado na proposta e nas tarefas posteriores.
T081/G1 aguarda aceite do proprietário; T082 e geração real continuam bloqueadas.

#### Conferência adicional de resíduos e correção de limpeza

Sysfs revelou duas montagens antigas de **64 MiB** (`loop0/loop1`), com backing
`arp-ai-verity-…/disposable.ext4 (deleted)`. A rodada atual usa 512 MiB; não atribuir
esses resíduos a ela nem declarar limpeza global só por ausência de diretório.
O [review inicial](assets/us5-identity/fsverity-g1-review-initial.json) foi preservado.
Confirmada a identidade das fixtures, unmount sem interação passou para ambas e
sysfs confirmou liberação; [limpeza real](assets/us5-identity/fsverity-old-loop-cleanup.json).
A origem exata do resíduo não foi determinada. Nenhum volume de projeto alterado.

Corrigido o probe: verifica findmnt após unmount e backing após detach/autoclear;
se não confirmar liberação, preserva imagem e reporta falha. Backing alterado impede
agir sobre dispositivo reutilizado. Seis regressões locais passaram. A rotina nova
não foi executada montada, sem transferir os 20 casos para ela. Revisão `5b51410a…`
[arquivada integralmente](assets/us5-identity/fsverity-extended-probe.py.txt), com proteção
e medição idênticas; mudou somente a verificação de limpeza.

## US5 · aceite G1 e início da integração · T081/T082

O proprietário respondeu “aprovado” ao mecanismo, orçamento e alcance revisados da
ADR 035. G1/T081 concluídos; autorizada integração fs-verity em cache privado e testes
sintéticos em filesystem existente compatível. G3/G4/G5 não inferidos; política real
continua vazia. T082 fechou representação concreta de review/status/permit e erros no
contrato/modelo: token obrigatório, status sem executar candidato não aprovado,
custódia do arquivo, prazo monotônico e seleção/contexto/política associados.
Não há contrato IPC novo disponível só pela conclusão documental da T082.


## US5 · integração de identidade/permit e interface · 31/12/2026

Após G1, integrados `ai_tools/identity.rs` e `validation.rs`, `ai_mock`, IPC e UI.
Fonte resolvida por descritores, pais/links/permissões conferidos, cópia limitada em
inode anônimo de disco fs-verity por worker do próprio ArP. Política compara o
fingerprint com origem/runtime/perfil/evidência antes de --version; geração usa o
mesmo arquivo preservado. Não há fallback por pathname/memfd nem montagem/feature
global alterada. Orçamento aprovado aplicado: 384 MiB de dados, admissão 400 MiB
st_blocks quando reportável, buffers até 4 MiB, uma imagem/processo, três FDs de
aquisição, preparo/versão 5 s, retenção ociosa 60 s e geração 120 s. Não é teto de
memória total/quota física global nem garantia de interrupção instantânea de ioctl.

Autorização opaca por prévia liga dono/workspace/geração de confiança, contexto,
seleção, revisão e recurso. Tentativa consome token; transferência conserva arquivo
até coleta. Descarte/revogação/fechamento usam a mesma flag do OperationRegistry;
entrega revalida antes de publicar. UI mostra destino/modelo/versão do review,
requer nova preparação após tentativa e preserva edição manual. Status não consulta
--version de candidato não qualificado; política normal permanece vazia.

### Verificação executada

[Rodada Rust final](assets/us5-identity/integration-rust-final-2026-12-31.json),
com stdout/stderr, comandos, tempos e códigos de saída:

- Biblioteca de IA: 13 aprovados, dois testes privados ignorados no modo padrão.
- IPC unitário: dois aprovados; operações: cinco; integração IPC: seis.
- Integração IA: 19 aprovados, dois ignorados (preferência condicional US4 e chamada
  real). Nenhuma chamada real executada; regressões antigas de formato/redação/flags
  preservadas.
- Quatro testes privados opt-in executados explicitamente: todos aprovados. Compilador
  local gera ELF sintético, sem rede/credenciais. Worker real e filesystem Btrfs privado:
  caminho substituído após consulta, mesma versão/bytes diferentes recusados antes de
  executar, escrita proibida, symlinks/pais/permissões, arquivo excedido, política,
  parser, saída excessiva/erro/prazo/cancelamento e liberação de admissão/FDs/timer.
  Cache tmpfs incompatível recusado; nenhum volume montado. Diretório pai da rodada
  vazio e removido ao finalizar.
- Pipeline privado dos dois provedores: dono/token/reuso/seleção/política/contexto,
  reatribuição de confiança e cancelamento por descarte/revogação/fechamento; mudança
  de regras invalida resposta. Não substitui o comando completo pela janela Tauri.
- Coletor: novas regressões falharam antes da correção e passaram depois. Falha de
  leitura deixa de aceitar prefixo válido; falha de escrita de stdin impede sucesso.
  Canais são coletados com prazo e falha de coleta é explícita; scratch removido com
  erro verificável ou preservado se coleta incerta. Falha de coleta bloqueia admissão.
- Build debug e Clippy todos os targets, `-D warnings`: aprovados.

[Frontend final](assets/us5-identity/integration-frontend-final-2026-12-31.json):
26 arquivos/166 testes aprovados, um todo; ESLint e Prettier aprovados. Aviso conhecido
do JSDOM sobre canvas permanece, sem falha dos testes. Typecheck também integra o
build normal. As evidências anteriores `integration-rust-2026-12-31.json` e
`integration-release-2026-12-31.json` são rodadas anteriores à correção final do coletor;
não substituem os arquivos com `final`.

[Build normal final](assets/us5-identity/integration-release-final-2026-12-31.json):
`tauri build --no-bundle -- --offline --locked` aprovado, incluindo vue-tsc/Vite;
98,909 s, release SHA-256 `f6a03aad0e6a60d3bdf9730c3977a8174a998e4722269ecd87fa501a89b02c6f`.
Sem pacote publicado. Busca dos cinco marcadores unitários no executável não os
localizou; isso complementa a separação `cfg(test)`, não prova ausência universal
por varredura de strings. Aviso conhecido de tamanho dos chunks Monaco permanece.
[Revisão final](assets/us5-identity/integration-review-final-2026-12-31.json): links
locais válidos, nenhum diretório privado de fixture remanescente ou loop próprio
com backing ativo. Arquivos de pesquisa anteriores em /tmp foram preservados.
Sem `.specify/extensions.yml`, portanto sem hooks de pós-implementação registrados.

### Tarefas e próximo portão

T083/T084/T086–T091 concluídas no escopo de integração documentado. T085 permanece
aberta: schema/seleção e autorização do serviço passaram, falta `ai_start` completo
pela janela. T092 implementada, mas aberta pela mesma matriz pendente. Desenho T093
antecipado para resolver essa dependência de teste; não declarar G2 por helpers.

[Fixture desktop proposta](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/fixture-desktop.md):
feature explícita fora do padrão, build dedicado debug, bloqueio de release, ferramentas
falsas/identidades embutidas e perfil privado. T093 exige aceite da separação antes de
T094; desenho pronto, fixture desktop ainda não implementada/exposta. G1 não é esse
aceite. G3/G4/G5 e T026 continuam abertos. Runtime/origem reais, corrupção, recursos de
CLI real e benchmark global não foram demonstrados. Nenhuma instalação/atualização,
credencial ou registro de produção alterado.


## US5 · aceite T093 e apresentação visual · 31/12/2026

O proprietário respondeu “Aprovo” à separação da fixture desktop e pediu explicação
com prints antes de continuar o desenvolvimento. T093 concluída; T094 ainda não
implementada. Não implica G2, chamada real ou promoção de registro.

Captura pelo WebDriver do release normal `f6a03aad…`, com repositório PHP novo e
perfil XDG privados, portal de seleção simulado em sessão D-Bus própria. Quatro
prints: [preferências](assets/us5-visual/01-preferencias-ia.png),
[contexto](assets/us5-visual/02-previa-contexto.png),
[rascunho manual](assets/us5-visual/03-rascunho-manual.png) e
[formulário de commit](assets/us5-visual/04-formulario-commit.png).
[Manifesto](assets/us5-visual/manifest.json) contém hashes e resultado.

Prévia real do diff preparado pelo backend exibida; botão de geração permaneceu
desabilitado. Texto preenchido manualmente e transferido por “Usar no commit”.
Nenhuma resposta gerada, CLI real, commit final ou envio remoto. Fechados app/driver/
portal próprios e removidos repositório/perfil temporários. Avisos GTK/AT-SPI/GVfs
registrados no log; acessibilidade não validada por esta captura. Prints são do
estado atual, sem montagem visual nem alteração de DOM para simular estado apto.


## US5 · planejamento posterior de preferências · 31/12/2026

Após os prints, proprietário solicitou modelo em select e preferências de sugestão,
sem urgência de implementação. Perguntado sobre títulos/conteúdo de commits anteriores,
respondeu “Esquece essa parte, não faz sentido”; ambas as opções foram retiradas.
Permanecem coautoria de IA, idioma, branch/tarefa e controles de estilo detalhados no
[plano complementar](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/preferencias.md).

Executados setup-plan/setup-tasks do Spec Kit com seletor 009 e sem persistir seleção;
branch Git real continua 003-melhorias-piloto. Planos existentes preservados e
complementados; pesquisa/modelo/contrato/quickstart ampliados, spec e fila alinhadas.
Criadas 13 tarefas pendentes T108–T120, quatro US4, sete US5 e duas de fundamento/
documentação. Nenhum código, configuração de conta ou executável alterado. G2/T094
continua prioridade atual; esse backlog P2 não autoriza CLI/chamada real.

Revisão documental verifica links, formato/IDs das tarefas e cobertura dos campos
canônicos; resultados no [relatório](assets/us5-identity/preferences-plan-review-2026-12-31.json).
Não executados testes de runtime nesta rodada documental; os testes novos constam
nas tarefas futuras e não são apresentados como aprovados.


## US5 · T094–T096/G2 · pipeline desktop offline concluído · 31/12/2026

Implementada separação aprovada T093. Cargo feature `us5-desktop-fixture`, desligada
por padrão; build.rs recusa perfis não debug e lib.rs recusa release sem assertions.
Config Tauri própria `local.arp.us5fixture`, assets locais com badge estático “FIXTURE
US5 · offline”, target/binário separados. Builder Python/C local embute dois ELF,
control root/buildId e seus fingerprints calculados em inode anônimo fs-verity; sem
montagem, instalação, rede ou CLI real. Binário da fixture não substituiu o release.
[Build](assets/us5-desktop/build-result.json) · [manifesto](assets/us5-desktop/manifest.json).

`ToolPolicy::production()` continua vazio; seleção corrente da variante é compilada,
não lida de ambiente/IPC/projeto. Locator da fixture nunca volta ao PATH real. Perfil
HOME/XDG precisa corresponder ao dedicado embutido. Harness confere hash, caminho,
permissões, marcador e informação interna do build antes de iniciar; esse modo
informativo não existe no release e não aceita comando/caminho/registro. Helpers
AiTool/draft/generate por pathname migrados para cfg(test), mantendo testes internos.
Nenhuma capability ou endpoint de teste adicionado ao IPC.

### Resultados executados

- [Desktop da fixture](assets/us5-desktop/desktop-result.json): **dois testes aprovados**,
  um ignorado por pertencer ao release; **32 verificações IPC aprovadas**, 16 por
  provedor falso. Versão/geração pelo mesmo vinculador, review visível e edição
  preservada após mudança do índice. ai_start real recusa status sem permit, schema
  indevido, token alterado/reutilizado, seleção divergente, mudança de preferências,
  confiança revogada/reatribuída e índice alterado. Duas janelas reais: outro dono
  não gera/descarta/cancela o recurso e continua lendo seu workspace. Descarte,
  cancelamento, revogação, regras/índice alterados durante execução, fechamento do
  workspace e pedido nativo de fechamento coletam PID e impedem resposta utilizável.
- [Desktop do release normal](assets/us5-desktop/normal-desktop-result.json): **um
  aprovado**, dois ignorados por pertencerem à fixture. Confirmada geração bloqueada
  e edição manual; skips não foram contados como prova positiva de geração.
- [Regressões Rust](assets/us5-desktop/rust-regressions.json): contratos públicos IA
  2, integração IPC 6, operações 5 e provas privadas 4 aprovados. [Biblioteca/IPC e
  guard de release](assets/us5-identity/desktop-build-checks.json): biblioteca IA 32
  aprovados/6 ignorados no padrão, IPC unitário 2 aprovados. Esses 32 incluem as 19
  regressões antigas migradas sem perder casos. Os quatro privados foram rodados
  separadamente por filtros estritos; dois casos permanecem ignorados (US4 e chamada
  real). Subprocessos de reinício agora usam nome completo e exigem um teste executado,
  evitando falso sucesso por zero testes após a migração.
- [Frontend](assets/us5-desktop/frontend-checks.json): 27 arquivos, **170 aprovados e
  um todo**; ESLint/Prettier/typecheck aprovados. Quatro casos novos de seleção do
  build recusam hash/policy-manifest/variante/caminho indevidos, sem fallback.
- Clippy normal todos os targets sem avisos; [Clippy da feature](assets/us5-desktop/fixture-clippy.json)
  também aprovado após restringir função de descoberta não usada nos testes da feature.
  [Falha inicial de análise](assets/us5-desktop/fixture-clippy-initial.json) preservada.
  cargo fmt/check, git diff --check e sintaxe Python aprovados. C compilado com
  -Wall/-Wextra/-Werror durante o build da fixture.
- `cargo check --release --features us5-desktop-fixture` recusado com o guard específico
  “US5 fixture is debug-only; release is forbidden” (exit 101 esperado). Não foi um
  erro incidental de compilação. [Release normal recompilado](assets/us5-desktop/production-release.json)
  aprovado, sem os cinco marcadores sintéticos pesquisados; modo informativo interno
  recusado (exit 1). SHA-256 `f70c929322d06400b8bde4b45d8c56570d51a8c6fb864ace1b9af968303a2157`.
  Houve recompilação normal intencional depois da prova de preservação durante o
  build da fixture; não atribuir essa atualização à variante de testes.

### Tentativas e limites preservados

[Primeira tentativa](assets/us5-desktop/attempt-01-result.json): teste acumulava
prévia encerrada sem descartá-la e atingiu corretamente limite de quatro. Harness
corrigido para descartar após cada cenário; limite de produção não foi alterado.
[Segunda tentativa](assets/us5-desktop/attempt-02-result.json): WebDriver close fecha
página WebKit diretamente e não comprovou coleta via CloseRequested. Não contado
como sucesso. [Terceira](assets/us5-desktop/attempt-03-result.json): seleção de janela
por nome era ambígua; nenhuma janela foi fechada por essa tentativa. Harness passou
a exigir PID do app, marcador de fixture e XID novo único antes de wmctrl -ic.
A rodada final usou o pedido nativo de fechamento e passou para ambos os provedores.
Isso valida esse ciclo de vida nativo, não crash arbitrário de renderer/WebKit.

Avisos AT-SPI/GVfs/GTK do ambiente e canvas JSDOM permanecem; leitor de tela e benchmark
global não realizados. Capturas: [review](assets/us5-desktop/fixture-review.png) e
[resposta sintética](assets/us5-desktop/fixture-generated.png). O badge diferencia a
variante e a versão 1.2.3 é fictícia; destino/modelo visíveis não significam transmissão.

### Recursos, limpeza e continuidade

Preservados limites G1: uma imagem/processo, preparo/versão 5 s, retenção 60 s,
geração 120 s, dados 384 MiB, admissão 400 MiB quando st_blocks reportável, buffers
até 4 MiB, teto por stream 256 KiB e coleta bounded. Provas privadas repetiram falhas,
limites, diretório incompatível, timer/FDs/slot e coleta sem reaproveitar campo de
ambiente para habilitar a aplicação. Nenhuma medição nova de CLI real, interrupção
instantânea de ioctl ou total de memória/cache do SO foi presumida.

Repositórios/perfis de execução e controles limpos; nenhum processo sintético restante
nos relatórios. [Revisão do cache de build](assets/us5-desktop/build-cache-review.json):
primeira raiz não usada removida, perfil vazio de checker removido; mantidos 26.432
bytes de artefatos conhecidos do build ativo e raiz vazia de metadados do checker.
São suporte identificado de build, não imagens reais ou contextos persistidos. Sem
novas montagens temporárias, alterações de credenciais ou publicação.

G2 demonstrado no recorte offline; T085/T092/T094–T096 concluídas. T026 e G3/G4/G5
continuam abertos. Rascunhos de qualificação e [metadados locais dos candidatos](assets/us5-desktop/real-candidates-metadata.json)
foram preparados só por leitura/sha256/readelf. Path/version-name não autenticam
origem; --version/--help não executados. T097/T098 seguem parciais até origem/runtime,
dry-run T099 e solicitação G3 concreta. Nenhuma ferramenta real habilitada. Melhorias
P2 T108–T120 não implementadas nesta rodada.
