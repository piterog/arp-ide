# ADR 003 — Revisões e salvamento seguro de arquivos do workspace

**Status**: Aprovada pelo proprietário ao orientar “continue” após a proposta.
**Data**: 2026-12-02

## Contexto

T015/T017 precisam ler e salvar arquivos de demonstração sem expor caminhos absolutos, preservar
os bytes suportados e detectar edições externas. O T006 já mantém descritor da raiz e abre arquivos
relativos com `openat2`; a PoC ainda não possui comandos IPC de arquivo. A mudança altera ACL,
contratos IPC e integridade de dados, portanto requer decisão explícita antes da implementação.

## Decisão proposta

- Implementar `file_read` e `file_save` como comandos Rust tipados, vinculados ao label real da
  janela e ao workspace dessa janela. Entradas usam somente caminho relativo validado; respostas
  e erros nunca incluem a raiz absoluta. Não habilitar permissões de filesystem, shell ou diálogo
  no frontend.
- Limitar arquivos editáveis a 16 MiB e ler cada arquivo por descritor seguro. Calcular SHA-256
  dos bytes lidos e devolver `FileRevision` com caminho relativo, digest, encoding e tipo de EOL.
  O salvamento exige o digest esperado e tamanho de entrada dentro do mesmo limite. Essas duas
  operações são payloads tipados limitados a 16 MiB; o limite IPC de 1 MiB continua valendo para
  mensagens de controle e comandos não relacionados a arquivos.
- Declarar `sha2 = 0.11.3` como dependência direta para o digest. A versão já está no lockfile
  como dependência transitiva do conjunto atual; fixar a versão direta e atualizar Cargo.lock.
- Na primeira entrega, aceitar UTF-8 com ou sem BOM e preservar o BOM. Encoding não suportado é
  somente leitura com `UNSUPPORTED_ENCODING`. Arquivos de EOL uniforme (LF, CRLF ou CR) mantêm
  esse padrão. Arquivo com EOL misto é somente leitura explícita na primeira entrega até existir
  um algoritmo e contrato testável para preservar o mapa de separadores; não normalizá-lo e salvar
  silenciosamente. A fixture mista continua como caso negativo.
- Antes de substituir, reabrir o caminho relativo com as regras de T006 e comparar SHA-256 com a
  revisão apresentada pelo editor. Divergência retorna `CONFLICT` sem alterar o disco. Escrever
  em temporário exclusivo no mesmo diretório, preservar modo Unix do arquivo existente, sincronizar
  os bytes e substituir atomicamente por operações ancoradas no descritor do diretório. Remover o
  temporário em falhas. A verificação é otimista: uma escrita externa concorrente no intervalo
  entre a última comparação e o rename não pode ser bloqueada por este protocolo; registrar esse
  limite e exercitar conflitos detectáveis sem afirmar CAS do sistema de arquivos.
- Acrescentar apenas as permissões IPC dos dois comandos às capabilities `main` e `workspace-*`,
  sem wildcard de comandos e sem permissão genérica de filesystem.

## Alternativas consideradas

- Expor o caminho ao frontend ou habilitar APIs de filesystem: aumenta privilégio e duplica a
  validação do Rust.
- Salvar diretamente no arquivo: pode deixar conteúdo parcial se o processo falhar.
- Converter encoding ou normalizar EOL automaticamente: pode destruir bytes e formato.
- Aceitar EOL misto sem guardar/reconstruir seus separadores: torna o round-trip ambíguo.

## Consequências

- T014/T015/T017 testarão bytes, BOM, EOL uniforme, arquivo somente leitura, revisão obsoleta,
  arquivo ausente, limites e cancelamento sem usar projetos profissionais.
- A UI deve mostrar arquivos de encoding/EOL ainda não suportados como somente leitura e manter
  o buffer em conflito. O caminho absoluto permanece no backend.
- T013 já fornece casos de EOL misto, conflito, recuperação e permissões; o EOL misto será uma
  rejeição explícita até decisão posterior, não uma conversão implícita.

## Aprovação

O proprietário respondeu “continue” em 2026-12-02 após receber a proposta. A aprovação cobre
somente `file_read`/`file_save`, `sha2 = 0.11.3` e as regras acima; não autoriza explorador de
arquivos completo, operações de mover/excluir, gravação em lote, recuperação persistente ou
permissões genéricas.
