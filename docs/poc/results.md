# Relatório parcial da PoC ArP

Gerado em `2026-12-15T11:51:15+00:00`. Fingerprint de ambiente: `6363aecac3a38f810f2e26690b02764491bd1118538d49a4815f8136699b8075`.

## Escopo e estado

O agregado cobre os 112 casos do manifesto da matriz PHP/Laravel, a partir de 1 arquivo(s) de evidência bruta. A consolidação complementar abaixo reúne execuções offline, smokes, desempenho e limites. O relatório não é o aceite final da PoC; a decisão final aguarda o proprietário.

No escopo da matriz, 80 required passaram, 0 falharam e 0 não foram executados. Nos casos exploratórios, 8 passaram, 24 falharam e 0 não foram executados. Falhas exploratory continuam visíveis e não foram convertidas em sucesso.

Incidentes de segurança reportados na matriz: 0. O sinal de bloqueio da matriz é `false`; código de saída 0. Isso não decide o avanço da PoC inteira.

## Resultados por alvo

| Alvo                                | Required passou/falhou/não executado | Exploratory passou/falhou/não executado |
| ----------------------------------- | -----------------------------------: | --------------------------------------: |
| PHP 7.0 · `php-7.0`                 |                                4/0/0 |                                   0/0/0 |
| PHP 7.1 · `php-7.1`                 |                                4/0/0 |                                   0/0/0 |
| PHP 7.2 · `php-7.2`                 |                                4/0/0 |                                   0/0/0 |
| PHP 7.3 · `php-7.3`                 |                                4/0/0 |                                   0/0/0 |
| PHP 7.4 · `php-7.4`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.0 · `php-8.0`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.1 · `php-8.1`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.2 · `php-8.2`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.3 · `php-8.3`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.4 · `php-8.4`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.5 · `php-8.5`                 |                                4/0/0 |                                   0/0/0 |
| PHP 8.6 · `php-8.6`                 |                                4/0/0 |                                   0/0/0 |
| Laravel 6 (PHP 7.4) · `laravel-6`   |                                4/0/0 |                                   1/3/0 |
| Laravel 7 (PHP 7.4) · `laravel-7`   |                                4/0/0 |                                   1/3/0 |
| Laravel 8 (PHP 7.4) · `laravel-8`   |                                4/0/0 |                                   1/3/0 |
| Laravel 9 (PHP 8.2) · `laravel-9`   |                                4/0/0 |                                   1/3/0 |
| Laravel 10 (PHP 8.3) · `laravel-10` |                                4/0/0 |                                   1/3/0 |
| Laravel 11 (PHP 8.4) · `laravel-11` |                                4/0/0 |                                   1/3/0 |
| Laravel 12 (PHP 8.5) · `laravel-12` |                                4/0/0 |                                   1/3/0 |
| Laravel 13 (PHP 8.5) · `laravel-13` |                                4/0/0 |                                   1/3/0 |

## Falhas observadas

Os valores completos `expected`/`actual` permanecem no JSON vinculado; abaixo está o resumo por caso.

| Alvo         | Caso                  | Classe      | Esperado                                  | Observado                                                             | Evidência                    |
| ------------ | --------------------- | ----------- | ----------------------------------------- | --------------------------------------------------------------------- | ---------------------------- |
| `laravel-6`  | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-6`  | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-6`  | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-7`  | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-7`  | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-7`  | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-8`  | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-8`  | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-8`  | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-9`  | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-9`  | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-9`  | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-10` | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-10` | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-10` | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-11` | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-11` | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-11` | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-12` | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-12` | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-12` | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |
| `laravel-13` | `eloquent-completion` | exploratory | Resultado esperado inclui published.      | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-13` | `eloquent-definition` | exploratory | Resultado esperado inclui src/Post.php.   | []                                                                    | `docs/poc/evidence/us2.json` |
| `laravel-13` | `facade-definition`   | exploratory | Resultado esperado inclui Repository.php. | ["vendor/laravel/framework/src/Illuminate/Support/Facades/Cache.php"] | `docs/poc/evidence/us2.json` |

## Casos não executados nesta matriz

Nenhum caso do manifesto ficou `not_run` neste conjunto de evidências.

## Consolidação complementar da PoC

- **Matriz PHP/Laravel offline — `partial`:** Execução inicial: 78 required passaram e 2 ficaram not_run; exploratory: 7 passaram, 21 falharam e 4 ficaram not_run. O retry Laravel 11 aprovou os 4 required e manteve 1 exploratory aprovado e 3 falhos. Contando o retry somente para os 6 casos originalmente not_run, o conjunto registra 80/80 required aprovados, 8/32 exploratory aprovados e 24/32 falhos. Os 6 not_run originais permanecem preservados no JSON inicial. Evidências: [`offline/README.md`](offline/README.md), [`offline/us2-offline-20261208.json`](offline/us2-offline-20261208.json), [`offline/us2-offline-laravel11-retry.json`](offline/us2-offline-laravel11-retry.json).
- **Smokes desktop e superfícies — `complete`:** T047 cobriu release, IPC, editor, terminal, busca, IA mock, Git local/sync/comparação, LSP, dois workspaces e teardown por testes dedicados. Em 2026-12-11 passaram comparação Git e morte abrupta em fixtures novas; a suíte desktop padrão passou em 13 specs, com 5 testes executados e 8 condicionais ignorados. IME CJK, fechar janela suja/recuperar buffer e seletor nativo nesta retomada permanecem not_run e estão discriminados na evidência. Evidências: [`evidence/desktop.md`](evidence/desktop.md), [`evidence/git-isolation.md`](evidence/git-isolation.md), [`evidence/quality.md`](evidence/quality.md).
- **Comparação Git isolada — `complete`:** G02 e I01-I07 foram aceitas dentro do escopo documentado. Cobertura inclui SHA-1/SHA-256, criação/remoção, HEAD sem commit, vazio/ausente, conflitos, checksum de índice, montagem cruzada, hardlink autorizado, symlink concorrente, ENOSPC real em tmpfs, limites, cleanup, tempos/bytes de snapshot e primeira página, e RSS/PSS amostrados do PID exato do auxiliar. A memória é o maior valor observado nas amostras, não high-water mark do kernel; o escopo continua limitado ao Linux x86-64/Landlock e não cobre outras operações Git nem terminal. Evidências: [`evidence/git-isolation.md`](evidence/git-isolation.md), [`evidence/git-history.md`](evidence/git-history.md).
- **Medições de desempenho — `partial`:** Há seis coletas ArP sem projeto, mas o sinal de janela pronta ficou ausente; elas não sustentam startup confiável. Tempos/bytes de cópia Git e RSS/PSS amostrados do auxiliar estão documentados. Medições representativas de memória da aplicação em projeto continuam indisponíveis. O proprietário dispensou a comparação com PhpStorm, portanto não há alegação comparativa. Evidências: [`offline/performance-no-project-20261208.json`](offline/performance-no-project-20261208.json), [`evidence/git-isolation.md`](evidence/git-isolation.md), [`evidence/quality.md`](evidence/quality.md).
- **G05: branches locais e comparação de commits — `complete` no escopo aceito:** G05.1-G05.4 passaram em regressões backend, unitárias e fixture desktop. G05.5 passou em SHA-1/SHA-256, invalidação por worktree/índice/HEAD, cancelamento, autorização IPC, recusa segura de add/add, delete/modify, rename/modify, binário, UTF-8 inválido, symlink, symlink-pai com sentinel externo, gitlink/submódulo e excesso de tamanho, failpoints em seis limites duráveis, erros injetados antes de cada gravação/sincronização instrumentada, recuperação após saída abrupta de processo filho e testes de processo concorrente. Uma alteração externa durante a confirmação foi preservada e a recuperação recusou sobrescrevê-la; um `git add` concorrente falhou de forma limpa enquanto ArP mantinha o `index.lock`. Limitações aceitas pelo proprietário em 2026-12-16: a injeção não simula escrita parcial do kernel, falhas reais de hardware/fsync, SIGKILL aleatório dentro de syscalls, disputa de index.lock entre processos ArP ou todas as interleavings concorrentes. Evidências: [`evidence/git-branches.md`](evidence/git-branches.md), [`evidence/git-branch-mutations.md`](evidence/git-branch-mutations.md), [`evidence/git-conflict-resolution.md`](evidence/git-conflict-resolution.md).
- **Decisão do proprietário e próximo incremento Git — `complete`:** T050 e ADRs 012/013 foram aceitas pelo proprietário em 2026-12-14. G05.5 foi aceita pelo proprietário em 2026-12-16 dentro do escopo da ADR 013; ver limites aceitos na evidência. Evidências: [`decision.md`](decision.md), [`evidence/git-branches.md`](evidence/git-branches.md), [`evidence/git-branch-mutations.md`](evidence/git-branch-mutations.md), [`evidence/git-conflict-resolution.md`](evidence/git-conflict-resolution.md).

## Evidências fora da matriz LSP

- Versões e limites: a matriz foi executada com Phpactor 2026.11.22.0 e runtime PHP 8.4.1; os alvos PHP 7.0–8.6 representam análise por alvo, não execução de cada runtime. PHP 8.6 é somente alvo de análise. Veja o registro detalhado em [evidência US2](evidence/us2.md).
- US1 e desktop: itens ainda não executados estão listados em [desktop](evidence/desktop.md) e [US1](evidence/us1.md).
- US4: regressões de caminhos e cofre foram executadas e registradas em [evidência US4](evidence/us4.md).
- US3 e US5: serviços e integrações estão implementados; smokes e limitações por superfície constam nas evidências vinculadas.
- Desempenho: não usar medições parciais como comparação; o proprietário dispensou a comparação com PhpStorm.

## Fonte e decisão

JSON estruturado: [`results.json`](results.json). Fontes agregadas: `docs/poc/evidence/us2.json`
A evidência não recomenda avanço automaticamente. O histórico da decisão e o estado de revisão estão em [decision.md](decision.md).
