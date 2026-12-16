# ADR 004 — Recuperação local de buffers não salvos

**Status**: Aprovada pelo proprietário na conversa de 2026-12-02.
**Data**: 2026-12-02

## Contexto

T017 precisa recuperar um buffer após encerramento inesperado, comparar sua revisão base com o
arquivo atual e nunca gravar a recuperação automaticamente. A ADR 003 aprovou somente leitura e
salvamento; ela exclui persistência de recuperação e permissões adicionais. Recuperar conteúdo
exige armazenar uma cópia local não salva, que pode conter dados sensíveis.

## Decisão aprovada

- Guardar snapshots exclusivamente no diretório de estado local da aplicação, fora do workspace,
  com diretório modo `0700` e arquivos modo `0600` no Fedora. Conteúdo fica em texto claro dentro
  da conta local; não há criptografia nem envio externo. Nenhum caminho absoluto é gravado; o nome
  do snapshot usa hashes de identidade do workspace e caminho relativo.
- Vincular snapshots ao diretório autorizado e caminho relativo. Armazenar texto, digest da revisão
  base, encoding, EOL e timestamp. Atualizar por temporário exclusivo e rename atômico após debounce
  de 1 s; manter no máximo um snapshot por arquivo. Limites: 16 MiB por buffer e 64 MiB total.
  Ultrapassar limite ou falhar a persistência aparece como erro explícito; não truncar nem descartar
  outro snapshot silenciosamente.
- Adicionar comandos tipados `file_recovery_read`, `file_recovery_write` e `file_recovery_clear`,
  vinculados à janela e workspace autorizados. `read` devolve uma sugestão, nunca aplica o conteúdo.
  A UI oferece recuperar ou descartar. Se o digest atual difere do digest base, preservar ambos e
  apresentar conflito; nunca salvar sem revisão explícita e nova verificação.
- Limpar snapshot somente depois de salvar com sucesso ou de descarte explícito. EOL misto e
  encodings não suportados continuam somente leitura e não recebem snapshots editáveis. Não
  filtrar arquivos por nome na primeira entrega: a cópia é local, texto claro e com permissões
  restritas, incluindo arquivos que possam conter segredos.

## Alternativas consideradas

- Salvar recuperação dentro do workspace: mistura dado de runtime com fonte, pode ser versionada
  e fica exposta a ferramentas do projeto.
- Persistir apenas no frontend/localStorage: escopo e permissões opacos e sem garantia para buffers
  grandes; caminhos e conteúdo ficam fora do controle do serviço Rust.
- Criptografar com chave do cofre do SO: aumenta dependências e falha quando o cofre está
  indisponível; requer outra decisão de chave e política de recuperação.
- Descartar snapshots antigos automaticamente para cumprir limite: risco de perda silenciosa.

## Consequências

- T017 altera ACL/IPC para os três comandos de recuperação e acrescenta testes de escrita,
  restauração após reabrir workspace, conflito de revisão, descarte, limites e modos de arquivo.
- Conteúdo salvo para recuperação permanece acessível a processos executados pela mesma conta
  local. Modo `0600`/`0700` restringe outras contas do computador, mas não substitui criptografia.
- A recomendação presume recuperação mesmo para arquivos como `.env` e chaves se o usuário abrir
  e editar esses arquivos. Esse risco precisa ser aceito pelo proprietário para seguir.

## Aprovação

O proprietário respondeu “ok aprovado” em 2026-12-02. A aprovação cobre persistência local em
texto claro com os modos e limites acima e os três comandos de recuperação; não autoriza
sincronização, backup remoto, criptografia improvisada ou descarte automático.
