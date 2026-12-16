# ADR 009 — Comparação visual de um arquivo Git

**Estado: aprovada pelo proprietário em 2026-12-08; implementação em andamento.**

**Atualização em 2026-12-09:** comparação implementada com a cópia privada e executor restrito
da ADR 010. Os testes positivos foram reativados, e o desktop passou no Fedora de referência.
Limites e pendências do aceite estão em [evidência](../poc/evidence/git-isolation.md).

## Contexto

O proprietário priorizou comparação de arquivos e funções inspiradas no GitKraken. A PoC já
mostra o diff Git global como texto e tem Monaco para comparar arquivos do workspace. O serviço
Git exige workspace confiável, mantém lock por identidade do repositório, valida caminhos e limita
tempo e saída. O comando `git_start` entrega respostas tipadas por canal e rejeita evento
serializado maior que 1 MiB. A comparação de dois arquivos em disco não obtém versões Git.

## Proposta

Adicionar uma única variante tipada `GitRequest::FileComparison { path, scope }`, com `scope`
limitado a `staged` ou `unstaged`, e uma resposta `GitResponse::FileComparison` contendo caminho,
escopo e dois lados. Cada lado tem `state: present | absent`, texto somente quando presente e
identidade de revisão; ausência nunca é confundida com arquivo vazio. A WebView escolhe um
caminho mostrado no status, não fornece comando, ref, objeto Git ou caminho externo. Rust
valida novamente tudo, pois status e entrada IPC são dados não confiáveis.

| Escopo | Esquerda | Direita |
| --- | --- | --- |
| staged | blob do commit HEAD | blob no índice |
| unstaged | blob no índice | bytes do arquivo em disco |

Arquivo novo/removido tem lado ausente identificado; repositório sem commit inicial tem lado HEAD
ausente. Um não rastreado selecionado no status é comparado com índice ausente somente no escopo
unstaged. O primeiro incremento recusa explicitamente conflitos não resolvidos, submódulos,
symlinks e renomeações/cópias detectadas, informando a limitação; suporte a esses casos exige
especificação posterior. Não apresentar resultado parcial como comparação completa.

O backend deriva a identidade de cada blob de HEAD e do índice por consultas Git estruturadas,
com saída NUL, caminho literal e `--`; valida OIDs hexadecimais e modo regular, recusa entradas
ambíguas e múltiplos estágios do índice e lê blobs somente pelo OID validado. Nunca formar uma
expressão `HEAD:<caminho>` ou passar uma string do frontend como revisão. Execuções mantêm
configuração isolada, sem shell, prompts, filtros textconv ou diff externo; não registrar conteúdo
ou caminho absoluto em logs. Somente arquivos UTF-8 sem NUL são exibidos; conteúdo binário,
encoding inválido, tamanho excedido ou erro de leitura resulta em erro estruturado visível.
Metadados UTF-8 BOM e finais de linha devem ser preservados na leitura e explicitados na UI;
Monaco pode normalizar EOL internamente e o diff não pode alegar diferenças de bytes que ele não
exiba. Não editar, salvar, stagear ou sobrescrever por meio da visualização.

Para o lado em disco, abrir por descritor fixado da raiz com as mesmas restrições `openat2` já
usadas pelo serviço de arquivos (sem symlink, escape ou cruzamento de montagem), verificar arquivo
regular e ler o descritor validado com teto de tamanho. Arquivo sumido após seleção pode ser
representado como ausente apenas quando a ausência for confirmada com segurança; falha de
permissão, caminho intermediário inseguro ou outro erro não vira ausência. Uma alteração externa
pode ocorrer enquanto os lados são obtidos: capturar identidades de HEAD/índice e revisão de
conteúdo em disco, repetir verificação ao fim e retornar erro de comparação desatualizada se forem
alteradas. O lock interno serializa operações do ArP, mas não impede processos externos. Se não
for possível comprovar consistência durante uma corrida, falhar e pedir atualização, sem oferecer
garantia de snapshot atômico contra escritores externos.

Reusar `git_start`, autorização por janela/workspace, checagem de confiança antes e após espera,
registro de operação e cancelamento com cleanup, prazo de 60 s e erros tipados. Um par completo
serializado, incluindo metadados e envelope, deve caber no limite IPC existente de 1 MiB; testar
o limite final após serialização, sem truncar silenciosamente. Limitar também a saída de cada
processo Git antes da alocação; contagem agregada inclui ambos os lados, stderr e overhead. Uma
falha de leitura, cancelamento ou limite invalida toda a resposta. O retorno contém somente dados
da janela autorizada e não concede capabilities adicionais. A UI libera modelos Monaco ao trocar
de seleção, fechar painel/workspace ou revogar confiança, cancela operação e descarta resultado
obsoleto. Uma execução por painel é suficiente; refresh altera a geração da seleção.

## Testes e aceite

- Repositórios descartáveis: modificado, novo rastreado e não rastreado, removido, vazio e sem
  commit inicial; arquivo com alterações simultâneas staged e unstaged deve produzir os quatro
  lados corretos. Conferir bytes esperados, EOL/BOM e que o índice e disco permanecem inalterados.
- Rejeitar traversal, symlink, submódulo, caminho com prefixo de pathspec, janela ou workspace
  alheio, revogação de confiança, conflitos, renomeações/cópias e respostas atrasadas; cobrir
  espaços, caracteres Unicode, `:` interno e newline em nomes permitidos sem injeção de opções.
- Exercitar binário/NUL, UTF-8 inválido, limites exatos de saída/JSON, permissões e mudanças
  externas entre leituras, retornando falha explícita quando a consistência não puder ser mantida.
- Cancelar aguardando lock e durante leitura do Git; verificar deadline, teardown e ausência de
  filhos residuais. Em desktop Fedora com fixture, comparar ambos os escopos e fechar painel e
  workspace; verificar dois lados, somente leitura e eliminação de resultados obsoletos.
- Documentar contrato IPC e limites em `specs/001-poc-fedora/contracts/ipc.md`, atualizar
  `docs/modules/GIT.md`, evidência e changelog. Testes usam dados fictícios e remoto local.

## Alternativas e consequências

Interpretar patch textual no frontend perderia dados de conteúdo e casos de criação/exclusão;
usar blob OID validado permite comparar versões exatas. Expor `git show` genérico, refs arbitrárias
ou shell ampliaria a superfície privilegiada. O teto de 1 MiB favorece segurança e simplicidade,
mas arquivos maiores não serão comparados por essa via; streaming e diffs grandes ficam para
decisão posterior. A comparação é uma fotografia sujeita às condições externas declaradas e não
é garantia contra todas as alterações concorrentes. Não inclui gráfico de commits nem autenticação
remota. Fontes de produto usadas apenas como referência de funcionalidade: [GitKraken diff](https://help.gitkraken.com/gitkraken-desktop/diff/) e [interface](https://help.gitkraken.com/gitkraken-desktop/interface/).
