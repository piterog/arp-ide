# Acordo entre frentes

Proposta para a implementação futura. O coordenador publica os tipos em `src/shared/contracts/workbench.ts` antes de distribuir tarefas. Reutilizar `Workspace`, `WorkspaceId`, `FileRevision`, `SearchMatch` e erros existentes. Cada produtor entrega dados ao coordenador, sem importar componentes de outra frente.

## Fronteiras Vue

| Origem | Interface proposta | Destino |
| --- | --- | --- |
| Estrutura da janela | WorkbenchLayout com espaços nomeados para projeto, editor, busca, terminal, Git, IA e status. Recebe painel visível e emite pedido de alteração. | App.vue mantém workspace e confiança, compõe os painéis e controla foco. |
| Árvore, busca, Git, definição e referências | OpenTarget com workspaceId, path, line e column opcionais para a posição, origem e pedido de foco. Linha e coluna do editor começam em 1. | EditorWorkspace abre ou ativa por chave, posiciona e devolve sucesso ou erro visível. |
| Editor | Recebe workspace e suspensão. Expõe abrir, salvar ativo, focar, comparar, voltar e obter posição conforme cada entrega. Emite activeChanged e dirtyChanged agregado. | App.vue serializa workspace_mark_dirty e coordena fechamento nativo. |
| Árvore | Solicita comparação com dois caminhos do mesmo workspace. | FileComparison usa conteúdo do disco e indica buffers pendentes. |
| Terminal e Git | Eventos de foco e abertura, estado de operação e atualização do status após mutações. | Comandos passam pelo mesmo handler que o botão e respeitam contexto, operação em curso e confiança. |

Converter linha da busca a partir de 1 e offsets de bytes UTF-8 para coluna UTF-16 quando disponível. LSP usa posição desde 0 e encoding negociado. Só navegar a URIs mapeadas pelo backend para o workspace. Invalidar saltos tardios ao fechar, trocar workspace ou revogar a autorização aplicável.

IDs iniciais propostos — `editor.save`, `editor.back`, `files.quickOpen`, `search.workspace`, `php.definition`, `php.references`, `terminal.toggle`, `git.openCommit`. Usar as teclas propostas em [UI-UX](../../../docs/UI-UX.md) quando disponíveis. Ctrl+K abre revisão. O terminal, campos de entrada e Monaco mantêm seus atalhos de contexto. Nenhum atalho confirma operação destrutiva.

## Limites Rust e decisões para a execução

Os contratos seguintes são propostas para ADR. O coordenador prepara a decisão relevante com escopo, alternativas, riscos e evidência antes de solicitar aprovação conforme [AGENTS.md](../../../AGENTS.md). Uma aprovação em aberto retém apenas a parte que depende dela. Trabalhar com dados de demonstração no componente e manter o caminho manual utilizável enquanto a listagem nativa estiver pendente.

| Proposta | Entrada e retorno | Limite e alternativa disponível |
| --- | --- | --- |
| D1 · Consulta de diretório e nomes | `workspace_list_children` recebe workspaceId e pasta relativa, raiz representada por ausência da pasta. Retorna Entry[] e indicação de limite. `workspace_find_files` recebe workspaceId e texto de nome. Retorna caminhos relativos limitados. | Uma pasta por expansão, sem seguir links ou entrar em .git. Busca de nomes sob demanda respeita ignores locais e aceita cancelamento. Fixar tetos de entradas, bytes e prazo na ADR. Alternativa imediata de caminho manual e busca textual. |
| D2 · Criação | `workspace_create_entry` recebe workspaceId, pai relativo, nome simples e tipo. Retorna a entrada criada. | Pai fixado, uma entrada por ação, criação exclusiva sem substituir destino. Sem remoção, movimentação ou criação recursiva. Alternativa de editar arquivos existentes. |
| D3 · Sessão e preferências privadas | Comandos de leitura e gravação de layout por workspace e opções do usuário com schema fechado. | Identidade derivada no Rust, dados locais fora do repositório, permissões restritas, tamanho e versões limitados. Reabrir só após escolher novamente a pasta. Alternativa em memória. |

Para cada comando novo, validar proprietário da janela, vida do workspace, autorização, tipos e limites em Rust. Restringir ACL nas janelas necessárias e manter sincronizados registro, permissões e contrato TypeScript. Usar descritores da raiz autorizada, bloquear traversal, symlinks e cruzamento de montagens. Evitar operações longas na thread da interface. Falhas e resultados truncados devem ficar visíveis. Não conceder acesso genérico a disco, shell ou rede.

## Concorrência e recursos

O editor agrupa os caminhos em uma observação por workspace. Reservar capacidade para busca textual e observação do índice Git. Atualizar a árvore sob demanda. No limite, informar e permitir fechar abas, sem descartar edições. Ao ocultar o terminal, conservar as sessões. Ao fechar o projeto ou revogar confiança, aplicar o encerramento existente. O coordenador resolve mudanças de interface e mantém uma única versão dos tipos.

## Seleção na inicialização no Fedora

A [ADR 017](../../../docs/decisions/017-arpi.md) mantém o comando `workspace_open`.
Além do alvo PHP/Laravel, ele aceita `startup?: boolean`. Quando verdadeiro, somente
`main` consulta o workspace já registrado para si, recebendo `Workspace | null`.
A consulta não abre o seletor nem cria projetos. Com o parâmetro ausente ou falso,
continua a abertura manual pelo diálogo nativo. Nenhum modo aceita uma raiz via IPC.
