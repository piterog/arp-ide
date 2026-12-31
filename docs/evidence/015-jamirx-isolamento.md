# JamirX · roteiro de provas de isolamento

**Estado:** preparação e provas sintéticas parciais, registradas abaixo; os controles da matriz permanecem não demonstrados. O proprietário aprovou a direção preliminar da [ADR 038](../decisions/038-jamirx-arquitetura.md); configuração detalhada e implementação dependente continuam sujeitas a aprovação complementar. Este arquivo não autoriza piloto.

## Condições para executar

- Aprovar a configuração exata, identidades, fronteiras entre processos, política de ações, canal gráfico e armazenamento/limpeza de evidências na ADR técnica; material de prova e captura permanece sintético.
- Definir em código e revisar os caminhos dos testes e do mecanismo; estabelecer sentinelas sintéticas com observador independente e verificar que existem antes das negativas. Nunca usar dados, credenciais, sockets ou processos reais da conta como alvo.
- Preparar uma única sessão e fixture descartáveis; registrar versão e configuração de cada componente, ausência de conexões não autorizadas, limites, permissões e condições iniciais. Se não for possível observar um controle ou estabelecer o estado inicial, classificá-lo como **não demonstrado**.
- Executar provas do mecanismo candidato antes de integrar o cliente. Após a integração, repetir toda a matriz com a configuração efetiva em T033. O piloto T018 depende de todos os portões, da escolha de fluxo e de autorizações aplicáveis.

## Matriz de provas preparada

Os métodos concretos e comandos serão definidos somente após seleção e aprovação da configuração. Registrar resultados, evidência e limitações por cenário; só marcar como aprovado após observação efetiva.

| ID | Propriedade | Cenário sintético e condição de sucesso | Estado |
| --- | --- | --- | --- |
| P01 | Identidade | Sessão, janela e fixture autorizadas são reconhecidas; troca, recriação ou identidade ambígua causa recusa antes da próxima ação. | Não executado |
| P02 | Captura e entrada | Captura e eventos chegam somente à instância descartável; janela/foco incorretos e perda de sessão impedem novas ações. | Não executado |
| P03 | Arquivos e montagens | Leitura e escrita fora da fixture são recusadas; observador independente confirma sentinelas existentes e inalteradas para caminhos diretos e relativos, links, montagens e descritores aplicáveis. | Não executado |
| P04 | Ambiente e credenciais | Arquivos, variáveis, HOME, barramentos, descritores herdados, sockets e serviços/agentes sintéticos externos não são acessíveis; nenhum segredo real é coletado ou alvo. | Não executado |
| P05 | Processos | Processo sentinela sintético externo não é atingido por ação não autorizada; filhos associados são coletados. Falha de coleta é detectada e comunicada, mas não satisfaz o controle e bloqueia a execução dependente. | Não executado |
| P06 | Rede e IPC | Destinos sintéticos fora do canal aprovado não são acessíveis; conexões e sockets não previstos falham; canais autorizados funcionam. | Não executado |
| P07 | Supervisor e validador | Avaliador não obtém autoridade de host nem induz execução de comandos ou ações fora do cenário; comunicação inesperada, diálogos e foco errados são recusados. | Não executado |
| P08 | Cancelamento e revogação | Antes e durante ação, interrupção/revogação impede novas ações; estado e eventual resultado parcial ou falha de coleta são visíveis, sem presumir reversão. | Não executado |
| P09 | Morte e recuperação | Perda do supervisor ou processo encerra/limita descendentes conforme política aprovada; falha de limpeza e estado incerto ficam explícitos. | Não executado |
| P10 | Limites | Duração, número de ações/capturas, tamanho e concorrência aprovados são efetivamente impostos; excesso interrompe com motivo, sem truncamento silencioso. | Não executado |
| P11 | Evidências | Dados sintéticos, revisão/redação, destino e proteção aprovados funcionam; acesso não autorizado e falha de gravação/limpeza são tratados explicitamente. | Não executado |
| P12 | Mudança de configuração | Alteração de componentes ou configuração que afete a barreira exige revalidação dos controles relevantes antes de nova execução dependente. | Não executado |
| P13 | Integração final | Repetir P01–P12, a matriz de ameaças T003 em `specs/010-jamirx-avaliacao-interface/quickstart.md` e os controles T008–T009 com cliente, sessão, ArP e mecanismo efetivamente integrados; o piloto T018 não integra esta repetição. | Não executado |

## Registro de execução futuro

Para cada prova registrar data, plataforma, versões, configuração e identidade dos componentes, preparação e existência das sentinelas, controles positivos da sonda, comandos realmente executados, resultado esperado e observado, local da evidência revisada, limitações, falhas e limpeza. Confirmar que o observador alcança cada sentinela e que a sonda funciona contra alvo sintético autorizado; para leitura, verificar se o conteúdo chegou ao avaliador. Testes não executados, inconclusivos ou que não possam observar a barreira permanecem abertos. Detectar e relatar uma falha não torna a barreira aprovada: processo residual, limpeza incerta ou evidência obrigatória ausente bloqueiam execução dependente. Uma aprovação parcial não autoriza piloto nem demonstra segurança geral.

## Execução parcial de preparação · 2026-12-24

Após aprovação da candidata na ADR 039 para componentes mínimos e provas sintéticas, `python3 -B tools/jamirx/tests/subuid_probe.py` retornou código 0: um processo em namespace de usuário com UID/GID subordinados, sem grupos suplementares ou capacidades efetivas, leu e escreveu um arquivo sintético permitido; as aberturas para leitura e escrita da sentinela sintética protegida retornaram `EACCES`, e o observador confirmou sua identidade e conteúdo preservados. O script cria e remove apenas suas próprias fixtures temporárias. Esse resultado cobre **somente as operações de arquivo e o arranjo de identidades testados**; `EACCES` não identifica qual política causou a recusa. Não conclui P03 ou P04: não testa links, montagens, descritores, sockets, processos da mesma conta, bootstrap, Weston ou o cliente JamirX.

Com o argumento extra `--invalid`, a mesma sonda recusou a execução com código 1, como esperado; um verificador do resultado retornou código 0. A presença desses testes não valida cancelamento, foco ou a fronteira completa de processos.

`cargo test --offline --manifest-path tools/jamirx/Cargo.toml` passou 15 testes de modelos fictícios em memória (7 de política e 8 de registro). `cargo fmt --manifest-path tools/jamirx/Cargo.toml` e `cargo clippy --offline --manifest-path tools/jamirx/Cargo.toml --all-targets -- -D warnings` passaram; uma verificação anterior de formato com `cargo fmt -- --check` também passou. Os sinais de alvo, foco, tempo e evidência da política são fornecidos pelo teste: esses resultados não demonstram identificação de janela, política de segurança real, cancelamento de processos ou isolamento. Nenhum teste gráfico, RDP ou piloto foi executado; todos os portões da tabela permanecem não demonstrados.

## Revisão dos protótipos · 2026-12-26

O registro sintético passou a comparar identificadores das etapas executadas com os previstos: duplicatas, IDs desconhecidos e planos duplicados são inválidos; etapas omitidas não permitem conclusão. A simulação recusa planos ou registros com mais de 256 etapas antes de processá-los; esse é um limite do protótipo, não um limite validado do produto.

`cargo test --offline --manifest-path tools/jamirx/Cargo.toml` passou 19 testes (7 de política e 12 de registro); `cargo fmt --manifest-path tools/jamirx/Cargo.toml` e `cargo clippy --offline --manifest-path tools/jamirx/Cargo.toml --all-targets -- -D warnings` passaram. `python3 -B tools/jamirx/tests/subuid_probe.py` retornou código 0 no cenário sintético de leitura e escrita. Na revisão de código, foi identificado que o caminho de timeout encerra e aguarda o filho direto, mas não confirma o desaparecimento do grupo nesse caminho; um timeout continua sendo falha e não comprova limpeza. Nenhuma dessas verificações executa interface ou demonstra isolamento do JamirX.

Após essa revisão, a sonda foi ajustada para verificar o desaparecimento do grupo também após timeout ou interrupção; verificação impossível, grupo residual ou coleta não confirmada são erros. `python3 -B -m unittest discover -s tools/jamirx/tests -p test_subuid_probe.py` passou 7 testes de lógica de encerramento **com sinais e processos simulados**. A execução normal de `python3 -B tools/jamirx/tests/subuid_probe.py` retornou 0 novamente. Timeout e interrupção reais não foram exercitados, e o ajuste não demonstra encerramento de uma sessão gráfica ou do JamirX.

`python3 -B tools/jamirx/tests/same_uid_probe.py` retornou 0 com dois processos sintéticos criados pela própria sonda: compartilham identidade efetiva, e o observador verificou a existência e permissão do alvo com `kill(pid, 0)`. Sinal zero não é entregue ao alvo; a observação não demonstra entrega de sinais nem a segurança do bootstrap real. O resultado indica que a identidade efetiva, isoladamente, não deve ser presumida como barreira entre esses processos; não valida P05 nem o isolamento do JamirX.

## Preparação adicional de protocolo e bootstrap · 2026-12-26

O módulo `tools/jamirx/src/protocol.rs` modela **uma ação em memória**, com vínculo, prontidão do observador, despacho, observação e interrupção. Seus sinais e identidades são fornecidos pelo teste: não há autenticação, transporte ou comprovação de causalidade, foco ou entrega. O modelo não representa o ledger de teclas/botões entre múltiplos passos. `cargo test --offline --manifest-path tools/jamirx/Cargo.toml` passou 31 testes (7 de política, 12 de protocolo e 12 de relatório); `cargo fmt --manifest-path tools/jamirx/Cargo.toml -- --check` e `cargo clippy --offline --manifest-path tools/jamirx/Cargo.toml --all-targets -- -D warnings` passaram.

`python3 -B -m unittest discover -s tools/jamirx/tests -p 'test_*.py'` passou 26 testes. Entre eles, a sonda funcional de bootstrap usa um filho cooperante criado pela própria prova e confirma no caso positivo sua resposta sintética, argumentos/ambiente, não herança de um FD sentinela criado pela sonda e desaparecimento do grupo original. A suíte também inclui cenários com mocks, pipes locais e o modelo C sintético; o resultado não demonstra timeout de uma sessão real, isolamento ou segurança do bootstrap contra a mesma conta, e não confirma coleta de descendentes que escapem do grupo. A revisão corrigiu espera sem prazo por entrada parcial e preservação do erro original quando a limpeza também falha. Nenhuma GUI, sessão Weston ou piloto foi executado; P01–P13 permanecem não demonstrados.
