# Terminal, comparação e Git — plano de execução

Pedido do proprietário em 2026-12-08: priorizar terminal e comparação de arquivos e planejar
funções de Git inspiradas no GitKraken. A comparação de desempenho com PhpStorm foi dispensada.
T047/T048 foram concluídas com limitações registradas; T050 foi aceita em 2026-12-14.

## Trabalho paralelo atual

- [x] A01 [P] Ampliar `src/modules/terminal/TerminalPanel.vue` para múltiplas sessões em abas,
  mantendo isolamento, limite de quatro sessões, teardown e regressões em `tests/unit/terminal.spec.ts`.
- [x] A02 [P] Implementar comparação somente leitura entre dois arquivos autorizados do mesmo
  workspace em `src/modules/editor/EditorPanel.vue`, usando `file_read` e Monaco; testar erros,
  resultados obsoletos e descarte de modelos em `tests/unit/editor.spec.ts`.
- [x] A03 Integrar os resultados de A01/A02, executar verificações frontend e desktop em fixtures
  e registrar evidência e limitações em `docs/poc/evidence/` e `CHANGELOG.md`.
- [x] A04 Regressões de encerramento abrupto do analisador passaram em fixture descartável; T047/T048 consolidadas. T050 foi aceita pelo proprietário em 2026-12-14.
  em `specs/001-poc-fedora/tasks.md`, preservando a decisão final do proprietário.

## Próximos incrementos Git

- [x] G01 Especificar contrato de leitura limitada de versões Git por arquivo, tratamento de
  caminhos, arquivos ausentes/binários e concorrência; proposta em
  `docs/decisions/009-git-file-comparison.md`, aprovada em 2026-12-08.
- [x] G02 Implementar diff staged/unstaged por arquivo e visual lado a lado; aceite completo dentro do escopo e das condições documentadas em I01–I07.
  usando Monaco; validar em repositórios descartáveis, com testes de autorização e integridade.
- [x] G03 Organizar arquivos staged/unstaged em `src/modules/git/GitPanel.vue`, com acesso ao diff
  e estados de erro; verificar seleção e atualização após operações.
- [x] G04 Implementar histórico paginado e grafo de commits somente leitura, com limites de saída
  e cancelamento; [ADR 011](../decisions/011-git-history.md) e
  [evidência](../poc/evidence/git-history.md), incluindo RSS/PSS amostrados do auxiliar.
- [x] G05.1 Criar regressões backend e IPC para enumeração de branches locais e comparação de
  commits escolhidos por identificadores opacos; cobrir commits não alcançáveis, HEAD alterado,
  paginação, SHA-1/SHA-256 e campos/ref/OID arbitrários. A autorização por janela é verificada no
  serviço e na entrega IPC; cobertura desktop exercita revogação em G05.3.
- [x] G05.2 Implementar consultas fechadas no snapshot Git isolado, sessões de identificadores
  vinculadas a janela/workspace/geração de confiança, respostas paginadas e erros estruturados.
  Inclui paginação de 50 arquivos, cursor de uso único, até 4.096 arquivos e arquivos de texto por
  IDs opacos. A primeira interface compara as pontas das branches locais.
- [x] G05.3 Integrar seletor de branches e comparação de commits somente leitura ao painel Git;
  fixture desktop validou merge, arquivos adicionados/removidos/renomeados, ref obsoleta,
  atualização da sessão, revogação de confiança e integridade de HEAD/índice.
- [x] G05.4 Criar branch local de base opaca sem mover HEAD; trocar somente após prévia/confirmação,
  worktree limpo e revalidação de HEAD, refs, status e confiança. Criação preserva alterações locais
  ordinárias; conflito/operação em andamento é recusado. Sem stash, descarte, force ou hooks na troca.
  Cobertura backend, UI e fixture desktop em [evidência G05.4](../poc/evidence/git-branch-mutations.md).
- [x] G05.5 Implementar resolução de conflitos simples de texto com prévia, confirmação explícita e journal privado
  recuperável; [ADR 013 aprovada em 2026-12-14](../decisions/013-git-conflict-resolution.md).
  Fixture desktop, regressões backend e testes unitários: [evidência](../poc/evidence/git-conflict-resolution.md).
  Implementação restrita a estágios base/ours/theirs em arquivo UTF-8 regular; outros tipos são recusados.
  Validação abrangente de aceite permanece parcial, conforme a evidência.

G01–G05 são independentes do remoto real: a PoC atual usa apenas remoto local de demonstração.
Não há autorização implícita para copiar código proprietário ou executar operações em projetos reais.
Os agentes atuais têm arquivos separados; integração e testes finais pertencem ao coordenador.

## Aceite do isolamento de G02 — ADR 010 aprovada em 2026-12-09

A autorização inclui implementação com agentes. Os itens abaixo continuam abertos até existir
evidência executada; preparar um teste ou aprovar uma ADR não equivale a passar no aceite.

- [x] I01 Documentar a representação copiada de `.git`, formatos de índice/objetos/ref aceitos,
  configuração sintetizada, runtime Fedora permitido e valores de bytes, arquivos, descritores,
  tempo e espaço temporário. Recusar alternates, worktrees, split index, reftable, extensões não
  verificadas e componentes necessários que não possam ser copiados com segurança.
- [x] I02 Exercitar SHA-1 e SHA-256 quando disponível, HEAD/índice/disco, staged e unstaged no
  mesmo arquivo, novos/removidos, vazio, sem commit inicial e intent-to-add. Conferir textos,
  identidade das revisões, ausência distinta de vazio, BOM/EOL e integridade byte a byte do índice
  e do arquivo em disco. Cobrir espaços, Unicode, `:`, newline e prefixos de opções/pathspec.
- [x] I03 Usar sentinelas fictícias externas para symlinks em `.git`, refs, objetos e arquivo;
  alternates absolutos/relativos, includes, refs/replace, entradas especiais, montagens e trocas
  concorrentes. Aceitar apenas o inode de hardlink já exposto por nome regular autorizado;
  nenhum caminho externo ou conteúdo de sentinela pode ser devolvido.
- [x] I04 Validar Landlock real, indisponibilidade/ABI insuficiente, descritores herdados, leitura
  fora da lista, escrita e helper. Verificar ambiente limpo, argumentos internos e coleta do
  auxiliar. Registrar separadamente limites de filesystem, rede e arquivos de runtime permitidos.
- [x] I05 Exercitar cancelamento na fila, cópia e Git, deadline, bytes/arquivos excedidos,
  corrupção, binário/UTF-8 inválido, limite final JSON de 1 MiB, disco cheio e limpeza falha.
  Verificar erro sem resultado parcial, ausência de filhos residuais e recuperação de cópias
  privadas após encerramento abrupto sem remover arquivos de outras sessões.
- [x] I06 Executar `tests/desktop/git-file-comparison.spec.ts` somente com backend pronto e
  build de produção, D-Bus privado e fixture descartável. O executor com namespaces recusou
  isolamento; o cenário normal Fedora passou com seletor simulado. Confirmar
  os quatro lados, edição recusada nos dois painéis, troca staged/unstaged, fechamento,
  revogação de confiança e reabertura sem resultado antigo. Cancelamento em andamento e respostas
  atrasadas também exigem regressões determinísticas de serviço/componente; o smoke não as prova.
- [x] I07 Medir fixtures pequenas e grandes: tamanho/bytes e tempo de snapshot e primeira página,
  mais RSS/PSS amostrados do PID exato do auxiliar durante a leitura. Consolidar condições e
  resolução limitada da amostragem nas evidências; G03–G05 e aceite T050 permanecem separados.

G02 foi aceita dentro das condições documentadas em `docs/poc/evidence/git-isolation.md`.
I02/I03/I05 foram concluídas em 2026-12-11; I07 foi concluída em 2026-12-14 com tempos,
bytes do snapshot e primeira página, e RSS/PSS amostrados diretamente do PID do auxiliar. A
amostragem é exploratória e registra o maior valor observado, não o high-water mark do kernel.
As limitações de plataforma e de escopo continuam aplicáveis; isso não constitui prova de
isolamento universal nem amplia a cobertura para outras operações Git ou para o terminal.

Em A03, typecheck, lint, Prettier e 36 testes frontend passaram (1 todo preexistente); build
de produção passou. `tests/desktop/terminal-comparison.spec.ts` passou em demonstração isolada,
com seletor simulado: abriu comparação e duas sessões de terminal e fechou o workspace. Esse
smoke não verifica exaustivamente conteúdo visual, digitação, resize ou clipboard das duas abas.
