## Aceite G05.5 e início do piloto — 2026-12-16

- O proprietário aceitou a resolução visual limitada de conflitos Git no escopo da ADR 013. As limitações restantes estão identificadas na evidência. Iniciado o piloto pessoal do ArP.

## Atalho local arpi — 2026-12-16

- Adicionado `arpi .` para abrir a pasta atual, `arpi caminho` para abrir uma pasta escolhida e um lançador local no menu do Fedora. A confirmação manual do proprietário registrou os arquivos do projeto abertos. Ver [evidência](docs/evidence/002-ide-diaria.md) e [ADR 017](docs/decisions/017-arpi.md).

# Changelog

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
