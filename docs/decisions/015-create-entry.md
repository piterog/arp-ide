# ADR 015 — criação exclusiva de arquivo vazio e pasta

**Aprovada pelo proprietário em 15/12/2026 · D2**

## Uso e decisão

Permitir criar uma única entrada por ação explícita no explorador de um projeto confiável.
O comando restrito `workspace_create_entry` recebe workspaceId, pasta relativa opcional,
nome simples UTF-8 de até 255 bytes e tipo arquivo ou diretório. A janela precisa ser dona
do workspace. O Rust resolve o pai por descritor abaixo da raiz, sem links ou cruzamento
de montagem, recusa .git, nomes especiais, controles e separadores. Usar criação exclusiva
sem substituir destinos, modo inicial 0600 para arquivo e 0700 para pasta. Não executar
comandos, copiar, remover, mover nem criar pais recursivamente.

## Consequências e alternativa

A operação altera o disco, pode coincidir com alterações externas e requer atualização da
árvore. Não repetir automaticamente em caso de falha. A alternativa atual é criação fora
do explorador. A leitura e a escrita por revisão permanecem separadas. Conferir criação
em demonstração, colisão, pasta externa, janela incorreta e confiança revogada.
Ver [segurança](../SECURITY.md) e [contrato](../../specs/002-ide-diaria/contracts/integracao.md).
