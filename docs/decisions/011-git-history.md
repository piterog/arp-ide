# ADR 011 — Histórico paginado e grafo de commits Git

**Estado: aprovada e implementada em 2026-12-09; validação Fedora concluída; RSS/PSS amostrados em 2026-12-14, com resolução exploratória documentada.**

## Contexto

G04 planeja histórico paginado e grafo de commits somente leitura. O serviço atual expõe status,
diff, comparação por arquivo e mutações Git por `git_start`, mas não consulta histórico. A consulta
de comparação usa cópia privada limitada e executor Linux Landlock/seccomp aprovados para aquele
caso nas ADRs 009/010. Essa aprovação não se estende automaticamente a novos comandos Git.

Um histórico pode conter milhares de commits e dados arbitrários em autor e mensagem. A WebView
não deve poder escolher refs, OIDs, flags Git ou comandos. Paginação precisa permanecer estável
enquanto o HEAD usado para a consulta não mudar, e cancelar/fechar a visualização deve encerrar
qualquer processo auxiliar e descartar respostas antigas.

## Proposta para aprovação

1. Acrescentar ao contrato tipado do `git_start` uma solicitação `History` para carregar a primeira
   página ou continuar usando um cursor emitido pelo backend, e `HistoryDismiss` para descartar
   esse cursor sem iniciar Git ao fechar o painel. A resposta traz OID do HEAD fixado, commits da
   página, cursor seguinte opcional e indicação explícita de limite/fronteira. A WebView não envia
   ref, caminho, OID de commit, argumento Git ou tamanho arbitrário de página.
2. A primeira entrega percorre apenas commits alcançáveis pelo HEAD atual, incluindo todos os pais
   de merges. Não percorre `--all`, branches não mescladas, tags ou refs remotas e não consulta a
   rede. Um HEAD destacado é permitido; repositório sem commit inicial retorna histórico vazio.
   Limites rasos são apresentados como fronteira incompleta, não como raiz normal do grafo.
3. O Rust emite cursor opaco ligado à janela, workspace, OID do HEAD e posição de paginação; ele
   expira após 10 minutos e é inválido depois de revogação de confiança, troca/fechamento do
   workspace, atualização do histórico ou mudança de HEAD. Não aceitar cursor criado em outra
   janela/workspace. Manter no máximo uma sessão de histórico ativa por workspace e 16 no
   processo; nova consulta substitui a sessão anterior e uma varredura remove sessões expiradas.
   Não reter a cópia Git privada entre páginas: cada página cria, verifica e remove sua própria
   cópia. Cursor inválido/expirado retorna erro estruturado de atualização, sem tentar continuar
   a partir de dado fornecido pelo chamador.
4. Cada página contém no máximo 50 commits; no máximo 10.000 posições podem ser percorridas numa
   sessão. A saída de cada auxiliar tem teto de 4 MiB; o envelope IPC serializado continua limitado
   a 1 MiB. Preservar prazo total de operação
   de 60 s, timeout de 8 s por auxiliar, teto de cópia de 32 MiB e 4.096 componentes; repositórios
   que excedam limites falham visivelmente sem fallback à leitura direta do `.git` original.
   Limitar cada objeto commit lido a 64 KiB, nome do autor a 1 KiB, assunto a 8 KiB e pais a 64
   por nó; exceder qualquer valor falha a página inteira.
5. Cada nó retorna OID completo, lista de OIDs pais, nome de autor, timestamp Unix de autoria e
   assunto de uma linha. Não retorna corpo completo, e-mail, patch, diff, caminhos ou decoração de
   refs nesta entrega. O grafo visual usa esses OIDs/pais para ligar nós; referências que saem da
   página mostram continuação, e pais ausentes por shallow são marcados como fronteira incompleta.
   A lista permanece utilizável por teclado e leitor de tela, independentemente do desenho SVG.
6. Adicionar consultas fechadas ao auxiliar aprovado em ADR 010 e executar apenas sobre a cópia
   privada validada. Consultas recebem somente opções constantes e valores internos validados;
   não expõem uma expressão de revisão escolhida pela WebView. Para `cat-file --batch`, stdin do
   auxiliar recebe apenas OIDs completos validados produzidos pela consulta de topologia, no máximo
   50 por página, com total de entrada limitado antes de spawn. Landlock, seccomp, ambiente limpo,
   `no_new_privs`, limites de recursos, cancelamento e falha fechada são reutilizados e exercitados
   para histórico. A inclusão explícita de `History` amplia o escopo aprovado da ADR 010 somente
   para esta leitura.
7. Fazer parsing binário com framing inequívoco e limites antes de alocar ou desserializar campos;
   usar a saída length-prefixed do `cat-file --batch` alimentada somente por OIDs internos já
   validados, e interpretar os headers do objeto commit de forma estrita. Não depender somente de
   `%s`/separadores textuais. Autor ou assunto fora de UTF-8, headers malformados, NUL/control
   inesperados e metadados excedidos invalidam a página com erro estruturado; nunca cortar
   silenciosamente nem tratar conteúdo de commit como instrução. A UI exibe o texto como dado
   escapado.
8. Fechamento, atualização, troca de workspace ou revogação de confiança cancelam a operação,
   invalidam cursor e geração da UI e impedem que uma resposta atrasada apareça. Rechecagem de
   confiança ocorre após espera/execução e antes da resposta IPC, incluindo a nova variante
   somente leitura de `git_start`.

## Testes e aceite

- Fixtures descartáveis: sem commits, HEAD destacado, cadeia linear, merge com múltiplos pais,
  vários commits numa página e ao menos duas páginas. Verificar ordenação topológica, OIDs únicos,
  arestas de merge, ausência de duplicação/perda e cursor final. Incluir shallow e marcar sua
  fronteira corretamente; SHA-1/SHA-256 e objetos soltos/empacotados quando disponíveis.
- Confirmar que branches/tags não alcançáveis por HEAD não aparecem e que a WebView não consegue
  selecionar refs, commits, opções ou comandos. Cursor adulterado, expirado, reutilizado em outra
  janela/workspace, HEAD alterado e workspace não confiável falham explicitamente.
- Commits com UTF-8 inválido, NUL, controles, assunto/autor excessivos, datas extremas, objeto
  corrompido e pais em excesso não podem romper framing, exceder memória ou retornar página
  parcial silenciosa.
- Exercitar cópia excedida, timeout, limite de saída, cancelamento na fila/cópia/Git, limpeza
  falha, revogação, mudança de HEAD e ausência de processos/diretórios residuais. Sentinelas
  externas e metadados maliciosos não podem ser lidos nem chegar ao resultado.
- Desktop Fedora com fixture: carregar primeira página e próxima página, mostrar ligações de merge
  e fronteiras, cancelar/atualizar, fechar workspace e revogar confiança. Confirmar descarte de
  respostas atrasadas e operação só de leitura.
- Atualizar contratos IPC, módulo Git, tarefas, evidência e changelog; medir bytes de snapshot,
  duração e RSS/PSS acessível em fixtures pequena e grande. O resultado não implica desempenho
  aceitável em repositórios acima dos limites documentados.

## Alternativas e consequências

`git log --all` exibiria branches e tags não mescladas, mas amplia o escopo de refs e a quantidade
de dados retornados. A primeira entrega restrita ao HEAD oferece o histórico da linha atual,
incluindo os pais de merges, sem escolha de revisão pela WebView; branches adicionais podem ser
avaliadas depois com contrato e autorização próprios.

Um offset enviado diretamente pelo frontend é simples, mas deixa formato e validade do cursor a
cargo do chamador. Cursor opaco com estado backend permite vinculá-lo a janela/workspace e
invalidá-lo com segurança, ao custo de manter estado temporário limitado e implementar expiração
e limpeza.

Texto `git log --pretty` com separadores não oferece framing suficiente para metadados hostis.
Framing binário com comprimento é mais trabalhoso, mas permite impor limites e distinguir com
segurança cada campo. Reusar o executor isolado e a cópia privada mantém um único caminho de
segurança, porém repete cópia e pode tornar a navegação lenta; limites excedidos resultam em erro,
nunca fallback inseguro.

## Decisão

O proprietário aprovou esta proposta em 2026-12-09. A autorização cobre apenas leitura paginada do
HEAD e seus ancestrais por meio do snapshot isolado; não cobre branches, tags, refs arbitrárias,
mutações, rede ou resolução de conflitos. A implementação e a validação Fedora desta entrega estão
em [evidência](../poc/evidence/git-history.md); RSS/PSS foi amostrado em fixture dentro dos
limites, enquanto repositórios acima dos limites continuam sem validação de desempenho.
