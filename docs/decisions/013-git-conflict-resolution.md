# ADR 013 — resolução visual limitada de conflitos Git

**Estado: aprovada pelo proprietário em 2026-12-14.** A aprovação autoriza somente o escopo e os testes descritos nesta ADR; ampliações exigem revisão própria.

## Objetivo

Permitir inspecionar e resolver conflitos de conteúdo simples no painel Git, com controle explícito
do usuário e recuperação se o processo falhar durante a atualização do arquivo e do índice. Esta ADR
não amplia o suporte a operações remotas, merge automático, rebase, cherry-pick, reset ou descarte.

## Escopo aprovado

1. A primeira versão cobre um conflito por operação, somente arquivo regular de texto UTF-8 com até
   1 MiB e entradas base/ours/theirs presentes nos estágios 1/2/3. Symlink, gitlink/submódulo,
   conteúdo binário, arquivo ausente, conflito de modo, add/add, delete/modify, rename e caminhos
   não representáveis com segurança são recusados com explicação; não há fallback que resolva
   parcialmente ou marque o conflito como concluído.
2. O backend enumera conflitos com IDs opacos vinculados a janela, workspace e geração de confiança.
   O frontend não envia pathspec, OID, modo, estágio ou comando. O serviço resolve as três versões
   por ID e abre o arquivo do worktree por caminho relativo validado e handle do workspace.
3. A UI mostra base, ours (conteúdo atual/local) e theirs (conteúdo entrante) lado a lado e uma área
   editável para o resultado completo. A resolução automática de marcadores e a aplicação de
   mudanças parciais ficam fora do primeiro incremento. A prévia informa arquivo, tamanho e estado
   do conflito antes da confirmação explícita.
4. Ao confirmar, o backend adquire o lock do repositório e revalida confiança, HEAD, entrada exata
   de índice não mesclado (estágios/modos/OIDs), presença e fingerprint do arquivo. Uma única
   operação pode substituir somente o caminho em questão e converter suas entradas em uma entrada
   stage 0. Qualquer divergência invalida a confirmação sem escrever.
5. A escrita deve ser atômica no mesmo filesystem, preservar permissões permitidas e rejeitar
   symlink/parent traversal. O índice deve ser atualizado sem executar hooks nem filtros/config
   arbitrários do repositório. Uma transação precisa recuperar arquivo e índice após erro ou
   encerramento abrupto antes de comunicar sucesso; não repetir mutações automaticamente.
6. Antes da escrita, registrar journal recuperável em diretório privado da aplicação com permissão
   0700 e arquivo 0600, contendo identidade da raiz e bytes anteriores necessários para restaurar
   o arquivo e o índice. Apagar o journal após confirmar ambos os estados. No próximo início, detectar
   journal incompleto e exigir recuperação explícita; nunca sobrescrever silenciosamente conteúdo
   que divergiu do journal. O journal pode conter conteúdo sensível do projeto e permanece em disco
   até recuperação ou limpeza confirmada.
7. Toda prévia é de uso único e expira em até 10 minutos. Fechar painel, trocar/fechar workspace,
   revogar confiança, alterar HEAD/índice/arquivo ou iniciar outra operação Git invalida a prévia.
   Após sucesso, atualizar status/diff e invalidar sessões de branches/histórico.

## Critérios de validação

- Testes de serviço e IPC para autorização por janela/workspace, revogação concorrente, IDs
  arbitrários, sessão expirada, mudanças concorrentes de HEAD/índice/arquivo e limite de tamanho.
- Testes SHA-1 e SHA-256; confirmações de que bytes fora do arquivo selecionado e entradas de índice
  não relacionadas permanecem idênticos.
- Injeção de falhas antes/depois de cada etapa de journal, escrita, atualização do índice, fsync,
  remoção do journal e cancelamento; recuperar em nova inicialização sem perda nem aplicação dupla.
- Testes negativos para symlink, parent traversal, binário/UTF-8 inválido, cada tipo de conflito
  excluído, worktree alterado e journal divergente; recusa deve preservar os dados.
- Smoke Fedora em fixture descartável para visualizar estágios, editar resultado, cancelar sem
  mudanças, resolver um conflito suportado, confirmar estado limpo e recuperar journal interrompido.
- Atualizar contrato tipado, módulo Git, tarefas, evidências e changelog. Nenhum projeto do usuário
  pode ser usado como fixture.

## Decisão do proprietário

Em 2026-12-14, o proprietário aprovou o escopo restrito a conflitos simples de texto e a
persistência temporária de cópias do arquivo e do índice em dados privados da aplicação para
recuperar falha abrupta. Isso duplica conteúdo possivelmente sensível em disco até a
limpeza/recuperação. A implementação mantém o journal privado até recuperação ou limpeza
confirmada. Os critérios de validação que continuam pendentes estão listados na
[evidência G05.5](../poc/evidence/git-conflict-resolution.md).

## Alternativas

- Apenas visualizar estágios é seguro, mas não entrega resolução.
- Atualizar arquivo e índice sem journal permite falha parcial em encerramento abrupto.
- Stash, checkout forçado, execução de hooks/filtros ou comandos genéricos aumentariam o escopo e
  não fazem parte desta decisão.
