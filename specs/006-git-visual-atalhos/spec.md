# 006 · Git visual e acesso rápido

**Estado:** proposta para discussão, 21/12/2026. O proprietário pediu comparação com clientes Git e acesso rápido além do botão lateral. A imagem fornecida mostra interface diferente da descrita na 005; origem e binário em uso precisam ser confirmados.

## Objetivo e critérios propostos

Revisar alterações, histórico e branches visualmente e chegar às ações Git com mouse e teclado, preservando os fluxos existentes. A escolha do layout e dos atalhos depende da conversa com o proprietário.

1. Abrir Git por acesso visível e teclado; localizar branch, alterações, histórico e ações frequentes. Em janela estreita, manter acesso e contexto do editor.
2. Distinguir selecionadas, não selecionadas, não rastreadas e conflitos; abrir comparação e voltar à lista. Mostrar claramente estado obsoleto, erros e operações em andamento.
3. Mostrar grafo existente, sua abrangência e paginação; não sugerir cobertura de branches inalcançáveis pelo HEAD ou dados não carregados.
4. Oferecer comandos descobríveis para Git, alterações, histórico, branches, atualização e foco na mensagem. Atalhos de mutação são contextuais e não atuam durante edição de texto, IME, menus ou terminal. Combinações dependem de revisão de conflitos.
5. Preservar confiança, revisão e verificação do índice antes do commit, erros, cancelamento e pull/push. Navegação não executa operações destrutivas.

Stage por linha, descarte, fetch, stash, commits arbitrários, todas as refs e novas permissões não estão automaticamente incluídos. Podem ser considerados em incrementos próprios.

## Decisões em discussão

- Área central ampla, painel lateral ou outra disposição; comportamento em janelas estreitas.
- Locais dos acessos visíveis e ações com atalhos.
- Origem da captura e diferença em relação ao painel 005; conferir binário antes de assumir defeito.
- Necessidade e escopo de ADR após definição do desenho; não se presume aprovação para implementação.
