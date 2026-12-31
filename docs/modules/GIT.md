# Git

Git CLI com cwd de repositório validado e argumentos separados. Status estável (porcelain), diff staged/unstaged, visualização lado a lado Monaco, stage/unstage, commit, pull/push/fetch, branches, histórico básico. Reutilizar autenticação do sistema (SSH/credential helper), mostrar erros e conflitos, nunca registrar credenciais. Descarte e operações destrutivas com confirmação; sem force push automático. Commit & push deve relatar sucesso parcial caso push falhe. Operações serializadas por repo quando necessário. IA recebe apenas diff autorizado e regras do projeto (AI.md). Testar com repos locais temporários e remote bare de fixture.

O estado atual do Fetch está na seção **Fetch upstream · ADRs 028 e 045** abaixo.
As seções identificadas como PoC registram o escopo histórico desse incremento;
seus limites não substituem os contratos upstream posteriores.

## Serviço da PoC — T037

`src-tauri/src/services/git.rs` aceita somente `GitRequest` com status, diff, stage, unstage,
commit, pull e push. Usa `/usr/bin/git` no Fedora, argv separados, pathspecs literais e raiz
fixada por descritor do workspace. Exige confiança mesmo para consultas, pois ferramentas e
configuração do repositório podem executar código. Cada repositório (dispositivo/inode) tem
uma operação por vez; consultas também aguardam mutações. A espera é cancelável.

O serviço bloqueante deve ser chamado fora da thread da interface. `execute` recebe um token
atômico de cancelamento Rust; o chamador deve aguardar o retorno para confirmar coleta. O prazo
de 60 s inclui a espera pelo repositório e todos os subprocessos da requisição. A saída combinada
de stdout/stderr tem limite de 4 MiB, com falha explícita ao exceder; diagnósticos redigidos têm
um trecho de até 8192 caracteres com indicação de corte. Cancelamento/erro não presume rollback.
`Commit` retorna o OID criado e `pushError` separadamente para preservar sucesso parcial.

Na criação de commit, o backend consulta as opções de identidade de usuário, autor e committer,
incluindo `user.useConfigOnly`, com a configuração da conta e do repositório, respeitando sua
precedência. Apenas essas opções são passadas ao Git do commit, que continua sem carregar a configuração global
ou de sistema. Valores ausentes deixam o Git informar o erro; não se usa identidade fictícia.
Variáveis `GIT_*` da conta não são herdadas. Os limites estão na
[ADR 044](../decisions/044-identidade-commit.md).

A PoC configura no Rust um remoto bare local opcional, independente do `origin` do projeto.
Pull/push usam a branch atual, sem force; pull permite merge e reporta conflitos. Não há
autenticação: ambiente e configs global/sistema são isolados, helpers/prompts desativados e
transporte limitado a `file`. Reescritas `url.*.insteadOf`/`pushInsteadOf` são rejeitadas.

Abrir subdiretórios, repositórios bare ou worktrees com arquivo `.git` está fora deste incremento.
Stage/unstage selecionam arquivos individuais, incluindo arquivos removidos com pai existente;
caminhos não UTF-8, diretórios, symlinks e `.git` são recusados. O Git reabre caminhos e pode
executar hooks/filtros da configuração confiável; isso não é sandbox contra código malicioso
nem proteção absoluta contra mutações concorrentes externas. A identidade da raiz permanece
fixada, mas o conteúdo de `.git` e os arquivos podem mudar por outras ferramentas.

UI, comandos IPC, registro de cancelamentos por janela e teardown da aplicação serão conectados
na T040. A evidência de serviço está em [git.md](../poc/evidence/git.md); não constitui aceite
gráfico/offline completo da US3.

## Rodapé e remoto do projeto — 004 / ADR 022

Em projeto confiável, o rodapé mostra a branch atual, Pull e Push. A branch vem de `Head`
(`symbolic-ref` e `%(upstream:short)`); HEAD destacado e branch sem upstream aparecem com texto
explicativo e ações desligadas. O rodapé acompanha `.git/HEAD` e `.git/index` pelo mesmo watch
interno, então troca de branch pelo terminal aparece sem recarregar. Clicar na branch abre o
painel de branches.

`PullUpstream` e `PushUpstream` usam só o upstream da branch atual: `pull --no-rebase --no-edit`
e `push <remoto> HEAD:<ref>`, sem force e sem submódulos. Diferente do remoto bare da PoC, usam
o ambiente da conta sem variáveis `GIT_*`, a configuração global e de sistema e o agente SSH ou
helper de credenciais do usuário. `GIT_TERMINAL_PROMPT=0`; protocolos `ssh`, `https` e `file`.
Sem `core.sshCommand` global, o SSH roda com `StrictHostKeyChecking=yes`. A configuração local
do repositório não pode definir `core.sshCommand`, `core.askPass`, `credential.*`,
`url.*.insteadOf`, `url.*.pushInsteadOf`, `remote.*.uploadpack`, `remote.*.receivepack` nem
`http.*`. O prazo é de 120 s, com cancelamento pelo rodapé. Falhas de host desconhecido,
autenticação, push rejeitado, conflito e transporte recusado ganham orientação; diagnósticos
são redigidos.

## Comparação por arquivo — ADRs 009 e 010

O contrato aprovado usa `GitRequest::FileComparison { path, scope }`, sem ref ou comando escolhido
pela WebView. `staged` compara HEAD com índice; `unstaged` compara índice com disco. Cada lado
identifica revisão e estado presente/ausente; arquivo vazio permanece presente. Texto deve ser
UTF-8 sem NUL, preservando informação de BOM/EOL. A UI Monaco é somente leitura e informa que
finais de linha podem ser normalizados na apresentação. O envelope completo tem teto de 1 MiB;
limite, corrida observável ou falha em qualquer lado invalida o par completo.

A ADR 010 foi aprovada em 2026-12-09 para esta operação: cópia privada limitada, abertura segura
por descritor e auxiliar Linux com Landlock, ambiente limpo e runtime estritamente permitido.
A ADR 011 aprova uma extensão específica ao histórico descrito abaixo. O isolamento não se estende
ao terminal nem às outras operações Git. Worktrees, alternates e formatos
não verificados falham explicitamente. A implementação passou na demonstração desktop Fedora;
limites concretos, testes e condições ainda não exercitadas estão na
[evidência](../poc/evidence/git-isolation.md). A comparação vincula a resposta à geração de
confiança capturada no IPC e retorna `STALE` se ela mudar, inclusive após revogar e conceder
confiança novamente. A cópia tem teto de 32 MiB e 4.096 componentes;
índices v2/v3 e Linux x86-64 com Landlock ABI >=5 são exigidos. Aceite detalhado:
[I01–I07](../tasks/001-terminal-diff-git.md).

### Painel à direita — spec 005

Ctrl+Shift+G abre o Git na lateral direita, com largura própria de até 80% da janela, mantendo
240 px para o editor. Uma barra só de ícones, com nome acessível e dica em cada botão, reúne
status, Pull, Push, branches, histórico, conflitos e diffs. Com 880 px ou mais o painel mostra três
colunas, inspiradas no layout de clientes como o GitKraken, sem usar marca nem arte deles: branches à
esquerda, histórico ou comparação no centro e alterações com o formulário de commit à direita.
Abaixo disso, abas mostram uma coluna por vez: Alterações, a central com o nome do que exibe (Histórico, Revisão, Comparação…) e Branches. Revisar o commit leva à aba central; a mensagem fica em Alterações. O status é lido
ao abrir um projeto confiável e o histórico fica aberto por padrão. Pull e Push da barra usam o
mesmo fluxo do rodapé (ADR 022); o remoto bare local da demonstração fica numa seção recolhida.
Pedidos vindos do rodapé ou da IA durante uma leitura em andamento são atendidos ao fim dela.

### Painel de alterações — G03

O painel separa alterações staged, unstaged, não rastreadas e conflitos. Um arquivo alterado
nos dois estados aparece nos grupos staged e unstaged, cada um com comparação e ação próprias.
Conflitos não oferecem ações normais de stage na PoC; conflitos simples de texto têm fluxo próprio G05.5 descrito abaixo. Depois de stage/unstage, o status é
consultado novamente; se a consulta falhar, os dados anteriores permanecem identificados como
desatualizados e as ações de stage ficam desabilitadas até atualização bem-sucedida. Isso organiza
a apresentação; não adiciona resolução visual de conflitos nem altera o contrato IPC.

### Histórico e grafo — G04 / ADR 011

O painel mostra histórico paginado do HEAD atual e todos os ancestrais alcançáveis, incluindo os
pais de merges. Cada página contém até 50 nós, com limite de 10.000 posições por sessão. O grafo
usa OIDs/pais e preserva as lanes entre páginas; a lista acessível contém assunto, autor, data,
OID completo e pais. Clone raso é marcado como fronteira incompleta. Branches não mescladas, tags,
refs arbitrárias, detalhes de e-mail/corpo, commits entre refs e rede estão fora deste incremento.

O cursor opaco é de uso único, fica vinculado a janela/workspace/HEAD e à geração de confiança,
expira em 10 minutos e é invalidado ao atualizar, fechar o painel ou revogar confiança. Cada
página usa nova cópia privada e consultas Git no auxiliar isolado; cursor não escolhe ref, OID,
argumento ou comando. Limites e resultados, inclusive a medição exploratória de RSS/PSS do PID
exato do auxiliar, estão em [evidência](../poc/evidence/git-history.md). A implementação Fedora não amplia o
isolamento às outras operações Git nem ao terminal.

### Branches locais e comparação — G05 / ADR 012

O incremento inicial enumera apenas `refs/heads` no snapshot isolado e permite comparar as pontas
de duas branches locais. O frontend envia IDs opacos emitidos pelo backend; refs e OIDs não são
aceitos como entrada. Sessões são vinculadas à janela, workspace e geração de confiança, expiram
em 10 minutos e ficam obsoletas se qualquer ref local mudar. Arquivos alterados são retornados em
páginas de até 50, com cursor de uso único; a comparação visual é somente leitura. A cobertura
inclui SHA-1/SHA-256, renomeação, paginação e fixture desktop descartável em
[evidência G05](../poc/evidence/git-branches.md). Nesta etapa, a UI compara as pontas das branches;
navegação de commits arbitrários não está incluída.

G05.4 também foi autorizado após aceite específico do proprietário. Criar branch usa um nome simples
validado e uma base identificada pelo backend; não move HEAD. A criação recusa conflitos e operações
Git em andamento, preservando alterações locais comuns. Trocar branch exige prévia e confirmação
explícitas, worktree limpo, HEAD/ref/status/confiança revalidados e hooks desabilitados nesse comando.
Não há stash, descarte automático ou force. Sessões e confirmações são de uso único/limitado e ficam
inválidas quando o estado observado muda. Se a recarga das branches falhar, por exemplo porque outro processo escreveu em `.git`
durante a leitura, a UI descarta a lista e o token anteriores e pede nova atualização. A fixture desktop validou criação, troca e recusa com
arquivo modificado em [evidência G05.4](../poc/evidence/git-branch-mutations.md). Conflitos simples de texto agora podem ser resolvidos pelo fluxo [G05.5 / ADR 013](../decisions/013-git-conflict-resolution.md). A UI exibe as três versões, permite editar o resultado completo, oferece prévia e exige confirmação explícita. O backend limita-se a arquivos regulares UTF-8 com estágios 1/2/3, valida novamente HEAD, índice, arquivo e confiança, e usa journal privado para recuperação. O journal é renomeado atomicamente para um tombstone antes da limpeza, que pode ser retomada após reinício. Se a escrita do `index.lock` falhar, o serviço compara o inode criado com o caminho antes de tentar remover o lock. Add/add, delete/modify, rename, binário, symlink, gitlink/submódulo, conflitos de modo e caminhos não representáveis são recusados; os endpoints de leitura e prévia também recusam IDs marcados como não suportados. Recuperação nunca sobrescreve estado divergente; detalhes e lacunas estão em [evidência G05.5](../poc/evidence/git-conflict-resolution.md).

## Inventário para a 1.0 Fedora · 009

Atualizado documentalmente na T062 em 30/12/2026, por conferência do código e das
evidências T054–T060, sem executar nova bateria. O inventário inicial registrava Fetch
e stash como ausentes de GitRequest; esse estado foi superado para Fetch pela ADR 045.
O histórico da implementação e das provas anteriores permanece na
[evidência 012](../evidence/012-fedora-1-0.md).

| Capacidade | Estado observado | Limite para 1.0 |
| --- | --- | --- |
| Status, diff, stage/unstage por arquivo e commit | Operações e interface existentes | Seleção por trecho/linha e descarte ainda não estão no contrato. |
| Pull/Push por upstream | Implementados segundo ADR 022; transportes sintéticos SSH/HTTPS na T058 e caminho positivo SSH real pela interface na T060 | Não comprova HTTPS real ou todas as configurações da conta; consolidação e aceite US1 pendentes. |
| Fetch upstream | Disponível no serviço, IPC, painel e rodapé sob a ADR 045; T057 cobre dez casos sintéticos e T060 o caminho positivo SSH real pela interface | Só branches do remoto upstream; sem tags/prune. Limites de confiança e configuração descritos abaixo; não equivale ao aceite US1. |
| Stash | Não consta em `GitRequest` | Necessita contrato, implementação e testes próprios; não decorre da disponibilização de Fetch. |
| Histórico | Páginas dos ancestrais alcançáveis de HEAD, em leitura isolada | Branches divergentes/remotas e detalhes de commits ainda não são cobertos pelo fluxo atual. |
| Branches | Consulta/comparação de branches locais; criação e troca com prévia | Listagem remota e cobertura acordada da 1.0 ainda exigem desenho. |
| Conflitos | Resolução textual de arquivo regular com três estágios, sujeita à ADR 013 | Add/add, delete/modify, renomeações, binários e outros casos listados na ADR não são resolvidos por esse fluxo. |

Estado inicial e escopo aprovado pelo proprietário: [spec 009](../../specs/009-fedora-git-ia-1-0/spec.md). Resultados de testes anteriores devem ser consultados nas evidências específicas acima; esta tabela não amplia o que foi demonstrado.

## Fetch upstream · ADRs 028 e 045

Os controles de Fetch, Pull e Push no rodapé e no painel compartilham o estado da
sincronização. Durante uma operação, o botão correspondente mostra um indicador
animado e os outros controles de sincronização e ações do painel que dependem do
estado ocupado ficam bloqueados; cancelar continua disponível. Após
sucesso, um check verde aparece por três segundos e desaparece com animação. Iniciar
outra sincronização substitui o check pelo novo indicador. Erros e o aviso de
reescrita de referências continuam visíveis, e o progresso e o resultado também são
anunciados para tecnologias assistivas. A animação respeita movimento reduzido.

O rodapé e o painel oferecem **Fetch** manual em workspace confiável. A ação busca
branches do remoto upstream da branch atual; não busca tags, não remove referências
remotas desaparecidas e não altera deliberadamente HEAD, branch local, índice ou
arquivos. Refs remotas podem ser atualizadas após reescrita no servidor; a interface
informa a reescrita e avisa que referências removidas podem permanecer visíveis.

Pela [ADR 045](../decisions/045-fetch-git-sistema.md), Fetch usa Git e SSH do sistema
com a configuração do projeto e da conta, inclusive includes. Em um projeto confiável,
essas configurações podem alterar o destino ou executar comandos. A verificação local
de mudanças não fixa a configuração, nem determina o endpoint final. O backend resolve
o upstream e constrói a refspec; não aceita argumentos ou destino da interface. A
operação mantém limite de 120 s, serialização, cancelamento e erro com possível
alteração após início. Revogação não desfaz efeitos já ocorridos. Pull e Push continuam
com sua política própria da ADR 022.

O contrato da interface é `{ type: 'fetchUpstream' }`; o resultado de sucesso é
`{ type: 'fetchCompleted', forced: boolean }`. Workspace e janela autorizados são
conferidos no IPC; o backend resolve remoto/ref do upstream e monta o mapeamento
`refs/heads/*` para `refs/remotes/<remoto>/*`. `forced` informa reescrita observada em
referência remota, sem enumerar quais refs foram reescritas. Não há Fetch automático.

O processo usa `/usr/bin/git`, remove variáveis GIT_* herdadas, define
GIT_TERMINAL_PROMPT=0 e limita transportes a SSH, HTTPS e arquivo. Nesta operação,
hooks e fsmonitor ficam desativados e alternateRefsCommand é fixado em /bin/false.
Não há recursão em submódulos nem escrita deliberada de FETCH_HEAD, commit-graph ou
manutenção automática. Isso não reproduz toda opção de uma sessão de terminal nem
impede comandos escolhidos pelas demais configurações confiáveis.

A revalidação detecta algumas mudanças de configuração local e branch/upstream, mas
não fixa includes, configuração da conta, SSH ou endpoint. Não há confirmação de
cada destino nem montagem privada de configuração no Fetch atual; as provas dessas
alternativas nas ADRs 029/043 são históricas. Autenticação e política de chave de host
ficam com Git/SSH e configuração da conta; não se copiam credenciais para o ArP.
As restrições locais de Pull/Push da ADR 022 não se aplicam automaticamente ao Fetch.

O validador preliminar recusa userinfo, query e fragmento HTTPS; em URLs SSH, recusa
separador de senha mesmo quando vazia e nomes de usuário codificados com %. Ele não
substitui controle do destino efetivamente usado pelo Git. Configurações confiáveis
podem redirecionar a conexão após essa conferência.

A saída combinada tem teto de 4 MiB e os diagnósticos redigidos até 8192 caracteres.
O limite de 120 s inclui fila e subprocessos. Erro após início pode indicar alteração;
revogação ou cancelamento não desfazem objetos ou refs já modificados. O watchdog IPC
pode solicitar cancelamento no mesmo prazo, sem distinguir a causa no código CANCELLED.

Validações registradas: T055 (ciclo de vida), T056 (feedback/teclado), T057 (sete casos
SSH e três HTTPS do serviço em loopback) e T060 (dois Fetch pela interface com SSH real
no repositório autorizado). Essas provas têm identidades e limites na evidência 012;
não demonstram HTTPS real, todas as configurações possíveis ou aceite final da US1.


## Seleção parcial · 009

O cálculo de uma prévia por linhas existe somente em memória, com limites provisórios e
recusa de combinações ambíguas perto de fim de arquivo sem newline. Ainda não há sessão de
seleção na interface, stage/unstage parcial ou escrita de índice. A [ADR 030](../decisions/030-selecao-parcial-git.md)
registra os controles e validações pendentes antes da disponibilização.

## Revalidação de confiança e revisão observada · T054

O serviço recusa geração de confiança divergente antes da execução e após espera na fila. A entrega IPC revalida respostas de sucesso; respostas mutáveis recusadas podem indicar alteração já ocorrida. Erros da operação são preservados. A revisão observada de stage/unstage é implementada separadamente pela [ADR 046 aprovada](../decisions/046-revalidacao-visao-git.md), conforme a seção seguinte.


## Stage/unstage observado · ADR 046 aprovada

O painel recebe revisão opaca no status e envia stage/unstage com essa revisão.
Mudança de arquivo, índice, HEAD, confiança, nova consulta ou reutilização causam
recusa antes da mutação e exigem atualizar e revisar. O IPC recusa as variantes
legadas sem revisão; elas permanecem apenas para chamadas Rust internas.
Captura indisponível mantém a lista de status, mas informa diagnóstico e não permite
seleção. A primeira fatia aceita até 1000 entradas, 1 MiB por arquivo e 16 MiB totais;
links e arquivos especiais impedem preparar a revisão. A revisão dura até dez minutos,
é de uso único e só autoriza caminhos presentes na visão. Essas verificações não
eliminam alterações externas depois da última conferência.


## Ciclo de vida da sincronização · T055

Fetch, Pull e Push compartilham prazo de serviço de 120 s contado antes da fila por
repositório e coletor de grupo de processos. Provas com conexões locais paradas exercitam
cancelamento, revogação e prazo integral para as três operações. Operações na mesma raiz
aguardam; outro repositório continua utilizável. Erros após iniciar a sincronização podem
indicar alteração; não há rollback presumido. O watchdog IPC solicita cancelamento ao
expirar, então o diagnóstico pode ser Cancelled ou Timeout conforme o limite observado
primeiro. Evidências e limites estão na seção T055 da evidência 012.

## Feedback e teclado · T056

Falhas de Fetch, Pull e Push preservam o aviso de possível alteração quando informado
pelo backend. Falha ao solicitar cancelamento é um alerta e mantém o indicador até
chegar o resultado real. TIMEOUT mantém o diagnóstico de prazo excedido; CANCELLED
sem solicitação local é apresentado como interrupção cuja causa pode ser cancelamento,
revogação ou limite de tempo. A interface não atribui uma causa que o contrato não informa.
Os botões nativos admitem Tab e ativação por Enter/Espaço; o foco visível usa o estilo
geral do workbench. Isso não equivale a validação de leitor de tela.


## Transportes sintéticos de Pull/Push · T058

A [fixture de loopback](../../scripts/poc/sync-loopback/README.md) validou 18 cenários
do serviço sob a ADR 022: oito SSH e dez HTTPS. Inclui avanço, conflito textual no Pull,
rejeição por divergência no Push, host desconhecido, autenticação ausente/recusada e
certificado não confiável, com conferência de refs, HEAD, índice e arquivos.
A prova usa credenciais e remotos temporários; não valida conta real, serviço externo
ou desktop por esses transportes. Não altera as permissões de configuração do projeto.
Resultados, identidade da revisão, limpeza e limites na seção T058 da
[evidência 012](../evidence/012-fedora-1-0.md).
