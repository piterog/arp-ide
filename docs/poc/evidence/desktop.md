# Smoke desktop — T047 executada com limitações registradas

## Retomada — 2026-12-11

- `language-crash.spec.ts` passou no release (1 teste) com analisador Python e descendente
  descartáveis, fixture em `/tmp`, D-Bus privado e seletor simulado. O teste confirmou a
  identidade do ArP, enviou SIGKILL ao PID verificado e observou os dois processos desaparecerem.
- `git-file-comparison.spec.ts` passou no release (1 teste), verificando comparação staged e
  unstaged, somente leitura, integridade de HEAD/índice/arquivo, revogação, reabertura e fechamento.
- `CARGO_NET_OFFLINE=true npm run test:desktop` passou com exit 0 após recompilar o release:
  13 arquivos spec, 5 casos executados e aprovados; 8 casos condicionais ficaram ignorados por
  ausência de sessão/fixtures. O teste de segurança registrou a recusa ACL esperada na janela
  secundária. O Vite repetiu o aviso de chunk Monaco acima de 500 kB.
- Ambos usaram WebKit real; logs de AT-SPI/permissão e fallback do scroll foram registrados,
  sem falhas. Usaram fixture descartável e D-Bus privado com portal simulado; a rede não foi
  isolada nesta retomada. Com a cobertura desktop por superfície registrada nesta página, T047
  está concluída; cenários não executados ficam identificados abaixo.

## Validação automatizada posterior — 2026-12-08

- Com release e rede isolada, `language-channel.spec.ts` passou (F12 levou à definição e o
  diagnóstico de erro sintático chegou à UI), após corrigir registro dos comandos Monaco e
  normalização das URIs de resposta. A versão anterior da navegação falhou, como registrado abaixo.
- `language-isolation.spec.ts` passou: dois workspaces, canais de diagnóstico separados e
  tentativa de iniciar análise de outro workspace recusada com `UNAUTHORIZED`.
- `two-workspaces.spec.ts` passou com dois terminais simultâneos e diagnósticos distintos;
  `git-sync.spec.ts` passou em commit, push e pull sobre bare remoto descartável; `poc.spec.ts`
  passou no smoke integrado. Os testes usaram portal de seleção simulado em D-Bus privado;
  seleção nativa real havia sido exercitada anteriormente. Logs de a11y/GVfs indisponíveis no
  D-Bus isolado foram observados e não impediram esses cenários.
- Em falhas de testes anteriores, 11 processos Phpactor ficaram órfãos e foram identificados e
  encerrados por pidfd somente após conferir comandos e cwd das demonstrações. Isso manteve T047
  aberta; à época, a correção de encerramento inesperado aguardava a ADR 007. Ela foi aprovada e
  implementada depois, com regressão release repetida nesta retomada.
  O executor de teste passou a usar namespace PID descartável: uma falha intencional por pasta
  divergente terminou com exit 1 esperado e nenhuma instância Phpactor das duas demonstrações
  remanescente. Isso limita apenas a infraestrutura de testes e não corrige a aplicação.

## Offline — 2026-12-08

O smoke integrado ampliado passou com exit 0 (1 teste, 23,1 s) numa demonstração nova em
namespace de rede com apenas loopback. Incluiu edição/save, colagem Unicode simulada,
terminal, busca, Git local e IA mock; não exercitou navegação LSP ou pull/push pela UI.
O seletor nativo foi operado pelo proprietário. A duração inclui interação e não é benchmark.
O namespace foi criado com `unshare --user --map-current-user --keep-caps --net`, loopback
ativado com `ip link set lo up` e capacidades removidas antes de iniciar o driver com
`setpriv --bounding-set=-all --inh-caps=-all --ambient-caps=-all`. A mesma configuração
reproduzida mostrou somente `lo`. Isso resolveu o erro anterior: bwrap recusava capacidades
inesperadas no processo filho. Não se alterou a rede global.

Teste adicional de duas janelas em `tests/desktop/two-workspaces.spec.ts` passou em
2026-12-08: 1 teste, exit 0, duas demonstrações distintas, ambos os terminais ativos e segundo
terminal funcionando depois do fechamento do primeiro workspace. Duração 44,6 s inclui seleção
humana. Não valida LSP ou todos os demais cenários da T047.

Histórico das tentativas anteriores:
Tentativas iniciais falharam na conferência da sentinela por seleção de pasta diferente.
Depois, os dois workspaces distintos abriram, ambos os terminais responderam e o primeiro
workspace foi fechado. O segundo terminal executou comando após o fechamento, mas o teste
falhou porque a digitação WebDriver perdeu uma letra: observou `SECOND_STIL_ACTIVE` em vez
de `SECOND_STILL_ACTIVE`. A asserção foi ajustada para conferir saída produzida por argumentos
separados; a execução corrigida passou conforme acima. O status de análise PHP indicou
indisponibilidade. Uma sonda independente na janela principal recebeu `Command
plugin:event|listen not allowed by ACL`; o editor registra esse listener antes de iniciar o
analisador. A proposta de correção aguarda aprovação na [ADR 006](../../decisions/006-language-events.md).
A navegação PHP pela interface e offline segue pendente.

Após aprovação inicial da ADR 006, revisão do código Tauri 2.13.0 identificou que eventos
globais alcançam outras WebViews e listeners `Any` também recebem `emit_to` direcionado.
Nenhuma permissão foi habilitada. O proprietário aprovou a revisão e foi implementado canal
IPC tipado. O release compilou; o teste nativo offline de diagnósticos passou posteriormente,
conforme abaixo. O isolamento de notificações entre janelas ainda aguarda evidência.
Na primeira tentativa do novo roteiro, a validação parou por erro do próprio teste: tentou
selecionar outro arquivo sem fechar o anterior. O roteiro foi corrigido; a repetição ficou
aguardando seleção nativa e foi encerrada sem resultado. Não se trata de teste LSP aprovado.

Em 2026-12-08, após corrigir o roteiro (fechamento do arquivo e leitura do texto da UI),
`tests/desktop/language-channel.spec.ts` passou em rede isolada: 1 teste, exit 0. Abriu a
demonstração, iniciou o Phpactor após confiança e recebeu na interface diagnóstico de um PHP
com erro sintático, via canal IPC. Não valida navegação/definição nem isolamento entre janelas.
As tentativas anteriores falharam em verificações de abertura do próprio roteiro, antes da
validação LSP. Duração de 44,8 s inclui seleção humana e não é medição de desempenho.
O teste de duas janelas foi ampliado para comparar diagnósticos distintos por workspace;
a execução foi interrompida aguardando a primeira seleção e não forneceu resultado.

## Retomada em 2026-12-08

O proprietário selecionou a demonstração descartável `/tmp/arp-poc-validation-v67kto2_/repo`.
O smoke integrado ampliado passou na sessão normal: 1 teste, 0 falhas, exit 0. Incluiu
colagem Unicode simulada, Ctrl+S, BOM/CRLF, posição das linhas, bloqueio de script inline,
terminal, busca, Git local, IA mock e coleta do filho do terminal. Evidências de layout:
`editor-layout-native.json` e `editor-layout-native.png`. A duração de 11,7 s não é benchmark.

A tentativa anterior em namespace de rede isolado falhou antes de criar a sessão WebDriver:
o carregador SVG do GTK/glycin encerrou antecipadamente e o processo GTK abortou; a sessão
expirou, exit 1. O fluxo offline não foi exercitado. A causa específica da falha do carregador
não foi estabelecida. Depois das duas execuções não havia processos arp-poc, tauri-driver ou
WebKitWebDriver encontrados. À época, T047 permanecia aberta para cenários adicionais, incluindo
duas janelas com ferramentas simultâneas e sincronização pela UI; execuções posteriores estão
registradas acima.

Última rodada: 2026-12-07, após corrigir as dependências apontadas pela auditoria Rust.
Ambiente: Fedora 45, Wayland/WebKitGTK, Tauri 2, tauri-driver 2.2.0 local.

## Executado

`CARGO_NET_OFFLINE=true npm run test:desktop` recompilou o binário release com lockfile e concluiu
com exit 0 e quatro testes aprovados: renderização inicial, probe real do cofre com retorno
somente de status, recusa do probe pela ACL da janela secundária e abertura/fechamento da
segunda janela sem afetar a principal. O teste `poc.spec.ts` ficou ignorado por ausência de
`ARP_DESKTOP_SESSION`. A contagem do runner por arquivos não equivale a cinco casos executados.

```text
launch.spec.ts: 1 passing
poc.spec.ts: 1 skipped
security.spec.ts: 2 passing
windows.spec.ts: 1 passing
```

O driver registrou uma conexão recusada transitória durante o startup e o erro ACL esperado
pelo teste negativo. Os testes concluíram. O Vite emitiu aviso de chunks grandes do Monaco.
Cargo offline verifica uso de crates em cache; não equivale a desligar a rede da WebView ou a
executar a matriz funcional offline completa da T048.

## Fluxo integrado executado — 2026-12-07

Com o proprietário disponível para o diálogo nativo, foi preparada uma nova demonstração em
`/tmp/arp-poc-validation-u3xf8ll4/repo`. O comando abaixo passou com exit 0: **1 teste integrado
aprovado, 0 ignorados**, duração do caso 23,2 s, incluindo a seleção humana. Essa duração não é
benchmark de startup ou latência.

```bash
ARP_DESKTOP_SESSION=/tmp/arp-poc-validation-u3xf8ll4/session.json \
ARP_PHP_RUNTIME=$HOME/.config/herd-lite/bin/php \
ARP_PHP_ACTOR=$HOME/.local/share/arp/tools/phpactor/2026.11.22.0/phpactor.phar \
  npx wdio run tests/desktop/wdio.conf.ts --spec tests/desktop/poc.spec.ts
```

O sentinela único foi conferido antes de editar. Foram exercitados na WebView real: edição/save
do PHP com BOM/CRLF preservados byte a byte; comando no xterm; processo em background; busca e
navegação por resultado; status e diff Git; preview staged sem o segredo fictício de `.env`;
geração mock; alteração real do índice invalidando geração sem apagar título editado;
commit exclusivamente local; fechamento do workspace e ausência do PID do filho do terminal.
As asserções passaram. O driver manteve o aviso transitório de conexão recusada no startup.

Conferência posterior no disco: BOM presente, somente CRLF, edição adicionada persistida e
SHA-256 `8577d225b135237ae3c09130ecdcf337855dccf0bd0a3e7421f8eef555d5a7fd` no arquivo PHP.
Commit local `730a447b9ce15190e062ab613efa6b19fb0d87ce`; PID registrado pelo terminal ausente.

O smoke básico de quatro casos e este caso integrado passaram em execuções separadas sobre o
mesmo release. IME/clipboard, crash recovery, sincronização pela UI e ferramentas simultâneas em
duas janelas ainda não estão cobertos por esse resultado. Uma janela manual foi aberta com
perfil XDG privado na mesma demonstração para prosseguir com T018.

## Preparação reproduzível

`scripts/poc/prepare-manual-demo.py` prepara repositório e remoto bare descartáveis em `/tmp`,
sem hooks herdados, identidade Git fictícia e configuração isolada. Inclui PHP Unicode com
BOM/CRLF, mudanças staged e `.env` contendo somente segredo fictício para conferir exclusão.
O script foi executado com sucesso, e `py_compile` passou.

`tests/desktop/poc.spec.ts` aguarda a seleção nativa da pasta pelo proprietário. Antes de
qualquer mutação, exige que o editor mostre o sentinela único da demonstração. Para repetir,
gerar uma demonstração nova, pois o caso executa um commit e modifica o índice local.

Para reproduzir a preparação:

```bash
python3 scripts/poc/prepare-manual-demo.py
# Copiar o caminho session.json retornado e selecionar a pasta repo no diálogo quando solicitado.
ARP_DESKTOP_SESSION=/tmp/arp-poc-validation-EXEMPLO/session.json \
ARP_PHP_RUNTIME=/caminho/absoluto/php \
ARP_PHP_ACTOR=/caminho/absoluto/phpactor.phar \
  npx wdio run tests/desktop/wdio.conf.ts --spec tests/desktop/poc.spec.ts
```

O binário precisa estar atualizado pelo build Tauri antes desse comando. Os caminhos PHP/PHAR
são necessários quando as ferramentas não estão no ambiente reduzido do processo ou quando o
perfil XDG temporário do WebDriver oculta a instalação padrão. Não alteram o PHP padrão do host.

## Não executado

| Cenário | Estado / dependência |
| --- | --- |
| Composição IME CJK | `not_run`; acentos e colagem CJK/emoji foram observados, mas conversão por IME CJK não foi exercitada. Ver [us1.md](us1.md). |
| Fechar janela nativa com buffer sujo e recuperar buffer após crash | `not_run` no desktop; backend e componentes têm regressões próprias. O teste de SIGKILL desta retomada valida coleta do analisador e descendente, não recuperação do buffer. |
| Seletor nativo do portal nesta retomada | `not_run`; as novas regressões usaram portal simulado. Seleção real foi exercitada anteriormente pelo proprietário. |
| Fluxo offline com todas as superfícies e LSP/navegação | parcial; houve smoke integrado offline, mas não cobre cada função e tela. Ver seção Offline e limitações de [us1.md](us1.md). |

T047 foi executada como conjunto de smokes desktop e integrações por superfície: janela/ACL,
editor, terminal, busca, IA mock, Git local/sincronização/comparação, LSP, encerramento de
processos e dois workspaces com terminais e diagnósticos isolados. Em 2026-12-11, comparação Git
e morte abrupta passaram no release; a rodada padrão passou com 5 casos e 8 cenários condicionais
ignorados por falta de variáveis de sessão. As limitações permanecem explícitas na tabela acima;
elas não são reportadas como aprovadas.

O WebDriver controla a WebView; `xdotool`/`wmctrl` disponíveis não controlam o seletor Wayland
nesta sessão. A correção de CSP para o layout Monaco foi aprovada na ADR 005, aplicada e
reconfirmada visualmente pelo proprietário. Detalhes das tentativas anteriores em
[editor-layout.md](editor-layout.md).
a janela usa perfil privado em `/tmp/arp-poc-validation-u3xf8ll4/manual-profile`.
`manual.txt` preserva BOM/CRLF; `large.txt` tem 8.100.000 bytes, 100.000 linhas e SHA-256
`139263b8eff082672cada149d36a43b43f4ee92cce2cf9732ced337e51f73939`.

Para preparar a futura execução funcional offline sem desligar a conectividade global, foi
verificada a disponibilidade de namespaces locais: `unshare --user --map-current-user --keep-caps
--net /usr/bin/ip link set lo up` concluiu com exit 0 em um filho descartável. Isso verifica apenas
o pré-requisito de isolamento de rede; o smoke funcional offline ainda não foi executado.
