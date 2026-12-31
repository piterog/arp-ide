# Editor e workspace

Monaco gerencia modelos por URI; abas, grupos, sessões, arquivos e recuperação são responsabilidade do ArP. Sincronizar mudanças com LSP, preservar encoding/EOL, detectar arquivos externos e conflitos de salvamento. Não perder buffers ao trocar projeto. Explorer virtualizado, operações explícitas e Git decorations. Na árvore, cada arquivo e pasta tem um ícone do Material Icon Theme por nome ou extensão (ADR 025), e o que `.gitignore`, `.ignore` ou `.git/info/exclude` ignora aparece esmaecido e é anunciado como "ignorado", mesmo sem confiança, porque a leitura não executa Git. Uma janela por projeto; favoritos e recentes. Busca textual embutida (ADR 024) com regex, filtros, gitignore, streaming/cancelamento; busca de nomes e símbolos separada. Critérios: abrir/salvar/copiar/mover arquivo de fixture, restaurar sessão, pesquisar e navegar para linha; recuperar buffer após falha simulada sem sobrescrever mudança externa.

O editor também permite comparar dois caminhos relativos do workspace em uma visualização Monaco
lado a lado e somente leitura. Os dois conteúdos são lidos do disco pelo `file_read` autorizado;
o buffer aberto e suas alterações não salvas permanecem separados. Leituras fora do workspace ou
com formato/tamanho não suportado retornam erro. Fechar ou limpar descarta respostas atrasadas e
libera os modelos. Comparação entre versões Git ainda não integra esse fluxo.

## Entrega 002 no Fedora

No Fedora, `arpi .` escolhe o diretório atual para a janela principal e
`arpi caminho` escolhe outra pasta. A [ADR 018](../decisions/018-alvo-composer.md) atualiza a abertura da ADR 017. A janela mostra a pasta e o alvo detectado pelo Composer. É possível adiar a escolha e abrir arquivos com a análise pendente. Fechar o projeto volta à tela inicial. O título da janela é `branch · pasta — ArP`, com `●` quando há alterações não salvas. A branch só aparece em workspace confiável. O lançador declara `StartupWMClass=arpi` para o GNOME associar o ícone. Ao executar `arpi` em um terminal no Fedora, o comando valida a pasta e inicia a IDE em uma sessão independente; o prompt retorna e fechar o terminal não encerra a IDE.

Cada janela possui uma coleção de até 128 documentos e oito leituras simultâneas.
Cada aba mantém modelo Monaco e posição. Só a aba ativa mantém a superfície de edição.
O monitoramento agrupa os caminhos carregados. Ctrl+S salva a aba ativa. Ctrl+P busca
nomes no projeto e nas abas. Ctrl+Shift+F abre a busca de conteúdo. Ctrl+E lista os
últimos 32 arquivos visitados, inclusive abas fechadas. Reabrir relê o arquivo e
reposiciona o cursor. Limpar a lista ou fechar o projeto esquece esses dados. A lateral
lista uma pasta por expansão e permite comparar dois arquivos salvos. Em projeto
confiável, os botões de criação permitem escolher a raiz ou a pasta selecionada.
A criação é exclusiva e não substitui entradas existentes.

Com confiança e Phpactor, Ctrl+B consulta a definição e Alt+F7 busca referências.
Alt+Seta esquerda volta ao ponto de origem. Ctrl+Shift+T alterna o terminal. Ctrl+K fora
dos campos, do terminal e do Monaco abre a revisão Git em projeto confiável.
Fonte, tamanho, indentação e espaços ficam nos dados privados do usuário. A sessão por
projeto guarda dimensões dos painéis e até 32 abas, incluindo a ativa. Ao escolher de
novo a pasta, a aba ativa carrega primeiro. As demais são lidas quando selecionadas.
Arquivos indisponíveis são omitidos com aviso. **Esquecer sessão deste projeto** remove
o registro e desativa novas gravações da sessão até a próxima abertura. Essa opção não
altera os arquivos do projeto nem apaga a recuperação de texto da ADR 004.
Consultar [evidências e limites](../evidence/002-ide-diaria.md).

## Menus do piloto 003 no Fedora

**Arquivo** abre projetos, arquivos por nome ou caminho relativo e os recentes desta
abertura. **Fechar aba** oferece salvar quando houver mudanças. O projeto só fecha depois
de salvar as abas alteradas. **Editar** abre as preferências e opera na seleção do editor
que tinha o foco antes do menu. Ctrl+C, Ctrl+X e Ctrl+V continuam disponíveis no editor.
Se o WebKit recusar acesso à área de transferência, o ArP mantém o buffer e orienta o
atalho correspondente.

Use F10 para entrar no menu a partir do editor, as setas para navegar, Enter para acionar
e Esc para sair. Os itens indisponíveis mostram o motivo ao receber foco. **Exibir**
mostra Ctrl+Shift+G para Git e Ctrl+Shift+T para terminal. Os dois alternam a visibilidade.
Atualizar o Git e iniciar uma sessão de terminal exigem confiança e ação explícita.
**Sobre** mostra a versão da configuração Tauri, inclusive na tela inicial.

## Inventário para macOS (T039)

O registro atual rejeita eventos com `metaKey`, portanto Command+S e as demais
combinações com Command não são atalhos do registro hoje. Ele usa Control nas
combinações abaixo também quando executado no macOS; isso ainda não foi validado no
WKWebView nem equivale à convenção de atalhos do Mac. A adaptação é trabalho de T040.

| Comando                         | Combinação atual                         | Contexto                                                                   |
| ------------------------------- | ---------------------------------------- | -------------------------------------------------------------------------- |
| Salvar; abrir arquivo; recentes | Ctrl+S; Ctrl+P; Ctrl+E                   | Área de trabalho e editor                                                  |
| Busca; Git; terminal            | Ctrl+Shift+F; Ctrl+Shift+G; Ctrl+Shift+T | Área de trabalho e editor; terminal também recebe o último                 |
| Definição; referências          | Ctrl+B; Alt+F7                           | Editor                                                                     |
| Voltar; revisão de commit; IA   | Alt+Esquerda; Ctrl+K; Ctrl+Alt+I         | Voltar e IA na área de trabalho/editor; revisão apenas na área de trabalho |

Antes de substituir Control por Command, verificar conflitos com os atalhos nativos de
edição e janela, Monaco, terminal, menus e IME. Preservar os atalhos de digitação e
composição; uma tecla já consumida não deve executar novamente. Testes unitários
documentam o comportamento atual e a detecção de duplicatas, mas a escolha dos atalhos
e sua entrega pelo sistema precisam de validação no Mac real em T041.

Uma substituição mecânica criaria conflitos com os atalhos padrão descritos pela
[Apple](https://developer.apple.com/design/human-interface-guidelines/keyboards/):
Command+P imprime, Command+E usa a seleção na busca, Shift+Command+G procura a
ocorrência anterior e Command+B aplica negrito. Command+S corresponde a salvar.
Além disso, Control+K tem significado de edição de texto no macOS segundo o
[suporte Apple](https://support.apple.com/en-us/102650); o registro atual só o
intercepta fora dos campos e do editor. Essas colisões são pontos de decisão para
T040, não uma atribuição aprovada. Copiar, colar, desfazer, fechar e atalhos de
sistema também devem continuar disponíveis nos contextos relevantes.

## Serviço de busca e watch da PoC — T038

`src-tauri/src/services/search.rs` oferece `start`, `watch`, `read_output`, `cancel`, `close`
e `close_workspace`, com IDs pertencentes à janela/workspace. Não executa código do projeto;
busca e observação podem ocorrer em workspace não confiável. Nenhuma operação modifica buffers,
revisões ou arquivos. A integração T041 deverá tratar a notificação como invalidação, reler pelo
serviço seguro e preservar buffers alterados. A verificação de revisão no salvamento continua
obrigatória, pois notificações não equivalem a um snapshot consistente do disco.

Busca aceita texto literal ou regex com a sintaxe da crate `regex`, a mesma do ripgrep,
extensões alfanuméricas sem ponto e globs de exclusão. Desde a [ADR 024](../decisions/024-busca-interna.md)
a busca roda dentro do ArP, com as crates `ignore` e `regex`, sem programa externo. O percurso
parte do descritor fixado da raiz, respeita `.gitignore`, `.ignore` e `.git/info/exclude` do
projeto, ignora regras globais e de pastas acima da raiz, pula ocultos, não segue links e não
atravessa outro sistema de arquivos. A lista de nomes é limitada a 4 MiB. Cada arquivo é lido
pelo handle do workspace, protegido contra escape e symlink, até 16 MiB. Arquivos com byte nulo
ou fora de UTF-8 são pulados. A regex compilada é limitada a 10 MiB.

Cada stream tem até 64 eventos enfileirados, cada um limitado a 64 KiB serializados; são no
máximo quatro streams (busca/watch) por workspace. Eventos carregam ID e sequência crescente;
o término fica separado da fila e só é entregue depois dos dados, uma vez. Busca tem prazo de
60 s, teto de 10.000 ocorrências e verifica o limite de arquivo de 16 MiB ao abrir cada handle.
Linhas/eventos grandes e excesso de ocorrências falham explicitamente, preservando os resultados
parciais com estado final de falha. Linhas são numeradas desde 1; ranges usam offsets de bytes
UTF-8 desde 0, a converter para as posições do editor na T041. Caminhos/textos sem representação
UTF-8 nesta API são rejeitados explicitamente. Documentos podem mudar durante a busca.

Monitoramento usa `notify` 8.2.0, fixado no Cargo.lock, sem recursos padrão de outras plataformas.
O backend Linux observa os pais fixados de até 128 documentos existentes, sem recursão ou
seguimento de symlinks do projeto. Observar o pai permite detectar trocas atômicas de arquivo.
O callback não bloqueia; overflow da fila ou indicação de eventos perdidos encerra o stream
com `RescanRequired`. O consumidor deverá reler e recriar a observação. Fechar aguarda o worker
e a liberação do handler do notify; erro de coleta permanece explícito.

Fontes da dependência: [Config do notify](https://docs.rs/notify/8.2.0/notify/struct.Config.html),
metadados conferidos por `cargo info notify@8.2.0` (CC0-1.0, Rust mínimo 1.77).
Resultados e limitações em [search.md](../poc/evidence/search.md). IPC, UI, vínculo ao registro
de operações e fechamento pela janela permanecem na T041.
