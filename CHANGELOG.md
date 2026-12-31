## Aceite G05.5 e início do piloto — 2026-12-16

- O proprietário aceitou a resolução visual limitada de conflitos Git no escopo da ADR 013. As limitações restantes estão identificadas na evidência. Iniciado o piloto pessoal do ArP.

## Atalho local arpi — 2026-12-16

- Adicionado `arpi .` para abrir a pasta atual, `arpi caminho` para abrir uma pasta escolhida e um lançador local no menu do Fedora. A confirmação manual do proprietário registrou os arquivos do projeto abertos. Ver [evidência](docs/evidence/002-ide-diaria.md) e [ADR 017](docs/decisions/017-arpi.md).

# Changelog

## Pipeline desktop offline de IA · US5/G2 · 31/12/2026

- Implementado build dedicado de fixture com ferramentas/política sintéticas embutidas, bloqueio de release, badge e manifesto/hash verificados pelo executor. Política normal segue vazia.
- Rota antiga de geração por pathname restrita a cfg(test), preservando 19 regressões. T085/T092/T094–T096 concluídas: dois cenários desktop e 32 verificações IPC com ambos os provedores falsos; release bloqueado/manual passou separadamente.
- Regressões Rust, 170 testes frontend, builds e análise estática aprovados; tentativas e limites registrados. CLIs reais não executadas e preferências P2 não implementadas.

## Planejamento de modelos e preferências de commit · P2 · 31/12/2026

- Registrado plano complementar e 13 tarefas T108–T120 com Spec Kit para modelo selecionável, coautoria de IA, idioma, branch/tarefa e estilo. Nenhuma implementação nesta rodada.
- Retiradas, por orientação do proprietário, as opções de referência a títulos/conteúdo de commits anteriores. Preservados staged atual, prioridades vigentes e portões de chamadas reais.

## Integração de identidade e autorização de IA · US5 · 31/12/2026

- G1 aprovado: captura supervisionada em arquivo anônimo fs-verity, política de identidade anterior à consulta de versão e custódia até coleta. Registros reais permanecem vazios.
- Prévia com token de uso único, seleção e confiança revalidadas; interface mostra os metadados preparados e preserva texto manual. Cancelamento compartilhado com operações; falhas de pipes/cleanup explícitas.
- Regressões Rust, quatro pipelines privados com executáveis sintéticos e 166 testes frontend aprovados. Testes do comando completo/desktop aguardam aceite da separação T093; G2 e qualificação de provedores permanecem pendentes.

## Prova ampliada de identidade concluída · US5/T107 · 30/12/2026

- Conferido relatório executado pelo proprietário: 20 casos fs-verity, nove medições até 320 MiB e limpeza aprovados. T107 concluída no recorte sintético; dados e resumo preservados.
- Revisada proposta G1 na ADR 035 para cache privado em disco e orçamento explícito. Aceite do mecanismo pendente; sem alteração do contrato/produção ou liberação de geração.
- Desmontadas duas fixtures antigas ainda ativas com backing apagado. Probe agora confere liberação de loop/montagem; seis regressões locais passaram, com revisão da prova preservada separadamente.

## Prova básica fs-verity confirmada · US5/T107 · 30/12/2026

- Registrado retorno do proprietário com oito casos e limpeza aprovados na fixture ext4.
- Preparada rodada ampliada com 20 casos e nove medições até 320 MiB, limites de processo e relatório em arquivo. Quatro regressões locais passaram; execução ampliada e decisão G1 continuam pendentes, sem habilitar geração.

## Correção do experimento fs-verity · US5/T107 · 30/12/2026

- Alinhado o bloco ext4 ao solicitado por fs-verity: a imagem pequena recebia 1 KiB por padrão, enquanto o probe pedia 4 KiB. Acrescentados etapa, errno e preservação do progresso nos erros.
- Duas regressões offline passaram; validação montada continua pendente de autorização local, sem liberação de geração.

## Alternativa de identidade com menor custo de RAM · US5/T107 · 30/12/2026

- Preparado experimento fs-verity com executável sintético e imagem ext4 descartável; modo automático sem autenticação e roteiro separado para autorização local.
- Tentativa bloqueada pelo Polkit antes da montagem, com imagem limpa e zero casos de integridade executados. Pesquisa/fila atualizadas; integração e geração continuam aguardando prova e G1.

## Início da entrega de identidade da IA · T076–T080 · 30/12/2026

- Registrados baseline e ameaça da US5; ampliados probes sintéticos de imagem selada e controle negativo de descritor somente leitura, com 18 cenários, suporte ausente e limpeza.
- Medidos tempo, memória e backing de imagens sintéticas até 320 MiB; proposta de mecanismo/orçamento na ADR 035 aguarda G1. Sem alteração de produção, execução de CLI real ou liberação da geração.

## Plano de execução de mensagens de commit · US5/T026 · 30/12/2026

- Gerados plano, pesquisa, modelo lógico, contrato proposto e roteiro de validação da US5 com speckit-plan; subfila T076–T106 criada com speckit-tasks na fila 009.
- Separados prova/aprovação de identidade e orçamento, integração com mocks, qualificação por provedor e aceite final. Bloqueio de geração preservado; nenhuma CLI real, instalação ou envio executado neste planejamento.

## Prioridade de mensagens de commit com IA · 30/12/2026

- US5 priorizada pelo proprietário após o aceite da US1; próximos trabalhos concentrados na T026 e nos portões de identidade/versão da ADR 035. Geração permanece bloqueada até validação, sem alteração funcional.

## Aceite do Git diário · T064 · 30/12/2026

- Reunidos escopo, matriz de evidências, revisão candidata, verificações e limites em `us1-git-diario/aceite.md`; roadmap e evidências atualizados.
- O proprietário confirmou “Sim” ao encerramento da US1 no Fedora com o escopo e limites apresentados. T064 e T006–T008 concluídas; limitações e demais histórias preservadas, sem publicação ou novo envio remoto.

## Verificações finais do Git diário · T063

- Consolidados testes frontend/Rust pertinentes, segurança, análise estática, build e quatro casos desktop da revisão candidata, com evidências e hashes.
- Registrados desempenho amostral, limpeza, falhas iniciais do roteiro e limite de namespaces da comparação; provas remotas preservadas sem novos envios. Aceite US1 permanece na T064.

## Reconciliação documental de Fetch · T062

- Atualizados módulo Git, contrato 009 e README de loopback para descrever Fetch disponível sob ADR 045, preservando o histórico das alternativas anteriores.
- Explicitados contrato, limites, permissões de configuração e diferenças entre produto, fixtures e política de Pull/Push, sem alteração funcional.

## Revisão de lacunas Git diário · T061

- Conferidas as falhas demonstradas em T051–T060 e as correções já existentes, com repetição de 36 testes frontend, duas regressões de revisão observada e quatro testes do filtro IPC.
- Nenhuma correção adicional de produção necessária no recorte revisado; divergências documentais e consolidação final permanecem em T062–T064.

## Validação SSH real pela interface · T060

- Executados dois commits/Push, dois Fetch e dois Pull pelo ArP no repositório de testes autorizado, com conteúdo sintético e conferência de refs, índice e arquivos.
- Confirmados loading, bloqueio das ações e check temporário; adicionados teste desktop opt-in, evidências e suporte restrito da fixture no portal de testes.

## Preparação da validação SSH real · T059

- Conferidos conta e estado remoto do repositório de testes autorizado, com consultas somente de leitura.
- Preparados dois clones independentes e roteiro com conteúdo exato, ações pelo ArP, verificações e limpeza. Nenhum novo commit ou envio; execução da interface segue na T060.

## Validação de transporte Pull/Push · T058

- Criada fixture local de escrita SSH/HTTPS, com remotos independentes, TLS e autenticação sintéticos, limites e verificação de limpeza.
- Validados 18 cenários do serviço segundo ADR 022: sucesso, conflitos, rejeição sem force, host desconhecido e falhas de autenticação/TLS. Política de produção preservada; validação real segue separada.

## Validação de transporte Fetch · T057

- Atualizado o roteiro de loopback para o modelo vigente da ADR 045, distinguindo provas históricas de configuração montada.
- Validados dez cenários sintéticos do serviço Fetch: sete SSH e três HTTPS, sem uso de credenciais reais ou serviços externos. Pull/Push permanecem na T058.

## Feedback e teclado Git · T056

- Mantido o aviso de possível alteração também nas falhas de Pull e Push; falha ao solicitar cancelamento agora aparece como alerta.
- Melhorado o diagnóstico de interrupção sem causa confirmada e ampliadas as provas de teclado, cancelamento, obsolescência e resposta tardia.

## Validação do ciclo de vida Git · T055

- Ampliadas as provas locais de cancelamento, revogação, serialização e prazo real de 120 s para Fetch, Pull e Push, incluindo liberação de conexão e uso independente de outro repositório.


## Revisão observada de seleção Git

- Aprovada a ADR 046 e implementada a primeira fatia de stage/unstage por revisão opaca, com recusa de estado divergente e atualização exigida na interface.


## Isolamento Git · T054

- Estendida a revalidação da geração de confiança às requisições comuns na fila e às respostas de sucesso IPC; adicionadas regressões de propriedade e erros de autorização na interface.
- Documentada a lacuna de stage sobre estado vivo após consulta de status e proposta a ADR 046 para revisão observada nas mutações.

## Interface de sincronização Git

- Fetch, Pull e Push mostram carregamento no botão e um check verde temporário após sucesso, com bloqueio compartilhado entre painel e rodapé; erros e avisos importantes permanecem visíveis.

## Planejamento de Git diário e remoto

- Detalhada a T054 em tarefas de isolamento por janela/workspace, confiança, estado obsoleto e evidências; testes ainda não foram executados por esse planejamento.
- Registrado relato do proprietário de sucesso do roteiro manual de sincronização SSH pelo ArP, com progresso e sucesso no Push; limitações da observação documentadas.
- Publicada por solicitação explícita do proprietário a branch inicial de fixture no repositório de testes; envio foi feito pela CLI Git e não representa validação do ArP.
- Registrado o alvo de testes GitHub indicado pelo proprietário e preparada fixture local sintética; consulta SSH não retornou refs e nenhum commit ou push foi feito.
- Inventariada a cobertura SSH/HTTPS de Pull/Push e preparado roteiro revisável para fixtures e validação externa; nenhum transporte ou envio foi executado nesta etapa.
- Adicionada regressão de stage/unstage para preservar outro arquivo e recusar índice bloqueado; inventário US1 ampliado com suíte Git, IPC e testes de componentes executados em fixtures locais.
- Acrescentada regressão para conflito no Pull do upstream e verificações de HEAD, índice e disco na sincronização local.
- Repetido o fluxo desktop de Push, Fetch, Pull e revogação com build atualizado e fixture isolada; avisos de GVfs e acessibilidade registrados.
- Acrescentada subfila US1 e inventário inicial de evidências; nove regressões de Fetch passaram com fixtures locais, enquanto dois testes permaneceram ignorados.
- Detalhado o plano Spec Kit da US1, com matriz de validação, estado das evidências e condições para o aceite; nenhuma funcionalidade ou teste foi executado por esse planejamento.

## Ferramentas de desenvolvimento

- Adicionada a skill `$economizar-contexto` para pesquisa de leitura com delegação seletiva a subagente econômico, quando disponível; a economia ainda não foi medida.

## Fetch com Git e SSH do sistema

- Verificada no desktop a revogação de confiança durante Fetch em conexão de fixture:
  o cliente encerrou a conexão e retornou cancelamento com possível alteração.
- Repetido com sucesso o teste do prazo integral de 120 segundos em fixture local.
- Seguindo a direção escolhida pelo proprietário, Fetch em workspace confiável usa
  a configuração Git e SSH do projeto e da conta. O usuário autoriza seus riscos ao
  confiar no projeto; destino e comandos podem ser influenciados por essa configuração.
- O painel e o rodapé oferecem Fetch manual do upstream, com progresso, cancelamento
  e indicação de reescrita de refs. As limitações estão na ADR 045.

## Fetch separado em preparação

- Pesquisada recusa de configuração SSH por presença em fixture e identificado que
  a configuração de sistema Fedora inclui política criptográfica; a escolha de
  compatibilidade e os controles de concorrência continuam pendentes.
- Ampliadas as sondagens SSH sobre includes, `Match exec` e troca após checagem de
  ausência; documentada uma candidata conservadora de recusa, ainda sem aceite.
- Pesquisada a interpretação de configuração SSH: `ssh -G` executou `Match exec`
  em fixture; uma prova isolada com agente e `-F /dev/null` passou, sem resolver a
  política de aceitação da configuração real da conta.
- Acrescentada prova SSH de fixture com agente temporário, identidade válida e
  agente vazio, sem usar o agente da conta; o Fetch continua bloqueado no IPC.
- Ampliada a prova de configuração montada: um fetch local de fixture obtém o
  destino pelo arquivo privado, mesmo após alteração do original, sem URL nos argumentos.
  A prova não integra o aplicativo nem valida transporte de rede ou autenticação.
- Adaptada a prova combinada SSH/HTTPS de loopback para ler a URL sintética da
  configuração privada; os seis cenários passaram sem URL nos argumentos ou no
  ambiente da invocação Git. Permanecem pendentes os controles integrados do produto.
- Corrigidos os testes Rust de validação de destino: os casos de rejeição agora
  verificam o erro retornado sem imprimir a URL. A validação também recusa URL SSH
  com separador de senha vazio. O Fetch segue bloqueado no IPC; os controles e as
  provas das ADRs 029 e 043 continuam pendentes.

## Identidade do commit

- O commit consulta o nome e e-mail efetivos do Git, respeitando a precedência do projeto
  sobre a configuração global, sem ativar outras opções globais no processo de commit.
  A mudança e seus limites estão na ADR 044.

## Organização da fila 1.0 e planejamento JamirX

- Aprovada a direção de prévia e confirmação do destino para cada fetch; a captura fixada, os detalhes e os controles necessários continuam pendentes (ADR 043).
- Endurecida a validação da listagem de configuração do fetch, preservando formatos Git válidos e sem incluir chaves ou valores nos novos erros; o fetch continua bloqueado no IPC.
- Tornado explícito no painel e no rodapé que fetch continua indisponível; respostas de sucesso obsoletas após mudança de confiança agora indicam possível alteração do repositório.
- Acrescentados um modelo em memória para uma ação do protocolo e uma sonda funcional de bootstrap com filho sintético; nenhum dos dois demonstra isolamento ou controle gráfico do JamirX.
- Detalhadas propostas para emissor sintético de eventos e fronteiras do bootstrap do JamirX; configuração e controles seguem pendentes de revisão e demonstração.
- Identificado na fonte Weston um percurso interno de eventos sintéticos para investigação e documentadas as fronteiras de processos e evidências; controles e configuração de execução continuam pendentes.
- Preparada a ADR 041 com proposta e portões para experimento gráfico sintético de foco; configuração executável e controles permanecem pendentes, sem sessão gráfica.
- Aprovada a preparação do módulo experimental de foco no Weston e de seu roteiro sintético, sem instalação de pacotes ou sessão gráfica nesta etapa (ADR 040).
- Preparado modelo C sintético de foco e roteiro com testes locais; ligação temporária com cabeçalhos Weston verificada sem carregar o módulo ou iniciar sessão gráfica.
- Revisado o protótipo de relatório para recusar etapas duplicadas, desconhecidas ou omitidas e limitar sua simulação; ajustada a verificação de encerramento no timeout da sonda sintética, com testes simulados.
- Aprovada a candidata da ADR 039 para desenvolver componentes mínimos e preparar provas sintéticas sem instalação no host; integração e controles permanecem pendentes.
- Criados modelos fictícios em memória e sonda de permissões com fixtures descartáveis para o JamirX; testes locais passaram, sem demonstrar isolamento ou controle gráfico do cliente.
- Pesquisada a possibilidade de vincular foco e entrada no compositor Weston; a ADR 040 propõe experimento sujeito a aprovação, sem demonstração das garantias.
- Aprovada a direção preliminar da ADR 038 para preparação de provas do JamirX; configuração final e implementação integrada continuam sujeitas a aprovação complementar.
- Preparada matriz documental das provas de isolamento e integração do JamirX, sem declarar execução ou garantias demonstradas.
- Pesquisados canal visual, fronteiras de processos e pacotes; sondagens mínimas de namespaces passaram, sem demonstrar isolamento do JamirX. Preparada candidata de configuração complementar para revisão.
- Inventariado o ambiente gráfico Fedora para o JamirX, comparados candidatos e definida matriz de ameaças; acrescentado portão de prova da integração antes do piloto. A proposta técnica da ADR 038 aguarda aprovação e os controles continuam pendentes de demonstração.
- Ajustada a fila 010 para implementar identidades rastreáveis, preparar o mecanismo antes das provas e fornecer registro básico independente na US1.
- Esclarecido que a exceção constitucional do JamirX não autoriza dados reais ou credenciais como alvos dos testes; envio externo de conteúdo permitido tem exigências próprias.
- Aprovada e aplicada a emenda constitucional 3.0.0 para testes externos restritos a fixtures, condicionada a controles aprovados e demonstrados (ADR 037).
- Planejado o JamirX com pesquisa de interação visual, modelo, contrato e roteiro de validação; arquitetura e piloto aguardam provas e aceites próprios.
- Criada a fila 010 com tarefas por história, portões de arquitetura e isolamento e critérios para o piloto JamirX.
- Registrada na ADR 036 a direção aprovada para ações do JamirX em fixtures; enquadramento constitucional e garantias técnicas continuam pendentes.
- Criada a especificação 010 do JamirX, com critérios de avaliação pela interface e pendência de governança para ações automáticas em fixtures.
- Registrada a prioridade do fetch, a triagem dos requisitos originais e a decisão pendente sobre versões e RPM.
- Planejado o JamirX como cliente externo para avaliação crítica pela interface; piloto e implementação continuam pendentes.
- Esclarecido que a evidência SSH/HTTPS usa serviços e credenciais sintéticos em loopback.

## Testes da configuração inicial de IA

- Ampliadas regressões do componente isolado para adiamento, ferramenta ausente e gravação em andamento; a integração da primeira abertura continua pendente.
- Testadas a troca de ferramenta nas preferências simuladas e a leitura de configuração ausente em novo processo com workspace; o fluxo de adiamento integrado permanece pendente.
- Acrescentada regressão para falha ao trocar a ferramenta nas preferências com IPC simulado.
- Ampliada a regressão de leitura inicial para recusar armazenamento dentro do workspace.
- Documentada e aprovada a direção para impedir sobrescrita de escolhas de IA obsoletas entre processos; implementação e validação continuam pendentes.
- Preparada regressão temporariamente ignorada para escolha obsoleta; execução explícita confirmou a ausência de recusa na API atual.
- Testada contenção de bloqueio no diretório privado com dois descritores independentes; integração segue pendente.
- Verificada contenção do bloqueio entre processos de teste e liberação após saída normal; integração ao armazenamento continua pendente.
- Testada liberação de bloqueio após encerramento abrupto do processo de teste que o detinha.
- Identificada em teste a perda de exclusão quando o diretório bloqueado é substituído; a integração continua bloqueada.
- Testada alternativa com socket Unix abstrato: há contenção no mesmo namespace de rede, mas não entre namespaces diferentes.
- Avaliadas gravações por diretórios fixados após substituição do caminho; a confirmação segura do resultado continua pendente.
- Detalhados no Spec Kit os portões, modelo, validação e subfila da configuração de IA; a implementação continua condicionada às provas da ADR 033.

## Planejamento do piloto macOS completo · 2026-12-22

- Criados plano, contratos e fila da portabilidade do ArP e do instalador ARM64. Os portões de
  segurança, recursos e testes do piloto permanecem pendentes; nenhuma paridade foi declarada.
- Iniciada a fila 008 com inventário e provas em fixtures de revalidação concorrente. Preparado
  experimento de flags nativas Darwin, ainda não executado no macOS; [evidência](docs/evidence/008-macos-descritores.md).
- Preparados casos XPC de descritor inválido e arquivo maior que o limite; execução macOS e
  demais portões de isolamento seguem pendentes. [Evidência](docs/evidence/009-macos-xpc.md).
- Avaliadas opções iniciais de Keychain e mapeados conflitos de atalhos macOS; nenhuma integração
  foi liberada. Uma validação de caminhos falhou e aguarda diagnóstico completo no runner.

## Planejamento do piloto macOS · 2026-12-21

- Registrada proposta de piloto privado Apple Silicon via GitHub, com limitações de portabilidade,
  distribuição sem notarização e validação em Mac real. Nenhum pacote foi gerado.
- Workflow manual de diagnóstico macOS ARM64 executado no GitHub; `cargo check` falhou com 67
  erros. Trecho recebido e metadados ausentes em [evidência](docs/evidence/007-diagnostico-macos.md).
- Aprovada [ADR 026](docs/decisions/026-piloto-macos.md) para portabilidade por capacidade. Primeiro
  experimento de descritores passou no Fedora e no runner macOS, com limitações demonstradas.
  [Evidência](docs/evidence/008-macos-descritores.md).
- Serviço XPC experimental assinado ad hoc iniciou no runner macOS, e a rodada ampliada de
  hardlinks passou; contenção ainda não comprovada. [Evidência](docs/evidence/009-macos-xpc.md).
- No runner macOS, o auxiliar experimental leu uma fixture por descritor e recusou as tentativas
  específicas de acesso por caminho e rede local; o fluxo Git real ainda não foi validado.
- O auxiliar XPC listou a branch de um bundle Git sintético com executáveis Git diretos das
  ferramentas Apple; `/usr/bin/git` falhou no sandbox. Repositórios reais seguem não validados.
- Registrada pesquisa inicial de opções e requisitos para fornecer Git no pacote macOS, sem
  escolher ou distribuir uma versão. [Pesquisa](docs/evidence/010-macos-git-distribuicao.md).
- Experimento de Git compilado e incluído no auxiliar XPC passou no runner macOS com bundle
  sintético; HTTPS e instalador seguem pendentes. [Evidência](docs/evidence/011-macos-git-empacotado.md).

## Piloto pessoal · 2026-12-21

- O proprietário relatou não ter encontrado bloqueios e autorizou a continuidade; pontos de
  melhoria ainda serão priorizados. O relato e seus limites estão em
  [evidência do piloto](docs/evidence/002-ide-diaria.md).

## Título da janela com branch e pasta · 2026-12-18

- O título da janela mostra `branch · pasta — ArP` (com `●` se houver alterações não salvas), para distinguir instâncias no Alt+Tab. A branch vem da leitura Git do próprio backend, só com o workspace confiável, e some ao revogar a confiança.
- O lançador local ganha `StartupWMClass=arpi`, e o GNOME passa a mostrar o ícone do ArP no Alt+Tab. Quem instalou antes: apague `~/.local/share/applications/local.arp.poc.desktop` e rode `scripts/install-local.sh` de novo.

## Confiança lembrada, busca interna, Git à direita e árvore com ícones · 2026-12-18

- Uma pasta já confiada reabre confiável, sem o modal. Renomear, mover ou recriar a pasta volta a perguntar, e revogar esquece. ADR 023.
- Busca no projeto e Abrir arquivo não dependem mais do ripgrep instalado: as crates `ignore` e `regex` rodam dentro do ArP, com as mesmas regras de gitignore, ocultos, binários, links, limites e cancelamento. Regex inválida mostra o erro. ADR 024.
- Git abre na lateral direita com barra de ícones e três colunas (branches, histórico ou comparação, alterações e commit); em painel estreito, abas. O status e o histórico carregam ao abrir.
- Árvore de arquivos com ícones do Material Icon Theme (MIT) por tipo e arquivos ignorados esmaecidos. ADR 025. Ver [evidências](docs/evidence/005-confianca-busca-git-arvore.md).

## IA para commit e Git no rodapé · 2026-12-18

- Editar › Preferências de IA escolhe Claude Code, Codex ou nenhuma ferramenta e o modelo, com aviso de que modelos leves bastam. A sugestão de commit passa a usar a ferramenta já logada na conta, depois da prévia e do envio confirmado, sem shell, hooks nem plugins. Com modelo leve e diff de cerca de 800 tokens, as duas responderam em cerca de 5 s. "Usar no commit" leva a mensagem ao painel Git. ADR 021.
- Ao abrir um projeto, um modal pergunta se você confia nele, explica o que a confiança libera e mantém o modo restrito em "Agora não" ou Escape. A harpia substitui o ícone genérico ao lado de ArP na barra superior.
- Terminal abre já na pasta do projeto ao mostrar o painel, o × fica dentro da aba, sai o botão Encerrar terminal e o atalho passa a ser Ctrl+Shift+T.
- Rodapé com a branch atual, Pull e Push pelo upstream da branch, com a autenticação da conta, sem force e com cancelamento. Troca de branch pelo terminal aparece no rodapé. ADR 022. Ver [evidências](docs/evidence/004-ia-e-git-rapido.md).

## Melhorias do piloto · 2026-12-17

- Abertura com detecção local de PHP/Laravel e ajuste pelo rodapé.
- Menus Arquivo, Editar, Exibir e Sobre, busca por caminho e atalho Ctrl+Shift+G para Git.
- Terminal com shell da conta, nome da pasta, apelidos e encerramento por aba. O divisor usa a altura central disponível.
- Harpia neon nas boas-vindas, em Sobre e no lançador Fedora.
- Correções: atalhos voltam a funcionar com o foco no botão do menu fechado. A lista de branches não mostra mais a branch anterior como atual depois de uma recarga com falha. Ver [evidências](docs/evidence/003-melhorias-piloto.md).

## IDE diária no Fedora — 2026-12-15

- Abas com estado próprio, salvamento ativo, proteção de fechamento e monitoramento agrupado.
  Painéis redimensionáveis, abertura rápida entre abas e preferências por usuário.
  Ctrl+E lista arquivos recentes e permite reabrir abas na última posição durante o projeto.
- Navegação PHP entre documentos, referências e retorno. Comparação de dois arquivos
  salvos com aviso de edições em memória. Terminal recolhível com múltiplas sessões
  e correção de concorrência ao fechar a aba e o projeto em sequência.
- Abertura pelo Git e revisão do índice antes do commit.
- ADRs 014 a 016 aprovadas. Explorador real, busca de arquivos com Ctrl+P, criação
  exclusiva de pastas e arquivos em projetos confiáveis e retomada de até 32 abas.
  O editor permite esquecer a sessão. Ver [evidências da entrega](docs/evidence/002-ide-diaria.md).

## Recuperação de falhas de I/O na resolução de conflitos — 2026-12-15

- Acrescentada injeção de falha antes de cada limite instrumentado de escrita/sincronização na
  transação de conflito e uma regressão que recupera o arquivo e o índice para cada limite.
- A varredura encontrou `index.lock` vazio após falha de gravação; o backend agora confere a
  identidade do inode criado antes de removê-lo em falha. Teste completo, Clippy e formatação
  passaram; rebuild Tauri e smoke desktop Fedora (1 teste, fixture descartável) passaram.
  Limitações restantes estão em [evidência G05.5](docs/poc/evidence/git-conflict-resolution.md).
- Um teste com processo externo alterando o worktree durante a confirmação comprovou que ArP
  retorna `STALE`, preserva os bytes externos e recusa a recuperação divergente.
- Um `git add` concorrente foi recusado pelo `index.lock` mantido pela transação; ArP concluiu
  sem lock órfão nem entradas de conflito restantes.

## Aceite da PoC e autorização do incremento Git — 2026-12-14

- O proprietário aceitou a PoC (T050) conhecendo as limitações documentadas e autorizou avanço
  incremental para a fundação; isso não declara o MVP completo.
- ADR 012 aprovada para seu primeiro incremento somente de leitura: branches locais e comparação
  de commits. As mutações de branches e resolução de conflitos receberam aceites específicos.
- G05.1–G05.3 concluídas: branches locais e comparação das pontas com IDs opacos, paginação,
  estado obsoleto, UI somente leitura e smoke desktop em fixture, incluindo revogação de confiança.
  Testes e limites estão em [evidência G05](docs/poc/evidence/git-branches.md).
- G05.4 aprovada e concluída: criar branch local sem mover HEAD e trocar após prévia/confirmação
  somente com worktree limpo. Backend, interface, regressões e smoke desktop em fixture descartável;
  detalhes em [evidência G05.4](docs/poc/evidence/git-branch-mutations.md).
- ADR 013 aprovada e G05.5 implementada: resolução visual de conflitos simples de texto com prévia,
  confirmação explícita e journal privado recuperável. Rename/modify, symlinks e conflitos especiais
  são recusados também no backend; a limpeza do journal usa renomeação retomável após interrupção.
  Validação de aceite parcial e
  lacunas restantes em [G05.5](docs/poc/evidence/git-conflict-resolution.md).

## Medição do helper Git — 2026-12-14

- I07 concluída: adicionado benchmark exploratório que amostra `/proc/<pid>/status` e
  `smaps_rollup` do PID exato do auxiliar durante a leitura da página. Quatro execuções capturaram
  RSS/PSS para fixtures de 1 e 54 commits; números, quantidade de amostras e limites estão em
  `docs/poc/evidence/git-isolation.md`. O valor é máximo observado, não high-water mark do kernel.
- G02/I01–I07 aceitas no escopo documentado. As medições end-to-end de snapshot/primeira página
  e cópia permanecem distinguidas das amostras de memória do helper. Naquele registro, T050 e
  ADR 012 ainda aguardavam decisão; o aceite posterior e a conclusão de G05.1–G05.3 estão acima.

## Isolamento Git e integridade do índice — 2026-12-11

- Fechadas I03/I05 com bind mount em namespace privado, troca concorrente de ref por symlink
  externo, hardlink conforme o contrato, limite de entradas, timeout de cópia e ENOSPC real em
  tmpfs com limpeza da cópia parcial.
- Corrigida aceitação de índice com checksum adulterado: SHA-1 collision-aware e SHA-256 são
  verificados antes das consultas Git; testes recusam índice corrompido nos dois formatos.
- Suíte Rust completa naquele estado: 152 passaram, 2 ignorados. Git: 27 passaram, 1 ignorado.
  Clippy e rustfmt passaram. Auditoria Cargo: zero vulnerabilidades/yanked; resta o aviso de
  `chrono` sem manutenção. A medição de I07 foi concluída em 2026-12-14.
- Atualizado Serde 1.0.229 para 1.0.230 porque 1.0.229 foi yanked por requisito de MSRV
  incompatível entre o pacote e a derive; o projeto exige Rust 1.92. A auditoria posterior não
  reportou mais versões yanked.

# Regressão SHA-256 para diff Git — 2026-12-11

- Adicionado teste de serviço staged/unstaged em fixture SHA-256 que confere OIDs, BOM/CRLF e
  preservação byte a byte do índice e do arquivo em disco; cobertos também criação/remoção
  staged, HEAD sem commit, vazio/ausente, intent-to-add e conflitos nos dois escopos. Caminhos
  com hífen/pathspec, espaço, Unicode, dois-pontos e newline; symlinks e FIFO rejeitados.
  Adicionada regressão de objeto Git corrompido, UTF-8 inválido e `ENOSPC` injetado no writer.
  I02 concluída nesse registro; as regressões posteriores de 2026-12-11 fecharam I03/I05;
  ver `docs/poc/evidence/git-isolation.md`.

- Corrigida validação de geração de confiança no serviço e na entrega IPC: uma comparação em fila
  não pode publicar resultado após revogar e conceder confiança novamente (`STALE`).

# Histórico Git paginado e grafo — 2026-12-09

- Implementados histórico do HEAD e ancestrais, grafo de merges, paginação de 50 commits e cursor
  opaco com autorização e expiração. Leitura usa a cópia privada e executor Git isolado aprovados.
- Suítes completas Rust/frontend, build de produção e smoke desktop Fedora passaram. Fixture SHA-256
  empacotada confirmou duas páginas. Medição exploratória: 29–31 ms para 1 commit e 38–42 ms para
  54; RSS/PSS do auxiliar não foram medidos. Ver `docs/poc/evidence/git-history.md`.

# Painel Git organizado — 2026-12-09

- Separados arquivos staged, unstaged, não rastreados e conflitos. Arquivos MM aparecem nos dois
  grupos aplicáveis; após stage/unstage o painel consulta novamente o status e bloqueia staging
  quando os dados preservados estão desatualizados.
- Regressões unitárias Git e smoke desktop da comparação passaram. A validação desktop usou
  fixture descartável no Fedora com seletor de diretório simulado.

# Comparação Git isolada funcional — 2026-12-09

- Implementadas cópia privada limitada, recuperação de órfãos e consultas Git restritas por
  Landlock/seccomp. Diff por arquivo mostra HEAD/índice ou índice/disco em somente leitura.
- Passaram suíte Rust completa (cofre real ignorado), 18 testes Git, 9 testes focados da cópia,
  Clippy e 43 testes frontend (1 todo). Release e teste desktop passaram em sessão normal do
  Fedora com seletor simulado. Executor com namespaces recusou isolamento, sem fallback.
- Limites: 32 MiB de dados copiados, 4.096 componentes, índices v2/v3, Linux x86-64 com Landlock
  ABI >=5. Checksum do índice não é recomputado; montagem cruzada e ENOSPC em gravação não foram
  exercitados. Aceite detalhado permanece parcial; ver `docs/poc/evidence/git-isolation.md`.

# Aprovação do isolamento Git — 2026-12-09

- Proprietário aprovou ADR 010 e implementação com agentes. ADRs 009/010, módulo Git e tarefas
  registram a autorização e o aceite pendente para formatos, isolamento, limites, ciclo de vida
  e medições em fixtures. A aprovação não altera resultados anteriores nem o aceite da PoC.
- Teste desktop da comparação preparado para conferir integridade do índice/disco e ambos os
  painéis somente leitura, revogação e fechamento. Execução aguarda backend e build integrados;
  nenhum resultado desktop novo é declarado nesta atualização documental.

# Comparação Git por arquivo — em andamento

- ADR 009 aprovada: contrato tipado e interface da comparação staged/unstaged preparados, com
  leitura somente, tratamento de arquivo ausente e cancelamento. A operação retorna erro de
  indisponibilidade até haver isolamento comprovado dos objetos Git; não está utilizável.
- A investigação identificou que Git pode seguir symlinks e alternates fora da raiz. A ADR 010
  propõe cópia temporária limitada e Landlock; aprovada em 2026-12-09. O custo e a compatibilidade
  com repositórios grandes permanecem por medir.
- Frontend: 43 testes passaram, 1 todo; typecheck, lint e formatação passaram. Testes Rust Git:
  14 passaram, incluindo bloqueio nos dois escopos; 4 testes positivos foram ignorados enquanto
  o isolamento não existe. Clippy e rustfmt passaram. Desktop do diff Git não foi executado.

# Revisão de encerramento e planejamento Git — 2026-12-08

- Terminal aguarda confirmação de encerramento antes de remover uma aba e mantém erro visível;
  comparação entre arquivos preserva espaços válidos nos nomes.
- Supervisor Linux trata saída antecipada do analisador, fechamento normal e executável
  renomeado sem fallback silencioso. Em teste desktop com SIGKILL ao ArP, analisador e filho
  descartáveis desapareceram. A alteração para nome alternativo não teve teste específico.
- Frontend: 39 testes passaram, 1 todo; typecheck, lint, formatação e smoke desktop das abas
  e comparação passaram. Rust: 2 regressões do supervisor e 5 de integração de linguagem
  passaram, Clippy e formatação passaram. O teste desktop usou seletor simulado.
- Preparada ADR 009 para diff visual Git; execução aguarda aprovação do proprietário.
- Corrigida também a coleta ao falhar a preparação da sessão LSP; regressões de stdin e stdout
  ausentes passaram e o teste desktop de SIGKILL passou novamente no release final. Falhas reais
  de `fcntl` e criação de thread não foram induzidas.

# Terminal e comparação de arquivos — 2026-12-08

- Interface de terminal suporta até quatro abas independentes por workspace confiável; cada
  sessão inicia por ação explícita e é encerrada ao fechar a aba ou revogar confiança.
- Editor permite comparar dois arquivos do workspace em somente leitura com Monaco, usando
  conteúdo salvo em disco; resultados obsoletos são descartados e modelos liberados.
- Typecheck, lint, formatação e 36 testes frontend passaram (1 todo); build de produção e smoke
  desktop das duas funções passaram com repositório descartável e seletor simulado. Git visual,
  histórico e branches estão planejados em `docs/tasks/001-terminal-diff-git.md`.
- Proprietário dispensou comparação de desempenho com PhpStorm; não há medição que comprove
  diferença de consumo. T047/T048/T050 permanecem abertas.

# Supervisão do analisador e solicitações LSP — 2026-12-08

- Implementadas as ADRs 007 e 008, aprovadas pelo proprietário: sessões LSP Linux agora têm
  supervisor de vida restrito e o leitor separa solicitações do servidor de respostas.
- O teste Rust do supervisor encerrou um analisador descartável e seu filho após EOF; teste de
  colisão de ID respondeu a `window/showMessageRequest` e recebeu a definição. Suíte Rust ampla
  passou parcialmente: a primeira execução revelou incompatibilidade do helper com harnesses
  Cargo, corrigida com caminho direto exclusivo para esses harnesses; repetir toda a suíte.
- O teste desktop da solicitação LSP passou com build de produção e seletor simulado. As duas
  tentativas anteriores usavam binário Cargo com configuração de desenvolvimento e falharam
  antes do workspace por conexão recusada ao servidor Vite. O teste de morte abrupta do
  processo ArP ainda precisa de resultado; T047 permanece aberta.

# Solicitação LSP concorrente — 2026-12-08

- Um servidor LSP de demonstração reproduziu falha na aplicação: solicitação do servidor com ID
  igual ao de consulta ativa ficou sem resposta. Teste nativo falhou conforme observado; ADR 008
  propõe tratamento com limites e aguarda aprovação. A matriz original e a repetição continuam
  documentadas separadamente.

# Matriz offline e protocolo do executor — 2026-12-08

- Dependências públicas fixadas foram reobtidas em cache isolado após ausência do cache anterior;
  oito instalações Laravel passaram em rede isolada sem scripts/plugins e sem mudar lockfiles.
- Na matriz inicial, 6 casos Laravel 11 ficaram não executados após resposta JSON-RPC incorreta
  do executor. Corrigido e testado o executor; repetição passou 4 casos required e manteve 3
  falhas exploratórias. Resultados originais e repetição preservados em `docs/poc/offline/`.

# Navegação PHP e seleção automatizada — 2026-12-08

- Registrados recursos de definição e sugestões do Monaco e corrigidas respostas LSP de definição
  e referências para URIs virtuais, com rejeição de destinos externos. F12 e diagnóstico PHP
  passaram no release offline; testes Rust, frontend e Clippy passaram.
- Portal simulado restrito a fixtures e namespace de rede/PID permitem executar os testes
  desktop sem seleção humana. Passaram smoke, Git local, duas janelas e isolamento dos canais.
- Onze analisadores de demonstração remanesceram após tentativas falhas e foram encerrados após
  verificação por pidfd. A contenção nova de testes passou numa falha intencional; correção do
  produto permanece proposta na ADR 007. T018 concluída nas amostras; T047 permanece aberta.

# Diagnóstico PHP offline — 2026-12-08

- Teste nativo de análise PHP passou em rede isolada: Phpactor conectou e a interface recebeu
  diagnóstico de erro sintático pelo canal IPC. Navegação e isolamento entre janelas seguem
  pendentes; tentativas anteriores com falhas no roteiro estão na evidência desktop.

# Canal de diagnósticos PHP — 2026-12-08

- Aprovada e implementada a revisão da ADR 006: `language_start` recebe Channel tipado e o
  backend entrega diagnósticos por ele, sem habilitar eventos globais. A interface descarta
  notificações de outro workspace e callbacks de sessão substituída ou encerrada.
- Passaram 6 testes Rust IPC, 5 de linguagem, 3 testes frontend de linguagem, typecheck,
  lint, formatação, Clippy e build release. Teste nativo offline falhou por erro no roteiro
  (abertura sem fechar o arquivo anterior); roteiro corrigido, repetição aguardou seletor e
  foi encerrada. Isolamento nativo entre janelas segue pendente; não há aceite da integração.

# Revisão de isolamento LSP — 2026-12-08

- Aprovada a proposta inicial ADR 006; revisão posterior identificou que eventos Tauri podem
  alcançar listeners globais em outras janelas. Não foram habilitadas permissões. ADR atualizada
  com alternativa de canal IPC e pedido de aprovação da revisão; validação LSP segue pendente.

# Duas janelas e bloqueio LSP — 2026-12-08

- Teste de dois workspaces passou: terminais simultâneos e continuidade do segundo após fechar
  o primeiro. Tentativas anteriores e limites permanecem registrados na evidência desktop.
- Diagnosticada recusa ACL ao registro de eventos usado pela integração visual LSP na janela
  principal. Preparada ADR 006 para revisar permissão mínima; nenhuma capability foi alterada.

# Fluxo integrado offline — 2026-12-08

- Smoke integrado ampliado passou em namespace de rede isolado com somente loopback: editor,
  terminal, busca, Git local e IA mock. O carregador GTK iniciou após remover capacidades
  excedentes antes do driver. Navegação LSP offline não foi exercitada.
- Adicionado teste de duas janelas com demonstrações distintas; tentativas pararam na guarda
  de sentinela com pasta diferente da esperada. Em nova execução ambos os terminais responderam,
  inclusive o segundo após fechamento do primeiro workspace; uma letra perdida na entrada
  WebDriver fez a asserção falhar. O teste foi ajustado e permanece sem aprovação completa.

# Retomada da validação — 2026-12-08

- Smoke integrado ampliado passou online em demonstração descartável, incluindo colagem Unicode,
  salvamento, política de conteúdo, terminal, busca, Git e IA mock. Evidência em `docs/poc/evidence/desktop.md`.
- A tentativa offline falhou na inicialização GTK/glycin antes de criar sessão WebDriver; fluxo
  offline não executado. T018/T047/T048/T050 seguem abertas. PhpStorm estava em uso e não foi alterado.

# Rodada manual concluída e pausa — 2026-12-07

- Arquivo grande salvo com 8.100.032 bytes: prefixo original de 8.100.000 bytes intacto e sufixo
  igual ao snapshot validado. Recuperação de `large.txt` limpa; cópia de conflito preservada.
  Sequência de save/reabertura dada como concluída pelo proprietário; app encerrou com exit 0.
- Rodada online de edição concluída nas amostras. Registrado engine IBus US International
  observado, sem ampliar a cobertura a outros IMEs ou inferir desempenho.
- Trabalho pausado conforme pedido. Checkpoint em `START-HERE.md`; offline, duas janelas/
  ferramentas, medições e decisão final permanecem pendentes. Fundação não foi liberada.

# Arquivo grande e fechamento protegido — 2026-12-07

- Na sessão real, arquivo de 8,1 MB foi aberto, editado no final e mantido aberto após tentativa
  de fechar sem salvar. Título e log de conflito confirmaram a recusa. Snapshot `0600` contém
  todo o prefixo original intacto e a linha nova com acentos; disco original permaneceu intacto.
- Save/reabertura seguem pendentes. Não foram inferidos tempos ou consumo de memória deste teste.
  Evidência em `docs/poc/evidence/us1-large.md`.

# Recuperação após falha confirmada — 2026-12-07

- Comparação visual das duas revisões confirmada pelo proprietário. Após verificar o snapshot,
  a instância descartável foi encerrada abruptamente por pidfd; ArP e filhos WebKit encerraram
  sem limpeza adicional. O processo retornou exit 137 esperado pela simulação.
- Na reabertura, o proprietário confirmou a edição recuperada em somente leitura e Salvar
  desabilitado. Digests do arquivo externo e do snapshot permanecem preservados. Conflito,
  comparação e recuperação passaram nas amostras; T018 ainda aguarda os cenários restantes.

# Conflito externo na sessão real — 2026-12-07

- O proprietário tentou salvar a edição após substituição externa controlada e recebeu a
  recusa esperada. Hashes conferidos: versão externa no disco e edição no snapshot preservadas.
  Cenário de conflito passou na amostra; comparação visual e recuperação seguem pendentes.
  Evidência em `docs/poc/evidence/us1-conflict.md`.

# Confirmação visual e sequência US1 — 2026-12-07

- O proprietário confirmou a colagem sem sobreposição no release atualizado (“Sim perfeito”).
  ADR 005 e evidências atualizadas. As tentativas falhas do smoke ampliado permanecem registradas;
  a confirmação manual não foi convertida em resultado automático.
- Preparados `conflict-check.txt` e `recovery-check.txt` no workspace descartável para os
  cenários restantes de T018. `manual.txt` preservado; conflito/diff/crash ainda não executados.

# Correção aprovada do layout Monaco — 2026-12-07

- O proprietário aprovou a ADR 005 (“ok faça”). Aplicado o patch de CSP em produção/dev para
  permitir CSS inline exigido pelo Monaco; scripts/eval, origens e capabilities mantêm limites.
  O teste IPC verifica explicitamente que a exceção existe somente em `style-src`.
- Passaram os seis testes IPC, Clippy, formatação Rust e 31 testes frontend (1 todo), typecheck,
  lint e Prettier. Build release passou, junto aos quatro casos básicos de desktop; o caso
  integrado ficou ignorado na rodada padrão. Repetição explícita da colagem aguarda seleção nativa.
- O smoke integrado agora cobre colagem Unicode em várias linhas, gravação real por Ctrl+S,
  geometria das linhas, ausência de violações de estilo e bloqueio de script inline, preservando
  BOM/CRLF. Resultado desse novo trecho ainda não foi declarado aprovado.
- A política do release passou em teste nativo: posição de 114 px e tema dinâmico aplicados,
  scripts inline bloqueados e nenhuma violação de estilo. Três casos de segurança passaram.
  A primeira repetição ampliada do smoke falhou numa asserção frágil de visibilidade de duas
  linhas; diagnóstico foi registrado e a medição ajustada para a própria linha colada.
- Outras repetições do smoke ampliado não chegaram à colagem na fixture esperada: editor
  ausente numa rodada e sentinela divergente na seguinte, sem edição antes da validação.
  O fluxo completo não foi marcado como aprovado. A confirmação visual seguirá na versão
  recompilada; a janela antiga foi preservada até o proprietário salvar e fechar.

# Reprodução do layout Unicode e proposta de CSP — 2026-12-07

- Após abrir o arquivo, o proprietário confirmou atalhos funcionando e mostrou caracteres
  colados sobrepostos. Os bytes salvos permaneceram íntegros. A reprodução em build de frontend
  e WebKit identificou 49 estilos bloqueados pela CSP, com a sétima linha desenhada no topo.
- Dois casos comparativos passaram: a política atual reproduz o defeito; a candidata com
  CSS inline posiciona as linhas corretamente e mantém scripts inline bloqueados. Artefatos
  em `docs/poc/evidence/editor-layout.md`. O teste usa clipboard/IPC simulados.
- ADR 005 e patch de configuração/teste IPC preparados. Não aplicados ao Tauri: mudança
  relevante de segurança depende da aprovação do proprietário. T018 continua parcial.

# Investigação de teclado na sessão real — 2026-12-07

- O proprietário relatou digitação acentuada/clipboard funcionando e falha em Ctrl+Z,
  Ctrl+Shift+Z/Ctrl+S; depois esclareceu que usou Título revisável/Corpo revisável da IA.
  O registro foi corrigido: a rodada física no editor de arquivos ainda não ocorreu, e T018
  permanece aberta. O smoke anterior usava o botão Salvar e não cobria esses atalhos.
- Adicionada regressão em `tests/browser/` com Monaco/WebKit real, Vite local e IPC simulado
  pela API oficial de mocks em navegador sem privilégios nativos. Um teste passou com os três
  atalhos; reprodução física no Tauri aguarda abrir `manual.txt` e testar no editor.
  Tentativas de infraestrutura e limites estão em `docs/poc/evidence/editor-shortcuts.md`.

# Auditoria Rust e correções de dependências — 2026-12-07

- `cargo-audit 0.23.0` instalado no diretório local de ferramentas após autorização do proprietário.
  A primeira auditoria retornou duas vulnerabilidades serde_json e avisos chrono/pin-project-lite.
- Fixado `serde_json = "=1.0.157"` para RUSTSEC-2026-0649/0650 e atualizado somente
  `pin-project-lite` transitivo para 0.2.19, removendo o aviso de pacote yanked do projeto.
  Lockfile preserva versões/checksums; nenhuma troca de stack ou nova dependência direta.
- Auditoria repetida: exit 0, zero vulnerabilidades e um aviso informativo de chrono sem
  manutenção, opcional de serde_with e ausente da árvore ativa consultada. Aviso registrado,
  sem ignore de advisory. `npm audit` repetido também retornou zero achados.
- Duas regressões para validação/nesting de JSON adicionadas. A suíte Rust passou com 104 testes
  (1 probe real ignorado); Clippy e formatação passaram. Evidências antes/depois e limites em
  `docs/poc/evidence/quality.md`, com relatórios JSON de ambas as auditorias.
- Build release com Cargo offline e lockfile corrigido passou; smoke desktop repetido aprovou
  quatro casos básicos e ignorou o integrado por falta de seleção nativa. T049 concluída;
  T018/T047/T048/T050 continuam pendentes, e o aceite da PoC permanece com o proprietário.
- Na execução interativa seguinte, o proprietário selecionou a pasta descartável e o smoke
  integrado passou (1 teste, 0 ignorados): editor/BOM/CRLF, terminal/coleta do filho, busca, Git
  local e IA mock com invalidação do staged e rascunho preservado. T018/T047 seguem parciais
  até concluir os cenários gráficos restantes; detalhes em `docs/poc/evidence/desktop.md`.

# Encerramento e verificações da PoC — 2026-12-06

- Corrigida regressão que deixava analisador PHP vivo ao fechar workspace durante `initialize`.
  Sessão registrada antes do handshake, escrita LSP limitada por prazo/backpressure e cleanup
  com orçamento; falha mantém o registro para nova tentativa. IPC bloqueante usa worker.
- Terminal mantém cwd por descritor mesmo com substituição do caminho da raiz. Buffer marcado
  como não salvo impede teardown nativo; erro de fechamento reabilita a janela para recuperação.
- Validação final desta rodada: 102 Rust aprovados (1 probe real ignorado), 31 Vitest aprovados
  (1 todo gráfico), 10 testes Python, typecheck/lint/formatação/Clippy e build release passaram.
  Smoke desktop com Cargo offline: 4 casos básicos aprovados e 1 integrado ignorado.
  `npm audit` retornou zero achados após override DOMPurify 3.5.0.
- Preparados smoke integrado e gerador de demonstração Git local com sentinela/segredo fictício.
  Evidências em `docs/poc/evidence/quality.md` e `desktop.md`; T018/T047 seguem aguardando
  interação nativa. Cargo audit depende da instalação autorizada da ferramenta ausente (T049).
  Comparação real T048 e decisão T050 continuam pendentes; fundação do produto bloqueada.

# Sugestão simulada de commit — 2026-12-04

- T043–T046 adicionaram regressões, serviço e painel de IA mock determinística, sem provedor real. Preview contém somente staged elegível, com exclusões padrão/projeto e redação de segredos; prompts confiáveis são exibidos como dados e parâmetros estruturados personalizam a mensagem.
- Diff/regras alterados exigem novo preview. Observação fixa do índice Git invalida a sugestão sem apagar edição manual; geração/cancelamento usam operações tipadas, e não há botão de commit/push neste painel.
- Cinco testes Rust da IA e três testes do painel passaram; a suíte ampla anterior passou com 98 testes Rust (1 cofre ignorado) e 30 Vitest (1 todo gráfico). Detalhes/limites em `docs/poc/evidence/us5.md`. Adicionada regressão de redação para chaves JSON entre aspas.
- DOMPurify transitivo do Monaco fixado por override em 3.5.0 após advisory oficial; npm audit passou com zero achados. A validação final/desktop e auditoria Cargo continuam em T047/T049.

# Interface de busca e sinais externos — 2026-12-04

- T041 integrou busca paginada e limitada, Channels por pull e navegação por linha. Editor recebe alterações por notify, relê por handle e oferece comparação com disco sem substituir buffer/revisão.
- Corrigidos relato falso de sucesso em conflito de save e recuperação de buffer esvaziado. Teardown marca o workspace como fechando antes de coletar serviços, bloqueando novos streams; consultas somente leitura continuam após revogar confiança.
- Suíte completa: 91 Rust aprovados (1 cofre ignorado), 27 Vitest aprovados (1 todo gráfico); typecheck/lint/format/build/Clippy passaram. T042 registrou os cenários reais de serviços locais e limites da validação visual em `docs/poc/evidence/us3.md`. Próxima: T043, regressões de IA mock.

# Interface e IPC Git — 2026-12-04

- T040 adicionou painel status/diff unificado/staging/commit e ações pull/push com remoto local escolhido nativamente e isolado por workspace. Dados são texto escapado; nenhuma operação Git dispara ao montar o painel.
- Git executa no registro de operações, com cancelamento confirmado após cleanup, Channel tipado e resultado parcial preservando OID/pushError. Request/result IPC limitados a 1 MiB e enum de entrada rejeita argumentos extras.
- Passaram 12 testes Git, 6 IPC, Clippy e checks frontend; 22 Vitest aprovados, 1 todo gráfico. Integração desktop completa fica na T042/T047. Evidência em `docs/poc/evidence/git.md`; próxima tarefa: T041, interface e IPC de busca/watch.

# Integração do terminal — 2026-12-04

- T039 ligou xterm 6.0.0/addon-fit 0.11.0 a comandos IPC tipados e restritos, com autorização por janela/workspace, chunks sob demanda por Channel, renderização antes do próximo pull e descarte de callbacks obsoletos.
- Teardown/revogação bloqueiam novas execuções antes de coletar serviços, fora da thread da interface. Testes: 87 Rust passaram (1 cofre ignorado), 19 Vitest passaram (1 todo gráfico), build/typecheck/lint/format/Clippy passaram. Evidências em `docs/poc/evidence/terminal.md`.
- Smoke desktop passou nos quatro casos existentes; validação completa das ferramentas continua na T042/T047. Auditoria npm apontou DOMPurify transitivo do Monaco; T049 tratará a pendência. Próxima tarefa: T040, UI/IPC Git.

# Busca incremental e monitoramento — 2026-12-04

- T038 implementou `services/search.rs`: busca com regex/texto literal, extensões e exclusões, respeitando ignores locais, resultados incrementais tipados com ID/sequência e fim único. Limites de 10.000 ocorrências, chunks de 64 KiB, fila de 4 MiB, quatro streams por workspace e prazo de busca de 60 s; cancelamento aguarda coleta de processos.
- A descoberta usa `rg --files`; arquivos são abertos por handles validados e enviados ao ripgrep em lotes de até 32 descritores fixados. Caminho do executável é configurado no Rust. Sem nova permissão IPC, shell genérico ou instalação de ferramenta do sistema.
- Adicionado `notify` 8.2.0, CC0-1.0, com versão fixada e lockfile, para observação não recursiva dos pais de até 128 documentos selecionados. Substituição atômica sinaliza mudança; overflow exige rescan. O watcher não modifica buffers, revisões ou disco.
- Baseline dos novos testes falhou pela ausência do módulo; após implementação, 86 testes Rust passaram e 1 ficou ignorado (cofre real). Clippy `-D warnings` e formatação passaram. Evidência inclui filtros, Unicode, regex inválida, ausência de resultados, limites, cancelamento, isolamento, sentinela externo, raiz substituída, ordenação dos eventos e conflito de revisão após alteração externa.
- T038 concluída. UI, cancelamento e teardown pela janela serão integrados na T041; próximo passo na sequência: T039 (xterm/IPC do terminal). Auditoria Cargo não executada: `cargo audit --version` informou comando ausente; pendência de T049. Detalhes em `docs/poc/evidence/search.md`.

# Serviço Git local — 2026-12-04

- T037 implementou `services/git.rs`: status porcelain NUL com renames, diff staged/unstaged, stage/unstage por caminhos literais, commit, pull/push local e resultado parcial de commit seguido de push. Os erros preservam código de saída Git e diagnóstico redigido, com indicação de possível alteração local/remota.
- Workspace confiável obrigatório, raiz fixada por descritor, repositório com `.git` próprio, validação de caminhos por `openat2` e serialização por identidade dispositivo/inode, inclusive entre janelas. Sem nova dependência ou comando IPC. O helper existente de coleta de grupos foi compartilhado internamente.
- Serviço bloqueante somente Rust, com token de cancelamento, prazo total de 60 s e limite combinado de stdout/stderr de 4 MiB; cancelamento confirma coleta e não desfaz alterações. Remoto bare local configurado no Rust; protocolos de rede, helper de credenciais e reescrita de URLs bloqueados no fluxo de sincronização.
- Baseline dos testes novos falhou pela ausência esperada do módulo; após implementação, `cargo test --all-targets --locked` passou: 78 testes, 1 ignorado (cofre real). Clippy `-D warnings` e formatação passaram. Testes Git cobrem conflitos, push recusado, hooks, cancelamento, serialização, nomes especiais, arquivo removido, limite de saída e substituição da raiz.
- T037 concluída; evidências e limites em `docs/poc/evidence/git.md`. UI, IPC e vínculo ao cancelamento/teardown da aplicação ficam na T040. Próxima tarefa: T038, busca incremental e monitoramento de arquivos.

# Serviço de terminal PTY — 2026-12-04

- Retomada e conclusão de T036: `terminal.rs` usa `portable-pty` 0.9.0 fixado e lockfile, shell interativo em workspace confiável, IDs por janela/workspace, resize e entrada limitada a 64 KiB. Até quatro sessões por workspace; saída usa fila de 4 MiB com backpressure.
- Fechamento acompanha identidade PID/start time e membros da sessão Linux, incluindo jobs em grupos separados; tenta TERM e KILL e confirma coleta. Espera pelas threads tem prazo e falha explicitamente. Erros de leitura e de espera do processo são distintos de encerramento normal.
- Testes usam somente diretórios descartáveis e cobrem autorização, input/output, cwd, resize, job em background, saída de 6 MiB sem truncamento e fechamento com fila saturada. `cargo test --all-targets --locked`: 69 aprovados, 1 ignorado (probe real do cofre). Clippy `-D warnings` e formatação passaram.
- T036 concluída; evidência em `docs/poc/evidence/terminal.md`. Integração xterm/IPC e fechamento pela janela ficam na T039; não foi executado teste desktop nesta tarefa. Próxima: T037, serviço Git com remoto local.

# Regressões de segurança do workspace — 2026-12-03

- T024 adicionou fixtures e testes de integração Linux para traversal, caminhos absolutos, symlinks internos/externos, corrida de troca do symlink por handle, permissões somente leitura e isolamento entre janelas.
- `cargo test --all-targets --quiet` passou: 47 testes; `cargo clippy --all-targets -- -D warnings` e `cargo fmt --all -- --check` também passaram. O sentinela externo foi verificado intacto.
- T024 concluída; T025 adicionou os contratos do cofre com valor fictício.

# Contratos de teste do cofre — 2026-12-03

- T025 adicionou quatro testes com segredo exclusivamente fictício: round trip e remoção, indisponibilidade sem fallback em arquivo, falha de cleanup reportada e redação/serialização apenas de status.
- Os testes usam adaptador falso para não alterar o Secret Service da sessão. `cargo test --test credentials` passou (4); Clippy `-D warnings`, formatação e `cargo test --all-targets` passaram (51 testes).
- T025 concluída. T026 implementará a integração ao Secret Service e ligará esses contratos a ela.

# Probe Secret Service — 2026-12-03

- T026 implementou probe Linux via `secret-service` 6.0.0 com sessão criptografada DH, item fictício exclusivo por tentativa, comparação dentro do Rust, remoção obrigatória e retorno serializado somente com status. Falha de cleanup é distinta e explícita; não há fallback plaintext.
- Atualizado `Cargo.lock`. `cargo check --locked`, `cargo fmt --check`, Clippy `-D warnings` e `cargo test --all-targets --locked` passaram (51 testes; 1 teste real ignorado por padrão). A execução explícita do teste real contra o Secret Service disponível passou e verificou retorno sem referência serializada.
- T026 concluída. Próxima: T027, integração tipada ao IPC e revisão de capabilities/CSP.

# Integração e validação da US4 — 2026-12-03

- T027 expôs `credentials_probe` somente à janela `main`, executando D-Bus em `spawn_blocking`; a janela workspace não recebe essa permissão. Erros de indisponibilidade, verificação e cleanup mantêm códigos estruturados. Contrato TypeScript contém apenas o status.
- CSP permaneceu restrita; testes verificam workers locais e ausência de origem HTTPS. Build release Tauri, frontend e suíte desktop passaram. Na sessão desktop, o probe principal retornou status-only e a chamada pela janela workspace foi negada pela ACL.
- T028 registrou traversal, symlink race, permissões, isolamento, sentinelas e cofre em `docs/poc/evidence/us4.md`. Nenhum valor fictício apareceu no JSON IPC nem na saída de teste inspecionada. US4 concluída; próxima tarefa: T029 (instrumentação US6).

# Testes de contrato para medições — 2026-12-03

- T029 criou `tests/integration/measurement_test.py` com subprocessos controlados para identidade/árvore, PSS/RSS em bytes e dados indisponíveis, além de classificação required/exploratory e incidentes.
- A baseline inicial parou na ausência esperada de `measure.py`/`validate.py`. Após T030, quatro testes do validador passam e os três cenários de coleta ficam explicitamente skipped até T031. Próximo passo: T031, coletor de processos e medições.

# Agregador de validação da PoC — 2026-12-03

- T030 adicionou `scripts/poc/validate.py`: agrega resultados brutos à matriz completa, materializa ausências como `not_run`, valida identidade/classificação/medições/caminhos e confere o fingerprint do inventário. Evidências extras, duplicatas e desvios de classificação não são ignorados. Strings e campos com formato de segredos comuns são redigidos antes da gravação.
- Códigos de saída: `0` com casos completos e sem bloqueio, `1` para falha required ou incidente de segurança, `2` para casos não executados/entrada inválida. Falhas exploratory ficam `failed` e visíveis.
- `python3 -m unittest ...measurement_test.py`: 4 passaram, 3 skipped aguardando T031 na validação desta tarefa. Smoke em arquivo temporário agregou 112 resultados do T023 (88 passed, 24 failed exploratory, 0 not_run), vinculados ao fingerprint existente; exit code 0 conforme o contrato. Nenhum relatório final foi gerado em `docs/poc/results.json` nesta tarefa.

# Coletor de processos e medições — 2026-12-03

- T031 implementou `scripts/poc/measure.py` para snapshots de uma árvore same-user identificada por PID/PPID/start time, PSS/RSS separados em bytes, CPU em segundos e percentual de um núcleo, contagem de janelas e motivo explícito quando PSS/startup/janelas não podem ser medidos.
- O modo comparativo repete sessões do ArP e baseline em grupos isolados, usa diretórios XDG temporários para perfis cold/warm, aceita somente argv (sem shell), limita repetições/duração e recusa uma instância correspondente já em execução. Cenários de edição/busca/janelas exigem TTY e `--interactive`; sem interação são escritos como `not_run` sem abrir app. Callback `measure_latency` mede somente operações instrumentadas; sem adapter, latência de editor permanece `not_run`.
- `python3 -m unittest discover -s tests/integration -p 'measurement_test.py' -v`: 9 passaram com pai/filho controlados. CLI smoke mediu um processo Python descartável (5 amostras, PSS/RSS/CPU, limpeza do grupo confirmada); smoke comparativo interativo sem TTY registrou `not_run` sem lançar `/usr/bin/true` ou `/usr/bin/false`. Nenhum ArP/PhpStorm real ou benchmark foi iniciado. Próximo passo: T032, gerar relatório parcial reproduzível sem recomendação automática.

# Relatório parcial da PoC — 2026-12-03

- T032 adicionou a saída Markdown ao agregador de `scripts/poc/validate.py`, junto ao JSON, com resumo por alvo/classe, falhas completas referenciadas, casos não executados, fingerprint e limites das versões testadas. O relatório é explicitamente parcial; estado final aguarda o proprietário após T048.
- Gerados `docs/poc/results.json` e `docs/poc/results.md` a partir da evidência real T023: 112 casos, 80 required aprovados, 8 exploratory aprovados e 24 exploratory falhos; zero `not_run`, zero incidentes e exit code 0 para a matriz somente. As falhas permanecem listadas; esse código não constitui aceite da PoC.
- Atualizados `docs/poc/decision.md`, roadmap e tasks. `python3 -m unittest discover -s tests/integration -p 'measurement_test.py' -v`: 10 testes passaram; `py_compile` passou.

# Contratos de processo e PTY — 2026-12-03

- T033 adicionou `src-tauri/tests/processes.rs`: ciclo input/output por PTY, alteração e leitura de dimensões, drenagem de 256 KiB, cancelamento da árvore controlada e revogação do workspace após fechamento. Habilitou os recursos `pty` e `termios` do rustix já fixado; não adicionou crate.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` e `cargo test --manifest-path src-tauri/Cargo.toml --test processes -- --nocapture --test-threads=1` passaram (3 testes). Esses testes exercitam o contrato Linux e o registro de processos existente; integração com serviço/UI continua nas tarefas T036/T039.

# Contratos de Git local — 2026-12-03

- T034 adicionou fixture fonte `fixtures/git/project/` e instruções para provisionar bare remote e clones apenas em diretórios temporários. Os testes usam argv separados, Git config isolada e prompts desativados; não acessam remotos externos.
- `src-tauri/tests/git.rs` cobre status, diff staged/unstaged, stage/unstage, commit, pull/push, conflito de merge e commit local preservado após push recusado (sucesso parcial). `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` e `cargo test --manifest-path src-tauri/Cargo.toml --test git -- --nocapture --test-threads=1` passaram (3 testes). A integração no serviço Git segue na T037.

# Contratos de busca local — 2026-12-03

- T035 adicionou três cenários em `src-tauri/tests/search.rs`: regex com `.gitignore` e glob explícito, nova consulta observando arquivo modificado externamente e cancelamento de ripgrep em FIFO controlado pelo registro de operações. Todos os dados ficam em diretórios temporários.
- `cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check` e `cargo test --manifest-path src-tauri/Cargo.toml --test search -- --nocapture --test-threads=1` passaram (3 testes). O teste confirma nova leitura após alteração; notificação incremental por watcher será verificada com o serviço T038.

# Rechecagem de readiness do Phpactor — 2026-12-03

- A rodada inicial de T023 usou apenas 1 s após `didOpen`; respostas vazias de completion variaram com a indexação. Sondas confirmaram PHP 8.4/8.6 após 3 s, Laravel 6/13 após 10 s e Laravel 12 após 20 s.
- O runner agora aguarda 20 s por padrão e registra primeira resposta, tentativas e tempo. Rechecagem Laravel 12 substituiu os dois resultados transitórios; a matriz final tem 80/80 casos required aprovados, 8/32 exploratórios aprovados e 24 falhas exploratórias documentadas.
- A decisão de avanço da US2 foi resolvida; T024 é o próximo passo.

# Validação real do LSP PHP — 2026-12-02

- Obtido e instalado no diretório isolado do ArP o Phpactor 2026.11.22.0; o SHA-256 local correspondeu ao digest oficial antes da execução.
- Executados os 112 casos de T023 contra o LSP real e as fixtures temporárias com dependências Laravel preparadas offline. 72 passaram e 40 falharam: 16/80 required de completion de método e 24/32 exploratórios; 8/32 exploratórios de completion Facade passaram.
- Definition, references e diagnostics passaram 20/20. Os resultados expected/actual/status e as limitações estão em `docs/poc/evidence/us2.md` e `us2.json`.
- T023 executada; avanço está aguardando decisão do proprietário devido às falhas required.

# Integração Monaco com Phpactor — 2026-12-02

- Ligados completion, definition, references e diagnostics ao editor Monaco, com conversão de posições, validação da versão do documento e cancelamento de requests.
- Diagnósticos e erros de análise são encaminhados à janela do workspace; alterações de confiança, fechamento do documento ou workspace encerram/limpam a sessão.
- Validação: `npm run build`, `npm run typecheck`, `npm run test:unit` (16 passaram, 1 todo), `npm run lint`, `npm run format:check`, `cargo test --all-targets` (43 passaram), `cargo clippy --all-targets -- -D warnings` e `cargo fmt --check` passaram. Build alerta sobre chunks Monaco acima de 500 kB, já documentado. Não houve teste desktop nesta tarefa.
- Na data deste registro, T022 estava concluída e o PHAR ainda ausente; a validação posterior consta na entrada da T023 acima.

# Serviço de linguagem PHP por stdio — 2026-12-02

- Implementado o serviço Rust para uma sessão Phpactor confiável por workspace, com PHP runtime e PHP-alvo separados, negociação UTF-16, framing JSON-RPC/LSP, allowlist de requests/notifications, URI `file:` confinada à raiz e budgets de startup/requests.
- O subprocesso recebe ambiente reduzido e diretórios XDG próprios do ArP. Respostas têm limite de 1 MiB e a fila aplica backpressure até 4 MiB; timeout envia `$/cancelRequest`, e encerramento do serviço/workspace termina o grupo de processos.
- Adicionados `language_start/change/request/stop` com ACL tipada por janela. Testes de mock cobrem initialize, resposta, recusa de método, confiança e teardown. O PHAR do Phpactor não foi baixado nem executado; a validação com a ferramenta real continua em T023.
- `cargo test --all-targets` passou (42 testes). T021 concluída; T022 integra o Monaco.

# Contratos e regressões da linguagem PHP — 2026-12-02

- Criado `src-tauri/tests/language.rs` para validar o alvo PHP 7.0 na matriz, posições UTF-16 das consultas PHP/Laravel, classificação exploratória de Eloquent/Facades, budgets de operação, cancelamento com descarte de conclusão obsoleta e envelope estruturado `TOOL_MISSING`.
- `cargo test --test language` passou (4 testes) e `cargo fmt` formatou o código. Os testes exercitam os contratos já existentes; lifecycle real do processo LSP e resposta a executável ausente serão ligados ao serviço implementado na T021.
- T020 concluída; T021 é o próximo passo.

# Fixtures PHP/Laravel e lockfiles Composer — 2026-12-02

- Preparadas as 20 fixtures do manifesto com fontes de análise, Composer/PSR-4, `composer.lock` e SHA-256 por alvo; os casos e posições LSP 0-based UTF-16 estão mapeados em perfis. PHP 8.6 continua alvo de análise, sem runtime executado.
- Fixados os frameworks oficiais Laravel 6–13 no último patch observado na resolução. Composer update/validate passaram com scripts/plugins desligados; os oito pacotes Laravel foram instalados em diretórios temporários em modo offline usando o cache preparado. `php -l` passou em 104 fontes no host PHP 8.4.1.
- Auditoria Composer sem advisories nas linhas Laravel 12/13 e com advisories/abandono nas linhas 6–11; os códigos de saída e detalhes foram preservados em `docs/poc/evidence/composer-audit.json`, sem ignorar políticas. Nenhum Artisan, runtime antigo ou stub foi instalado/executado. T019 concluída; testes do LSP seguem em T020.

# Recuperação privada do editor — 2026-12-02

- Implementados `file_recovery_read`, `file_recovery_write` e `file_recovery_clear` no diretório local da aplicação. Snapshots são JSON locais em texto claro, com diretório `0700`, arquivos `0600`, identificação por dispositivo/inode do workspace e hash do caminho relativo; limites de 16 MiB por buffer e 64 MiB totais.
- O editor grava snapshot após debounce de 1 s, oferece restaurar ou descartar, e só remove o snapshot correspondente após salvar com sucesso. Digest divergente abre o buffer recuperado em modo somente leitura; o salvamento revalida a revisão e não sobrescreve a versão externa.
- Testes verificam persistência após reabrir o workspace, conflito, descarte, limites, permissões e bloqueio de gravação na UI. T017 concluída. A sessão gráfica, IME, clipboard, atalhos nativos e arquivo grande seguem pendentes na T018.

# Editor Monaco ESM, diff e revisão do buffer — 2026-12-02

- Implementado editor sob demanda com Monaco 0.58.0, tokenizer PHP/HTML/CSS/JS/SQL/TS e workers locais para editor, JSON, HTML e CSS. A tela inicial mantém chunk próprio de 99 kB; os 2,8 MB minificados do Monaco ficam em chunk carregado ao abrir arquivo; o build ainda emite alerta de chunk grande para o editor.
- Adicionado diff entre buffer salvo e atual, salvamento Ctrl+S, proteção contra perder edição digitada durante o IPC, leitura somente leitura e manutenção do buffer após conflito. O build empacota os workers sem CDN.
- Testes cobrem Unicode/foco, revisão e salvamento, conflito, somente leitura e edição concorrente. IME, clipboard, atalhos do WebKitGTK e interação real com workers serão verificadas na T018.
- Passaram 14 testes frontend, typecheck, ESLint e Prettier; há 1 caso `todo` para clipboard/IME/atalhos em sessão gráfica. T014 e T016 concluídas; T018 ainda não executada.

# Leitura e salvamento por revisão — 2026-12-02

- Implementados `file_read`/`file_save` tipados, limitados a 16 MiB e vinculados ao ID de workspace da janela. O backend retorna SHA-256 sobre bytes, encoding UTF-8/BOM, EOL e estado somente leitura.
- O salvamento verifica a revisão, preserva BOM/EOL uniforme e permissões, usa temporário no diretório autorizado e substituição atômica. Conflito detectável retorna erro sem alterar os bytes externos; a verificação otimista está documentada na ADR 003.
- Acrescentados apenas os dois comandos às ACLs `main` e `workspace-*`, sem permissão filesystem genérica.
- Passaram 32 testes Rust, formatação Rust e Clippy `-D warnings`. T015 concluída.

# Fixtures e baseline do filesystem — 2026-12-01

- Adicionadas amostras byte a byte para Unicode, BOM, LF/CRLF/misto, conflito externo, recuperação e permissão somente leitura; testes confirmam leitura autorizada e características das revisões.
- Registrado em `docs/poc/evidence/filesystem.md` que salvar com digest, conflito e recuperação ainda não existem. Esses testes comportamentais aguardam os serviços T015/T017.
- Passaram três testes Rust de filesystem; T013 concluída.

# Abertura e ciclo de vida do workspace — 2026-12-01

- Tauri agora abre workspace por seleção nativa no backend, cria uma janela secundária controlada, oferece trust explícito e fecha workspace/janela após cancelar operações em andamento. O caminho raiz permanece no Rust; capabilities separadas limitam comandos da janela principal e das janelas de workspace.
- A ADR 002 foi aprovada. O plugin `tauri-plugin-dialog` 2.8.4 usa XDG Portal sem binding GTK incompatível; Zenity 4.2.2-5.fc45 foi instalado pelo Fedora após simulação DNF e autorização anterior do proprietário.
- Passaram 25 testes Rust, 7 testes unitários frontend, typecheck, ESLint, Prettier, Clippy `-D warnings` e dois testes desktop (janela principal e janela secundária). A interação gráfica de selecionar/cancelar no portal será exercitada na T018.
- T011 concluída.

# Decisão da integração do seletor nativo — 2026-12-01

- A ADR 002 aprovada adiciona o plugin oficial Tauri Dialog somente pela API Rust, sem API de seleção de arquivo na WebView e sem permissões de filesystem/assets.

# Registros tipados de evidências — 2026-12-01

- Criados estados e classificação de resultados, evidência obrigatória para `not_run`, validação de caminhos relativos e medições finitas com unidade.
- Falhas required ou incidentes de segurança bloqueiam a recomendação. Falhas exploratory sem incidente mantêm status `failed` e ficam registradas sem exigir cobertura dinâmica completa.
- Passaram 11 testes unitários Rust, quatro testes IPC e oito testes workspace/caminhos; `cargo fmt` e Clippy `-D warnings` passaram. T012 concluída.

# Contratos negativos IPC — 2026-12-01

- Adicionados quatro testes Rust de IPC e três testes frontend para alvos, UUIDs e envelopes de erro. IDs cruzados, alvos fora da matriz, limite de concorrência e callback tardio falham explicitamente.
- Registrei a linha de base e os resultados em `docs/poc/evidence/ipc.md`. As chamadas reais por `invoke` continuam pendentes da integração T011.
- Passaram 12 testes Rust (incluindo workspace/caminhos), quatro testes frontend, typecheck, lint e formatação. T010 concluída.

# Capability e CSP mínimas — 2026-12-01

- A capability `poc` vale somente para a janela `main` e permite quatro comandos tipados; nenhuma permissão core/plugin é habilitada e o protocolo de assets externo permanece desativado.
- CSP de produção permite assets locais e IPC Tauri, sem rede externa. CSP de desenvolvimento acrescenta somente Vite em loopback. O helper IPC obtém identidade do label real da janela Tauri.
- Build Tauri, typecheck, build Vite e smoke WebDriver passaram. O driver exibiu uma recusa de conexão transitória durante a prontidão e o retry interno prosseguiu; a suíte terminou com sucesso. T009 concluída.

# Erros estruturados e redação — 2026-12-01

- Criado envelope de erro com códigos estáveis, mensagem redigida, possibilidade de nova tentativa e ID opcional da operação. Erros de workspace, caminhos e operações mantêm falha explícita.
- Adicionada redação de atribuições comuns de segredos, tokens Bearer e credenciais em URLs, sem registrar dumps de ambiente. O redator não substitui a regra de não logar o ambiente bruto.
- Passaram oito testes unitários Rust e oito regressões de workspace/caminhos, `cargo fmt`, `cargo test --release --offline --locked` e Clippy `-D warnings`. T008 concluída.

# Ciclo de vida de operações — 2026-12-01

- Adicionado registro Rust com IDs opacos, vínculo a janela/workspace, estados terminais imutáveis, limites de payload/fila/resultados e concorrência limitada.
- Cancelamento é idempotente e só retorna após o teardown. Processos iniciados por APIs internas do Rust usam grupo próprio, sinal gracioso, encerramento forçado e espera do grupo/filho. Nenhum comando shell foi exposto ao IPC.
- Passaram quatro testes novos de operação, oito regressões de workspace/caminhos, `cargo fmt`, `cargo test --release --offline --locked` e Clippy `-D warnings`. T007 concluída.

## Resolução de caminhos do workspace — 2026-12-01

- O registro Rust abre arquivos regulares a partir do descritor da raiz autorizada. `openat2`, por meio de `rustix`, bloqueia escapes, symlinks e cruzamentos de montagens. O descritor do arquivo preserva a identidade do alvo durante a abertura para leitura.
- Passaram oito testes Rust, incluindo rejeição de caminhos inválidos e FIFOs, troca do caminho da raiz e alterações concorrentes de symlinks. O cenário concorrente passou em 20 repetições com sentinelas temporárias. T006 concluída.

## Workspace por janela — 2026-12-01

- O Tauri inicializa o registro Rust com um workspace por janela. Cada sessão recebe um UUID, começa com confiança desativada e valida a combinação PHP/Laravel pelo manifesto. O caminho absoluto permanece no Rust.
- Adicionados os tipos TypeScript e cinco testes Rust com diretórios temporários para autorização por janela, confiança, reabertura, concorrência, validação e serialização. Os cinco testes, o Clippy e a abertura desktop passaram. T005 concluída.

## Matriz PHP e Laravel da PoC — 2026-12-01

- Declarados 20 alvos com 80 casos obrigatórios e 32 exploratórios de Eloquent e Facades. O inventário registra o SHA-256 do manifesto.
- Documentada a preparação com Composer e testada a restauração offline de uma distribuição sintética a partir do cache, com o lockfile preservado e o script de teste desabilitado. T004 concluída. As dependências e fontes dos 20 alvos serão preparadas na T019.

## Verificações de qualidade da PoC — 2026-12-01

- Adicionados typecheck, ESLint, Prettier, Vitest e WebdriverIO. O teste desktop usa tauri-driver 2.2.0 e WebKitWebDriver com perfil temporário no Fedora.
- Passaram os checks, o teste unitário e o teste de renderização desktop. Fixadas versões corrigidas de `glob` e `minimatch`; `npm audit` retornou zero vulnerabilidades. T003 concluída.

## Estrutura inicial da PoC — 2026-12-01

- Instalados os pré-requisitos do Fedora com autorização do proprietário. Confirmados Rust/Cargo 1.100.0 e WebKitGTK 4.1 na versão 2.54.3.
- Criada a estrutura Tauri 2, Vue 3, TypeScript strict e Pinia, com versões fixadas, lockfiles e binário privado `arp-poc`.
- Verificados build de release, checagem de tipos, formatação Rust e abertura da janela no Fedora. T001 e T002 concluídas. A T003 prepara os testes automatizados.

## Preparação da PoC — 2026-12-01

- Criado o inventário reproduzível da T001 em `scripts/poc/inventory.py`, com relatórios JSON e Markdown em `docs/poc/` e uma proposta de pacotes Fedora para a T002.
- Confirmados PHP 8.4.1, WebKitWebDriver e a versão do PhpStorm pelos metadados locais. A instalação depende de autorização.
- A simulação DNF apontou uma transação offline do Fedora pendente que seria invalidada pela instalação. O resultado está em `docs/poc/install-review.md`.
- A nova simulação resolveu 97 instalações sem atualizar pacotes existentes. O DNF voltou a sinalizar a transação offline pendente, e os 11 pacotes diretos continuam ausentes. T001 e T002 seguem abertas.
- Após a resolução da transação offline, a simulação manteve as 97 instalações e deixou de emitir o aviso de invalidação. A instalação requer acesso de administrador.

## Planejamento Spec Kit da PoC — 2026-12-01

- Constituição inicial 1.0.0 consolidada a partir de AGENTS.md e docs/.
- Feature Spec Kit `001-poc-fedora` criada, com cenários, requisitos, checklist, pesquisa oficial, plano técnico, modelo de dados, contratos IPC/evidências, guia e 50 tarefas pendentes.
- Registradas as escolhas do proprietário: Fedora 45 como referência, portabilidade Linux futura, PHP 7.0+ sem framework com Composer e Laravel 6+ em combinações compatíveis (ADR 001).
- Inventário local somente leitura realizado; Rust/Cargo e bibliotecas de desenvolvimento necessárias ainda ausentes. Nenhuma instalação, compilação ou teste da aplicação foi executado.
- Proprietário definiu Eloquent/Facades como avaliação exploratória com limitações registradas, sem exigir cobertura completa na PoC; recursos PHP convencionais mantêm aceite obrigatório.

## Ferramentas de desenvolvimento — 2026-12-01

- Instalação da CLI Spec Kit `1.4.5` a partir da tag oficial e configuração local para Codex, com nove skills, templates e scripts Bash.
- Instruções de uso adicionadas ao README; `AGENTS.md` preservado e Git não inicializado.
- Verificados versão, ferramentas, integridade da integração, sintaxe Bash e arquivos JSON; fluxo de criação de feature e preparação de plano/tarefas exercitado em diretório temporário, sem Git.
- Constituição permanece como template; nenhum teste da aplicação ou da PoC foi executado.

## Planejamento inicial — 2026-11-30

- Consolidação de requisitos, arquitetura, segurança, desempenho e roadmap do ArP (Artisan PHP).
- Exemplos de configuração e prompt de commit por projeto.
- Nenhuma versão executável publicada.

# 2026-12-11

- Consolidada T048 em `docs/poc/results.json` e `results.md`, incluindo evidências desktop/Git,
  medições disponíveis, limitações e falhas exploratórias sem misturar execuções repetidas.
- T047 documentada como concluída no escopo de smokes por superfície; cinco testes da suíte
  desktop padrão executaram e passaram, oito casos condicionais foram ignorados. T050 permanece
  pendente da decisão explícita do proprietário, com recomendação publicada.
- A04 e I02/I03/I05 concluídas. G02 é funcional na demonstração, mas o aceite amplo continua
  parcial por I07: RSS/PSS do auxiliar não foi obtido.
- ADR 012 proposta para branches locais, comparação de commits, criação/troca seguras e limites
  para conflitos. Não implementar G05 até a aprovação do proprietário.

### Planejamento 1.0 Fedora · 22/12/2026

- Registrada proposta Spec Kit 009 para Git completo e IA com Codex/Claude Code, configuração e chat contextual; não representa funcionalidades implementadas. A definição formal do MVP foi posteriormente resolvida na ADR 027.

### Inicialização pelo terminal

- `arpi` no Fedora inicia a IDE em sessão independente quando chamado em terminal, mantendo o aplicativo aberto após o fechamento do terminal.

### Governança do MVP · 22/12/2026

- Registrado o encerramento do marco MVP por decisão do proprietário na ADR 027 e na constituição 2.0.0; requisitos originais não demonstrados permanecem pendentes.

### Planejamento Git e IA 1.0

- Inventariadas capacidades existentes e lacunas de Git e IA e registrada matriz de escopo de produto; formatos e mecanismos seguros permanecem em análise.

- Preparada a ADR 028 de fetch upstream e validada uma prova local de mapeamento de refs; a proposta ainda depende de aprovação e verificações adicionais antes de implementação.

### Fetch Git upstream no Fedora

- Preparado fetch do remoto upstream pelo rodapé e painel Git, com mapeamento restrito, sem tags ou prune e com cancelamento. A operação permanece bloqueada no IPC até concluir a validação de segurança. Evidências e limitações em `docs/evidence/012-fedora-1-0.md`.

- Reforçada a conferência de branch, upstream, confiança e configuração local antes do fetch preparado; a função permanece bloqueada enquanto seus portões de segurança não forem concluídos.

- Validados, com autorização, seis cenários SSH/HTTPS em servidores de loopback e repositórios sintéticos; o fetch permanece bloqueado enquanto outros portões seguem abertos.

- Confirmada em fixture local uma corrida na configuração do fetch capaz de executar comando do repositório após a última verificação; o IPC continua bloqueado. Evidência e regressões em `docs/evidence/012-fedora-1-0.md`.

- Fixada a opção Git envolvida na corrida e adicionada regressão ativa em fixture; a revisão das demais configurações e o desbloqueio do IPC permanecem pendentes.

- Validada a revogação e coleta de fetch em andamento usando o registro de operações e conexão local de fixture; a sequência completa pela janela/IPC continua pendente.

- Adicionadas regressões para o bloqueio do fetch no IPC, preservação de branches e tags e recusa de configuração local incluída; revisão de configurações permanece em andamento.

- Validada no desktop Fedora, em fixture e rede isoladas, a recusa de fetch antes e depois da revogação de confiança pelo IPC; revogação durante fetch continua pendente.

- Iniciada prova de fetch em cópia Git privada com remoto local; a prova não implementa importação para o repositório original nem aprova isolamento de rede ou autenticação.

- Demonstradas em fixtures locais a importação de objetos e a atualização transacional de duas refs, incluindo falha por estado obsoleto; a prova não representa implementação segura do produto.

- Testada montagem privada em namespace com arquivos temporários para pesquisa de isolamento de configuração; a prova não envolve Git nem aprova uma arquitetura de produto.

- Testado fetch local de fixture sob configuração em tmpfs somente para leitura; a alternativa ainda depende de projeto, isolamento, autenticação e validação antes de uso no produto.

- Validados seis cenários SSH/HTTPS sintéticos sob configuração montada em namespace; a prova usa Git diretamente e não libera fetch no IPC.

- Repetidas as provas SSH/HTTPS com diretório Git fixado por descritor após substituição do caminho da fixture; captura inicial segura e integração continuam em pesquisa.

- Testada interrupção de processo com montagem temporária em namespace privado; o ciclo de vida completo do serviço continua pendente.

- Preparada ADR 029 com proposta de configuração fixada para fetch; o desenho requer revisão, aprovação e provas adicionais antes da implementação dependente.

- Proprietário aprovou a direção da ADR 029; implementação dependente aguarda fechamento dos pontos técnicos, e o fetch permanece bloqueado no IPC.

- Testada consulta a configuração Git de fixture sem seguir includes, incluindo detecção de valores duplicados e recusa de sintaxe malformada; a política de captura segura ainda não foi implementada.

- Inventariados limites existentes de operações, Git e sugestão de commit no contrato 009; orçamentos e medições das funções novas permanecem pendentes.

- Pesquisada captura concorrente de arquivo por reflink anônimo: fixture passou no Btrfs e retornou operação não suportada no tmpfs; nenhuma política de fallback foi implementada.

- Combinadas captura reflink, configuração montada e diretório Git fixado em seis testes sintéticos SSH/HTTPS; o serviço permanece bloqueado e os demais portões continuam abertos.

- Identificado efeito parcial de `git switch` ao encontrar `HEAD.lock` em fixture com branches diferentes; essa hipótese de sincronização não foi adotada.

- Acrescentada prova local de verificação transacional de HEAD e refs; seus locks e integração continuam exigindo análise antes de uso no produto.

- A hipótese de sigilo da montagem privada para outros processos da mesma conta falhou em fixture; a investigação continua e nenhuma garantia de confidencialidade foi assumida.

- Preparada ADR 030 para seleção parcial e exercitado patch fixo em índice privado com fixtures de EOL/EOF; a solução continua proposta e não implementada.

- Detalhada matriz técnica proposta para formatos Git, casos de conflito e limites de refs/tags; decisões por incremento continuam pendentes.

- Ampliadas regressões mock de prévia, segredo redigido, janela incorreta, estado obsoleto e cancelamento prévio de sugestão de commit; a matriz durante execução continua pendente.

- Acrescentadas regressões das preferências atuais para cancelar sem gravar, escolher nenhuma ferramenta e falhar ao carregar; a configuração na primeira abertura continua pendente.

- Preparada ADR 033 para configuração inicial de IA, incluindo migração e questão de armazenamento privado antes de abrir workspace; não implementada nem aprovada.

- Preparada ADR 034 de chat contextual com prévia por envio e portão de contenção; nenhum provedor de chat foi implementado ou validado.

- A sugestão de commit agora é invalidada se índice ou regras mudarem durante a geração. A interface preserva edições, mas impede usar sugestão obsoleta até nova geração; rascunhos inteiramente manuais continuam utilizáveis. Regressões mock e desktop com ferramenta simulada passaram.

- Aplicada a redação existente também ao resumo devolvido pela ferramenta de IA; teste com resposta sintética cobre todos os campos da sugestão.

- Inspecionadas versões e ajuda das ferramentas de IA offline; proposta ADR 035 para tratar versões não validadas, sem bloquear nem atualizar as ferramentas nesta rodada.

- Testada fixação de executável sintético por reflink e `memfd` selado; binários reais e compatibilidade não foram validados.

- Investigada alternativa sem cópia integral para memória: reflink anônimo executou fixture, mas descritor somente de leitura não impediu o proprietário de reabrir para escrita.

- Proprietário aprovou as direções das ADRs 031–035; funcionalidades dependentes permanecem sujeitas a seus portões de segurança e testes.

- Preparada ADR 031 de descarte e stash e realizadas provas locais de preservação e colisão de não rastreados; o desenho ainda depende de revisão e aprovação.

- Preparada ADR 032 para histórico de branches locais/remotas e provada topologia de fixtures divergentes sem incluir commit exclusivo de tag; a ampliação não foi implementada.

- ADR 035 aprovada: geração por CLIs de IA bloqueada provisoriamente no backend até validar versão e identidade; status e interface diferenciam executável encontrado de validado. Prévia, texto manual e Git local continuam disponíveis. A regressão desktop de geração simulada fica ignorada até haver fixture validada sem bypass; T026 permanece aberta.

- Ampliada prova local de histórico para refs empacotadas e simbólicas, HEAD destacado e fronteira shallow em fixtures SHA-1/SHA-256; o histórico ampliado segue condicionado aos portões da ADR 032.

- Prova local de stash aplicou por OID capturado após reordenar entradas, preservando ambas; concorrência e remoção segura permanecem sem demonstração.

- Regressão das preferências de IA confirma recusa de armazenamento dentro do projeto e leitura de registro corrompido sem substituição silenciosa. A configuração inicial continua pendente.

- Prova de seleção parcial cobre patch fixo e reversão da última linha, com e sem newline final, preservando índice real e arquivo em fixtures LF/CRLF; a ADR 030 continua aguardando aceite.

- Regressão de preferências também recusa link simbólico no registro, sem alterar o destino da fixture.

- Documentado sucesso parcial de `stash apply --index` com conflito em fixture: a entrada permanece, mas outro arquivo pode ser alterado.

- Ampliada prova local da configuração de fetch: uma URL intermediária durante gravação em etapas pode ser sintaticamente válida; o bloqueio de IPC permanece enquanto a captura e o isolamento não forem validados.

- Serviço de fetch passou a recusar includes locais na primeira leitura, inclusive condicionais inativos, com regressões e seis cenários SSH/HTTPS de loopback. A corrida de configuração persiste e o IPC continua bloqueado.

- Iniciada seleção parcial Git: cálculo limitado de prévia em memória com IDs de alterações, preservando EOL/BOM/EOF em testes. Ainda sem IPC, interface ou mutação do índice; a funcionalidade permanece indisponível.

- Adicionado registro interno de sessões de seleção parcial e confirmação única de prévia, ainda sem acesso por IPC ou alteração de arquivos.

- Reforçada a confirmação do `index.lock` compartilhado: recusa lock substituído ou com hardlink adicional antes da troca. A verificação não elimina corrida posterior por processo que ignore o protocolo Git.

- Comparação Git passou a revalidar o caminho após ler o arquivo e incluir o modo na revisão; a seleção em memória preserva o BOM ao alterar a primeira linha e recusa mudança de BOM.

- A cópia Git para comparação passou a vincular a identidade de `.git` e os digests de HEAD e índice, recusando divergência nesses arquivos privados na verificação. A política de atributos e a seleção parcial no aplicativo continuam pendentes.

- Prova local de stash registrou que remover por OID é recusado pelo Git testado; a remoção segura permanece indisponível.

- Prova isolada preparou blob e índice em cópia descartável SHA-1/SHA-256, preservando o repositório de origem; ainda sem integração ao produto ou dependência nova.

- Serviço Git prepara candidatos internos de seleção a partir de revisões reais, com confirmação bloqueada enquanto atributos e conversões não forem validados; não há IPC ou escrita de índice para seleção parcial.

- Prévia interna de seleção parcial recaptura revisões Git e usa o caminho já vinculado à sessão; pedidos continuam inacessíveis ao IPC e não alteram o índice.

- Validação interna de relatório de atributos Git recusa registros ambíguos ou conversões detectadas; captura completa e autorização de escrita continuam pendentes.
- Candidatos internos de seleção recusam atributos encontrados na árvore de trabalho, índice, HEAD ou `.git/info/attributes`; fontes globais, sistema e concorrência ainda impedem confirmação.
- Candidatos internos de seleção recusam entradas com `assume-unchanged` ou `skip-worktree`; a escrita parcial e os demais formatos de índice seguem pendentes.
- Acrescentada verificação interna de relatórios de entradas do índice preparado; ainda sem integração à mutação e sem validação de flags ou extensões.
- Ampliados testes das preferências de IA para reabertura de ambas as ferramentas, erro de gravação, reinício de processo e acesso concorrente; configuração inicial e prevenção de sobrescrita de escolha obsoleta continuam pendentes.
- Preparados componente isolado de configuração inicial de IA e distinção interna entre ausência e escolha v1, ainda sem integração ao aplicativo ou armazenamento sem workspace.
