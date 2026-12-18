# Git

Git CLI com cwd de repositório validado e argumentos separados. Status estável (porcelain), diff staged/unstaged, visualização lado a lado Monaco, stage/unstage, commit, pull/push/fetch, branches, histórico básico. Reutilizar autenticação do sistema (SSH/credential helper), mostrar erros e conflitos, nunca registrar credenciais. Descarte e operações destrutivas com confirmação; sem force push automático. Commit & push deve relatar sucesso parcial caso push falhe. Operações serializadas por repo quando necessário. IA recebe apenas diff autorizado e regras do projeto (AI.md). Testar com repos locais temporários e remote bare de fixture.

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
