# ADR 010 — Isolamento da leitura para comparação Git

**Estado: aprovada pelo proprietário em 2026-12-09; implementada, com aceite ampliado parcial.**

A comparação passou no desktop Fedora de referência. Os limites efetivos, resultados e testes
ainda não executados estão em [git-isolation.md](../poc/evidence/git-isolation.md) e nas tarefas
I01–I07. Essa validação não equivale ao aceite final da PoC.

O proprietário autorizou a implementação com agentes. A aprovação do desenho não constitui
evidência de isolamento implementado, aprovação dos testes ou aceite final da PoC.

## Contexto e problema

A ADR 009 aprovou o diff visual por arquivo dentro de um workspace confiável, mas a leitura de
blobs por Git CLI pode seguir `objects/info/alternates`, symlinks ou configurações do repositório
para fora da raiz. Fixar a raiz por descritor e validar os OIDs não restringe os caminhos que o
próprio Git abre. Uma checagem prévia de `.git` também não impede sua substituição entre a
checagem e o uso. O workspace pode mudar por outros processos, mesmo com o lock interno do ArP.

Para comparar HEAD, índice e disco, o produto precisa ler o arquivo selecionado, o índice, refs,
árvores, commits e objetos necessários do repositório. **Não precisa** de credenciais, rede,
remotos, hooks, filtros, textconv, helpers configuráveis, configuração global ou de inclusão de
arquivos externos. O executável Git dinâmico, por outro lado, precisa ler o carregador e as
bibliotecas de sistema para iniciar. O índice e o banco de objetos podem conter código e dados
não confiáveis. A confiança concedida ao workspace não deve ser confundida com autorização para
exibir o conteúdo de outros projetos.

## Proposta

Aplicar este desenho somente ao novo `FileComparison` da ADR 009; as demais operações Git e o
terminal não passam automaticamente a ser isolados. A implementação deve falhar com erro
estruturado e sem resposta parcial sempre que não conseguir estabelecer as condições abaixo.

1. No Rust, validar a janela, a confiança, o caminho literal e o escopo; fixar a raiz e a
   identidade do diretório `.git` por descritores. Recusar `.git` como arquivo de worktree,
   symlinks e montagens cruzadas. Usar `openat2` e descritores fixados para abrir arquivos
   regulares do repositório, sem seguir nomes novamente após a validação. O arquivo em disco
   selecionado segue o mesmo processo, com limite e revisão de conteúdo.
2. Criar diretório temporário privado de modo `0700`, fora do workspace, para um repositório
   de leitura descartável. Construir uma cópia isolada dos metadados e objetos necessários com
   leituras por descritor seguro e criação de arquivos novos, sem hardlinks e sem copiar hooks,
   configuração de inclusão, `objects/info/alternates` ou refs de substituição. Detectar e
   rejeitar alternates, symlinks, entradas especiais, objetos compartilhados externos e
   formatos não suportados; **não** ignorar silenciosamente qualquer componente necessário.
   Inicialmente recusar explicitamente split index, reftable e extensões ainda não verificadas.
   A configuração gerada deve conter apenas os campos necessários ao formato suportado, como
   `extensions.objectFormat` para SHA-256, e nunca interpretar configurações escolhidas pelo
   repositório. A estratégia concreta de identificação dos metadados necessários e de detecção
   de formatos deve ser documentada antes de considerar o incremento concluído.
3. Fixar limites configurados de bytes, número de arquivos, tempo, uso de descritores e espaço
   temporário durante a cópia e execução, inferiores aos orçamentos existentes. Rejeitar com
   motivo explícito quando excedidos; não truncar. A implementação deve definir e documentar
   esses valores e verificar espaço disponível sem pressupor que a verificação reserva espaço.
   Limpar a cópia ao concluir, cancelar ou falhar; falha de limpeza é erro explícito. Morte
   abrupta exige mecanismo verificável de limpeza posterior de diretórios pertencentes ao ArP,
   sem apagar caminhos arbitrários ou dados de outras sessões.
4. Executar somente comandos Git estruturados de leitura sobre a cópia privada, com argumento
   literal, ambiente limpo, `GIT_NO_REPLACE_OBJECTS=1`, configuração global/sistema isolada e
   sem rede ou execução de helpers/hooks por configuração. Não usar `HEAD:<caminho>` construído
   a partir da entrada. Comparar o nome retornado exatamente, verificar modo e estágio e validar
   OIDs de 40 ou 64 caracteres conforme o formato do repositório. Tratar `intent-to-add`, ausência
   e arquivo vazio separadamente; recusar estados que o primeiro incremento não sabe representar.
5. No Linux, executar a CLI em processo auxiliar interno com Landlock e `no_new_privs` antes de
   executar Git. Regras de leitura devem permitir o repositório temporário e, se uma consulta
   precisar mesmo do worktree, a raiz fixada; permitir **somente** os arquivos de runtime Git
   identificados e necessários para iniciar no Fedora de referência. Conceder execução ao Git e
   ao carregador apenas quando necessária, sem liberar execução de diretórios inteiros. Negar
   escrita por Git, pois a comparação é de leitura. O auxiliar recebe apenas descritores e
   argumentos internos estritamente necessários; fechar outros descritores herdados. A seleção
   não é controlada pelo frontend como comando ou lista arbitrária de caminhos.
6. Conferir antes e depois identidades e revisões relevantes de HEAD, índice e arquivo em disco,
   incluindo detecção de trocas durante a cópia. Se mudarem ou não for possível verificar,
   descartar a resposta como desatualizada. Isso detecta as corridas observáveis previstas e não
   constitui snapshot atômico contra um escritor externo que altera e restaura conteúdo entre
   verificações. Preservar cancelamento, prazo, coleta dos filhos, limite de 1 MiB do envelope
   IPC, distinção ausente/vazio e erros da ADR 009.

## Limites do isolamento

Landlock controla os direitos de acesso ao filesystem que forem incluídos na ruleset e suportados
pelo ABI do kernel. A implementação deve verificar versão/recursos e falhar fechada quando não
conseguir aplicar todas as regras necessárias; não continuar sem isolamento. Permitir leitura
de diretórios inteiros de sistema ampliaria muito a superfície. Mesmo com arquivos de runtime
específicos, Git pode ler esses arquivos permitidos: **Landlock sozinho não garante que só a
árvore do workspace seja legível**. A cópia privada sanitizada e comandos restritos reduzem as
rotas de acesso por metadados; sua suficiência deve ser comprovada pelas regressões e revisão.

Landlock aplicado apenas ao filesystem não é bloqueio de rede nem revoga descritores já abertos.
Conexões, sockets Unix, descritores herdados e comportamento de subprocessos precisam de
controle separado. A implementação não pode afirmar contenção de rede, memória ou syscalls
sem um mecanismo e testes correspondentes. O ambiente é Fedora/Linux; outros sistemas e kernels
sem suporte devem receber erro visível. A proteção também não é defesa completa contra falhas do
kernel ou um Git comprometido com acesso aos arquivos de runtime permitidos.

Um hardlink regular dentro do workspace pode compartilhar inode com um arquivo também nomeado
fora dele; não há identificação geral e confiável da origem de todos os hardlinks. A leitura de
um inode já exposto por nome regular autorizado no workspace é aceita como acesso ao workspace;
essa decisão não autoriza seguir um caminho externo. Repositórios cujos dados reais estejam fora
da raiz, inclusive Git worktrees e alternates, não serão suportados neste incremento.

## Custo e alternativas

A cópia completa do banco de objetos pode ser muito grande. Para este primeiro incremento, uma
implementação simples pode copiar somente uma representação integral limitada de `.git`,
rejeitando explicitamente repositórios que ultrapassem os limites. Isso tem custo de I/O, espaço
temporário e latência por comparação e pode inviabilizar projetos reais; medir em fixtures de
tamanhos declarados antes da aceitação. Não recorrer ao repositório original quando o limite for
excedido. Uma cópia seletiva requer descobrir o fechamento de objetos sem primeiro executar Git
com acesso externo e exige nova análise de formatos e corridas.

Somente Landlock com acesso a `/usr` não satisfaz o objetivo, pois caminhos em metadados podem
chegar a arquivos de sistema permitidos. Validar `alternates` uma vez também não previne trocas
concorrentes. Uma biblioteca Git em Rust evitaria parte do processo auxiliar, mas aumenta a
superfície de dependências e precisa de revisão equivalente de symlinks, formatos, limites e
compatibilidade SHA-256; não é assumida como solução segura por padrão. Namespaces/montagens
isoladas ou sandbox externo podem ser alternativas, sujeitos a permissões, dependências e outra
ADR. Não ampliar a permissão do frontend nem expor Git ou shell genérico para resolver o problema.

## Regressões e aceite

- Usar repositórios descartáveis para HEAD/índice/disco, arquivos novos e removidos, arquivo
  vazio, `intent-to-add`, nomes com espaços, `:` e newline, SHA-1 e SHA-256 quando disponível;
  confirmar integridade de índice e workspace e a distinção entre ausente e vazio.
- Preparar sentinelas fora do workspace e testar symlinks em `.git`, objetos, refs e worktree,
  alternates absolutos e relativos, includes, `refs/replace`, hardlinks, montagens cruzadas e
  troca concorrente de `.git` e do arquivo. Nenhum conteúdo de sentinela deve chegar à resposta.
- Testar formatos recusados, objeto/índice corrompido, arquivos grandes, muitos objetos,
  timeout, cancelamento durante cópia e Git, disco cheio, limpeza falha e encerramento abrupto;
  verificar ausência de processos e dados temporários de demonstração após recuperação.
- Verificar Landlock indisponível, ABI insuficiente e tentativa de ler arquivo não permitido,
  gravar e executar helper; validar também o tratamento dos arquivos de runtime realmente
  permitidos. O teste deve demonstrar o limite da regra, sem descrever permissão para bibliotecas
  como restrição absoluta à raiz do workspace.
- Medir tempo e bytes copiados em pelo menos uma fixture pequena e uma grande com limites
  declarados; registrar PSS/RSS do auxiliar quando acessível. Documentar os resultados e o custo
  antes de recomendar uso em projetos grandes. Revisar e testar eventual comportamento de status
  e rename sem permitir acesso fora das árvores autorizadas.
- Executar teste desktop com staged e unstaged, cancelamento, fechamento e revogação de confiança;
  manter resultados, limitações e falhas visíveis em `docs/poc/evidence/` e changelog.

## Decisão

O proprietário aprovou a cópia privada limitada e o auxiliar Linux com Landlock em 2026-12-09.
Os limites concretos, formatos aceitos e arquivos de runtime permitidos devem acompanhar a
implementação e suas evidências. A cópia verifica o checksum do índice com SHA-1 collision-aware
para repositórios SHA-1 e SHA-256 para repositórios SHA-256; checksum ausente, divergente ou
colisão detectada recusa o snapshot. Isso valida integridade do formato do índice, não autentica
nem prova confiança no repositório. I03/I05 foram concluídas com regressões Fedora em 2026-12-11;
I07 e G02 foram aceitas no escopo documentado em 2026-12-14, incluindo RSS/PSS amostrados do PID
exato do helper. A medição não é high-water mark do kernel nem prova de isolamento universal. O
aceite da PoC e a publicação continuam dependendo de decisão própria.
