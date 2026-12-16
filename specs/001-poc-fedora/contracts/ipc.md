# Contrato IPC e interação do protótipo

**Data**: 2026-12-01. Superfície mínima, sem shell/filesystem genéricos ou API HTTP do produto.
Tipos canônicos: [modelo](../data-model.md). Rust valida novamente tudo que recebe.

## Autorização e envelopes

Comandos são expostos somente às janelas locais da PoC por manifesto de comandos próprios,
permissões e capabilities explícitas. IDs de workspace, operação e terminal são vinculados à
janela chamadora; uma janela não lê/cancela recursos da outra. Abrir o diretório escolhido é a
única entrada de caminho absoluto, recebida de diálogo nativo por ação do usuário. Demais
operações usam ID e caminho relativo, sem permitir aumento de escopo pelo frontend.

Sucesso retorna dados tipados. Falha contém `code`, mensagem redigida, ID da operação quando
existir e possibilidade de tentar novamente. Códigos mínimos: `INVALID_INPUT`, `UNAUTHORIZED`,
`UNTRUSTED`, `NOT_FOUND`, `CONFLICT`, `UNSUPPORTED_ENCODING`, `TOOL_MISSING`, `TOOL_FAILED`,
`LIMIT_EXCEEDED`, `CANCELLED`, `CREDENTIALS_UNAVAILABLE`, `CLEANUP_FAILED`.
Erros preservam o código de saída das ferramentas sem expor env/credenciais.

## Comandos mínimos

| Família                                                    | Entrada validada                                                   | Saída / comportamento                                                                                                 |
| ---------------------------------------------------------- | ------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------- |
| workspace.open / trust / close                             | escolha nativa; decisão de confiança; ID                           | Workspace; revogação e teardown ao fechar                                                                             |
| file_read                                                  | workspaceId, caminho relativo                                      | texto UTF-8 normalizado, `FileRevision` (caminho relativo, SHA-256 dos bytes, encoding), EOL e estado somente leitura |
| file_save                                                  | workspaceId, `FileRevision`, EOL, texto UTF-8                      | nova revisão; verifica SHA-256 antes de escrita atômica; `CONFLICT` preserva buffer/disco                             |
| file.compare / recover                                     | revisões autorizadas; recuperação local                            | diff Monaco; buffer recuperado sem gravação automática                                                                |
| language.start / change / request / stop                   | workspace, versão-alvo, URI validada, posição e método permitido   | stdio LSP; resultados correlacionados ao documento/versão                                                             |
| search.start                                               | consulta, regex/filtros/exclusões                                  | Channel com resultados incrementais e fim explícito                                                                   |
| terminal.open / input / resize / close                     | confiança, shell configurado, bytes limitados, dimensões positivas | ID de PTY e Channel; execução somente após ação do usuário                                                            |
| git.status / diff / stage / unstage / commit / pull / push | repo autorizado, caminhos permitidos, mensagem revisada            | estados tipados; sincronização só com remoto local de fixture                                                         |
| credentials.probe                                          | ação explícita para segredo fictício da sessão                     | estado do cofre e remoção do item, nunca valor secreto                                                                |
| ai.preview / generate_mock                                 | seleção staged, regras confiáveis, digest revisado                 | contexto visualizado; resposta simulada editável, sem rede                                                            |
| operation.cancel                                           | ID pertencente à janela/workspace                                  | confirmação após cancelamento/teardown; idempotente                                                                   |

Não há proxy irrestrito de métodos LSP nem de argumentos Git. Métodos mínimos permitidos:
initialize/shutdown/exit, didOpen/didChange/didSave/didClose, completion, definition, references
e diagnósticos. Outras capacidades serão planejadas após a PoC.

`language_start` recebe também `onNotification`, Channel tipado para diagnósticos da sessão
associada à janela chamadora. A entrega não usa eventos Tauri globais; os limites e a validação
de workspace permanecem no backend. Ver ADR 006.

O terminal é uma sessão explícita do usuário e não uma sandbox. Input só pode ir a um PTY já
autorizado, com ID vinculado à janela; não existe comando `exec(shell_string)` do frontend.
Comandos Git usam executável e argumentos separados, cwd verificado e serialização das mutações
por repositório; projetos não confiáveis não disparam hooks/processos automaticamente. Hooks
das fixtures são controlados e não usam código profissional. Falhas de push após commit são
reportadas como sucesso local parcial e erro de sincronização, sem desfazer nem ocultar o commit.

## Comparação Git por arquivo — ADRs 009/010

`git_start` recebe `workspaceId`, `request` e `onResult: Channel<GitEvent>`, retornando o registro
`Operation`. A nova entrada é `{ type: 'fileComparison', path: string, scope: 'staged' |
'unstaged' }`, com campos extras recusados. O caminho é relativo e literal, autorizado novamente
no Rust. A WebView não escolhe refs, OIDs, comandos, opções ou diretórios temporários.

O Channel entrega `{ operationId, reply }`; `reply` é `{ type: 'response', data: GitResponse }`
ou `{ type: 'error', data: GitFailure }`. A resposta desta operação tem
`{ type: 'fileComparison', path, scope, left, right }`. Cada lado contém `state`, `text` e
`revision`: ausente usa `{ state: 'absent', text: null, revision: null }`; presente usa
`{ state: 'present', text: string, revision: string }`, inclusive quando `text === ''`.
Revisões são identificadores opacos para a UI; blobs usam OIDs validados e o disco usa revisão
de identidade/metadados e digest. Nenhum desses campos autoriza uma consulta posterior arbitrária.

| Escopo | `left` | `right` |
| --- | --- | --- |
| `staged` | blob em HEAD, ou ausente sem commit/arquivo | blob do índice, ou ausente |
| `unstaged` | blob do índice, ou ausente | conteúdo em disco, ou ausência confirmada |

Somente texto UTF-8 sem NUL é aceito; BOM e EOL fazem parte do texto e são descritos na interface.
Monaco é somente leitura e pode normalizar finais de linha na apresentação. Conflitos, symlinks,
submódulos, renomeações/cópias detectadas, intent-to-add, formatos não suportados e metadados
inseguros retornam erro explícito. Falha de leitura/permissão nunca equivale a arquivo ausente.

O prazo de 60 s inclui lock, cópia privada e consultas. O resultado completo serializado, com
envelope e metadados, deve caber em 1 MiB; o serviço reserva margem antes do envio e o transporte
verifica o tamanho final. Nenhum lado é truncado ou entregue parcialmente. Erros Git preservam
`code`, `exitCode`, mensagem redigida, `retryable` e `mayHaveChanged` (falso nesta operação de
leitura). Cancelamento e cleanup falhos permanecem visíveis. Confiança e a geração capturada do
workspace são conferidas antes/depois da espera, ao retornar e antes da entrega do evento; uma
revogação seguida de nova concessão invalida a operação antiga com `STALE`. A UI descarta respostas
de outra operação/seleção e libera modelos ao fechar, trocar seleção ou revogar confiança.

O isolamento aprovado para `fileComparison` usa cópia privada de metadados/objetos limitada e
sanitizada, leituras por descritor e auxiliar Linux com Landlock. A operação falha quando não
consegue estabelecer isolamento ou consistência observável; não há fallback para Git com acesso
ao repositório original. Comparações antes/depois detectam alterações previstas, sem promessa de
snapshot atômico contra escritores externos. Ver ADR 010 e a evidência de aceite
[I01–I07](../../../docs/tasks/001-terminal-diff-git.md).

## Histórico e grafo Git — ADR 011

`git_start` também recebe `{ type: 'history', cursor?: string }`. Sem cursor, carrega a primeira
página a partir do HEAD fixado no backend; com cursor, continua a sessão criada por esse backend.
O cursor é opaco, vinculado à janela/workspace e HEAD, tem validade de 10 minutos e não autoriza
refs, OIDs, opções ou comandos fornecidos pelo frontend. `historyDismiss` recebe o cursor opaco
para invalidá-lo ao fechar o painel e retorna `completed`; só remove a sessão correspondente,
sem executar Git. Revogação de confiança/fechamento do workspace limpa as sessões no backend.

Resposta: `{ type: 'history', headOid: string | null, commits, nextCursor: string | null,
limitReached: boolean }`. `headOid` nulo significa repositório sem commit inicial. Cada nó contém
`oid`, `parents`, `author`, `authoredAt` (Unix), `subject` e `shallowBoundary`. A consulta cobre
somente HEAD e seus ancestrais, incluindo todos os pais de merges; refs não alcançáveis por HEAD,
tags e rede não são consultadas. Cada página tem até 50 nós e a sessão percorre no máximo 10.000
posições. `shallowBoundary` identifica um limite incompleto no repositório raso; `limitReached`
indica truncamento por limite da sessão, sem afirmar que o histórico terminou.

O backend lê a cópia privada por página via executor isolado, com os limites da ADR 011:
32 MiB/4.096 componentes para a cópia, objeto commit até 64 KiB, autor até 1 KiB, assunto até
8 KiB, até 64 pais por commit e envelope IPC até 1 MiB. Entrada de `cat-file --batch` contém
apenas OIDs internos validados. Framing inválido, dados fora dos limites, cursor expirado ou
inválido, HEAD mudado, cancelamento ou falha de isolamento resultam em erro explícito; não há
fallback ao repositório original nem resposta parcial. A extensão de isolamento aplica-se somente
à consulta de histórico aprovada na ADR 011.

## Streams, limites e encerramento

Chunks têm ID da operação, sequência crescente, tipo e conteúdo limitado. Um único fim indica
sucesso, erro ou cancelamento; callbacks de operação encerrada são descartados. Channels ordenam
o transporte; o ArP controla filas, cancelamento e subprocessos.

| Limite inicial revisável na PoC      | Valor                                                                             |
| ------------------------------------ | --------------------------------------------------------------------------------- |
| Mensagem IPC de controle             | 1 MiB para controle; `file_read`/`file_save` têm payload tipado próprio limitado a 16 MiB |
| Arquivo textual editável             | 16 MiB; acima disso erro explícito, sem carregar parcialmente                     |
| Chunk de stream / fila por operação  | 64 KiB / 4 MiB; aplicar backpressure ou falhar explicitamente                     |
| Busca                                | 10.000 resultados; informar limite e permitir refinar, sem sucesso integral falso |
| Concorrência                         | 4 operações longas por workspace; 1 mutação Git por repo                          |
| Operação pontual / inicialização LSP | 60 s / 120 s; indexação inicial até 300 s                                         |
| Sessão PTY/LSP persistente           | até fechamento explícito, sem timeout arbitrário de sessão ativa                  |
| Scrollback do terminal               | 5.000 linhas, com limite de bytes da fila ainda aplicado                          |
| Encerramento                         | 2 s de tentativa graciosa, até 3 s adicionais para forçar/coletar filhos          |

Mudar valores exige registrar motivo e repetir os cenários afetados. Estouro nunca equivale a
resultado completo. Encerrar significa fechar stdin/stdio/PTY, terminar e coletar a árvore de
filhos da sessão, desligar watchers/modelos e concluir a operação. Se a coleta falhar, retornar
CLEANUP_FAILED e registrar processos restantes. Cancelar ação Git não presume rollback.

## Regras de segurança e integridade

- Resolver caminhos relativamente ao diretório autorizado e usar operações por handle com
  proteção contra troca de symlinks; só canonicalizar antes de abrir não elimina corrida.
- Antes de salvar, conferir revisão, permissões e alvo; escrita temporária no mesmo filesystem
  com substituição segura quando aplicável, preservando permissões/BOM/EOL. Conflito mantém buffer.
- A PoC limita arquivo editável a 16 MiB. UTF-8 com/sem BOM e EOL uniforme são preservados;
  UTF-8 inválido ou EOL misto fica somente leitura ou retorna `UNSUPPORTED_ENCODING`. A checagem
  de digest é otimista e não bloqueia escritores externos no intervalo entre validação e rename.
- CSP explícita para assets/workers locais, sem CDN ou conteúdo remoto privilegiado. Testar build
  empacotado offline; permissões amplas não podem mascarar erro de worker.
- Cofre via crate `secret-service`, sem modo plaintext alternativo; apenas segredo fictício
  nesta PoC. Nenhuma credencial real será alterada.
- Contexto AI exclui `.env`, chaves e sentinelas, mostra seleção, trata diff como dado e invalida
  resposta se digest mudou. Não gera comandos, edições, commit/push ou chamada externa.

## Aceite do contrato

Entradas inválidas, acesso entre janelas, escape/corrida de caminho, fila saturada, timeout,
cancelamento repetido e fechamento com filhos ativos têm testes negativos. Testes mock da API
Tauri não substituem verificação Rust de capabilities e acesso ao SO.
