# Arquivo grande e proteção de fechamento — T018

Data: 2026-12-07. Arquivo descartável `large.txt`, com 8.100.000 bytes e 100.000 linhas.
Digest inicial conferido: `139263b8eff082672cada149d36a43b43f4ee92cce2cf9732ced337e51f73939`.
Resultados brutos em [us1-large.json](us1-large.json).

O proprietário abriu o arquivo, navegou ao final com Ctrl+End, digitou
`ARP_LARGEFILE_CHECK ação Café` e tentou fechar a janela sem salvar. Informou que a janela
permaneceu aberta e o título passou a “Salve o arquivo antes de fechar”. O log Rust registrou
`workspace cleanup failed: Conflict`, esperado para o bloqueio de buffer não salvo.

A inspeção posterior confirmou:

- O arquivo em disco conserva os 8.100.000 bytes originais e o digest inicial.
- O snapshot recuperável tem 8.100.032 bytes de texto: todo o prefixo original conserva o digest
  inicial e o sufixo corresponde exatamente à linha solicitada, com acentos UTF-8.
- Snapshot em modo `0600`, sem sobrescrever a cópia original. A aplicação continuou em execução.

Abertura/navegação/edição e bloqueio de fechamento passaram nessa amostra. Não foi medida
latência ou memória, e esse resultado não representa um benchmark de arquivos grandes.
Após a sequência solicitada de salvar, reabrir, conferir o final e fechar a janela, o proprietário
respondeu “Fechado”. A conferência posterior encontrou 8.100.032 bytes e digest
`1b22d940c7f89b3015340b9b21074b83f7071c151a56b1e8368090874eb2b842`, igual ao snapshot validado.
Os primeiros 8.100.000 bytes continuam com o digest original; somente o sufixo solicitado foi
acrescentado. A recuperação de `large.txt` foi removida após o save. A recuperação anterior de
`conflict-check.txt` permanece preservada, assim como sua versão externa no disco.

O processo da sessão manual encerrou com exit 0 e nenhuma instância ArP desse perfil continuou
ativa. Persistência e fechamento foram conferidos pelos bytes/processo; a reabertura integra
a sequência manual dada como concluída, sem registro automático da navegação final.

Durante esta sessão, GNOME informou fontes `xkb:br` e `xkb:us+intl`; IBus informou engine ativo
`xkb:us:intl:eng`. Os snapshots preservaram os acentos digitados. Essa consulta registra a
configuração observada, sem equivaler a rastreamento de todas as teclas ou teste de IME CJK.

**Rodada concluída e trabalho pausado a pedido do proprietário.** Testes offline e medições
não foram iniciados nesta etapa.
