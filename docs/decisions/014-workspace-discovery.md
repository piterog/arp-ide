# ADR 014 — árvore e busca por nome no projeto

**Aprovada pelo proprietário em 15/12/2026 · D1**

O editor precisa abrir arquivos sem exigir digitação de caminhos. A PoC tem leitura por
revisão e pesquisa textual, mas nenhuma delas enumera os filhos de uma pasta vazia.

## Decisão

Permitir duas consultas locais de nomes, inclusive antes de confiar na execução de ferramentas,
apenas para a janela dona da pasta já selecionada. Sem leitura de conteúdo por esses comandos.

- `workspace_list_children` lista um nível por expansão. Pasta ausente representa a raiz.
  Até 1.000 entradas por pedido, resposta até 1 MiB e prazo cooperativo de 5 segundos.
  Mostrar quando houver corte. Não seguir links, cruzar montagens ou listar .git.
- `workspace_find_files` busca nomes sob demanda pelo mecanismo local de descoberta já
  usado na busca, com ignores locais, consulta até 256 bytes, até 200 resultados, saída de
  descoberta até 4 MiB, resposta até 1 MiB, cancelamento e prazo de 10 segundos.

Usar a raiz fixada por descritor, caminhos relativos UTF-8, validação no Rust, autorização
por janela e trabalho fora da thread da UI. Revalidar ao abrir. Sem acesso genérico ao
filesystem, comandos arbitrários, gravação, telemetria ou rede. Restringir ACL aos comandos.

## Alternativas, riscos e evidência

O caminho manual e a busca textual continuam disponíveis. Indexação completa na abertura
aumentaria custo e exigiria invalidação. Nomes visíveis podem revelar metadados privados
do projeto. A árvore pode ficar incompleta em pastas grandes e exige atualização após mudanças.
Validar em demonstração com pasta vazia, link externo, janela indevida e limite alcançado.
Referências em [segurança](../SECURITY.md) e [editor](../modules/EDITOR-WORKSPACE.md).
