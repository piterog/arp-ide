# Contrato proposto · interface Git

Material de discussão, sem autorização de implementação.

- Acesso visível e teclado levam à visão Git; nomes, locais e combinações serão escolhidos com o proprietário.
- A navegação oferece alterações, histórico, branches, comparação e mensagem de commit conforme as capacidades existentes; retorno preserva contexto válido.
- Comandos mostram nome acessível, dica e motivo quando indisponíveis. Respeitar foco, IME, menus, diálogos, editor e terminal; teclas simples só atuam em contexto explícito sem campo de texto ativo.
- Histórico informa que cobre ancestrais do HEAD e é paginado. Não sugerir que refs ou páginas não carregadas foram consultadas.
- Sem confiança, não executar Git. Estado obsoleto não habilita stage; commit mantém revisão e revalidação existentes. Confirmações e erros continuam obrigatórios.
- Revogação, troca de workspace e fechamento invalidam respostas e foco obsoletos. Operações em andamento preservam cancelamento e resultado real.
