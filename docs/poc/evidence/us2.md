# Evidência US2 — Phpactor LSP e matriz PHP/Laravel

**Atualização posterior em 2026-12-08:** na WebView release, diagnóstico e navegação F12
passaram offline após registrar as contribuições Monaco e converter respostas de definição e
referências para URIs `arp://` autorizadas. Um teste nativo isolado também confirmou que uma
janela não inicia análise do workspace da outra e que os canais recebem seus próprios IDs.
O seletor dessas execuções foi simulado; limites e tentativas estão em [desktop](desktop.md).

**Execução inicial**: 2026-12-02; rechecagens de readiness: 2026-12-03. Resultado por caso em
[us2.json](us2.json). PHAR Phpactor
[2026.11.22.0 oficial](https://github.com/phpactor/phpactor/releases/tag/2026.11.22.0); SHA-256
conferido com o digest publicado: `1ae84e18348754a94ad28b14d3ec341aded0d2c082be61e155bc33fc42690659`.
Runtime: PHP 8.4.1, com `mbstring`, `posix` e `tokenizer`. O PHP-alvo foi definido por alvo no
`initialize` LSP. As oito instalações `composer install` usaram `--no-scripts`, `--no-plugins`,
cache local e `COMPOSER_DISABLE_NETWORK=1`, em cópias temporárias das fixtures; nenhum `vendor/`
foi adicionado às fixtures versionadas.

O runner [run-language-matrix.py](../../../scripts/poc/run-language-matrix.py) executou o PHAR
por stdio LSP, com estado XDG isolado por alvo e processos encerrados ao final. A primeira rodada
usou uma espera fixa de 1 s e registrou completion vazio em 16 alvos. Sondas controladas mostraram
resultados vazios durante a indexação e `message` depois de aguardar: PHP 8.4/8.6 passou com 3 s;
Laravel 6/13 passou com 10 s; Laravel 12 passou na confirmação com 20 s. Por isso a janela padrão
do runner foi aumentada para 20 s e o Laravel 12 foi rechecado; as confirmações e o resultado da
rodada inicial estão preservados em `us2.json`.

Foram consultados os quatro casos required e quatro exploratórios em cada alvo Laravel: 112
registros, 80 required e 32 exploratory; nenhum ficou `not_run`. A evidência valida diretamente o
Phpactor com as fixtures, não o fluxo completo de Tauri IPC nem a interação visual com Monaco.

## Resumo por alvo

| Alvo       |           Required |          Exploratory |
| ---------- | -----------------: | -------------------: |
| PHP 7.0    | 4 passou, 0 falhou |                    — |
| PHP 7.1    | 4 passou, 0 falhou |                    — |
| PHP 7.2    | 4 passou, 0 falhou |                    — |
| PHP 7.3    | 4 passou, 0 falhou |                    — |
| PHP 7.4    | 4 passou, 0 falhou |                    — |
| PHP 8.0    | 4 passou, 0 falhou |                    — |
| PHP 8.1    | 4 passou, 0 falhou |                    — |
| PHP 8.2    | 4 passou, 0 falhou |                    — |
| PHP 8.3    | 4 passou, 0 falhou |                    — |
| PHP 8.4    | 4 passou, 0 falhou |                    — |
| PHP 8.5    | 4 passou, 0 falhou |                    — |
| PHP 8.6    | 4 passou, 0 falhou |                    — |
| Laravel 6  | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 7  | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 8  | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 9  | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 10 | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 11 | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 12 | 4 passou, 0 falhou | 1 passou, 3 falharam |
| Laravel 13 | 4 passou, 0 falhou | 1 passou, 3 falharam |

## Esperado, observado e limitações

- **Definition**: passou em 20/20; destinos apontaram para `src/Greeting.php`.
- **References**: passou em 20/20; encontrou as duas chamadas em `first.php` e `second.php`, sem
  incluir a declaração.
- **Diagnostics**: passou em 20/20; o template com parêntese aberto gerou diagnóstico de erro.
- **Completion required**: passou em 20/20 depois de controlar a espera da indexação. A falha
  inicial em 16 alvos era transitória: a consulta de método retornava lista vazia antes de o índice
  estar pronto; após a espera adequada, a mesma consulta retornou `message`. O alvo Laravel 12
  precisou de rechecagem com 20 s de readiness.
- **Eloquent completion/definition**: falharam em 16/16 casos exploratórios; não houve sugestão
  `published` nem destino para `scopePublished`.
- **Facade completion**: passou em 8/8; a lista incluiu `get`.
- **Facade definition**: falhou em 8/8; o destino foi a própria classe proxy
  `Illuminate/Support/Facades/Cache.php`, não `Illuminate/Cache/Repository.php::get`.

Total: 88 casos passaram e 24 falharam (80/80 required e 8/32 exploratórios passaram). As falhas
restantes são exploratórias e estão documentadas; o gate required foi resolvido. A execução e os
valores `expected`/`actual` por caso, incluindo a primeira rodada e as rechecagens, estão no JSON
vinculado acima.

Para repetir, primeiro prepare uma cópia temporária de `fixtures/`, instale as oito dependências
Laravel nessa cópia com Composer sem scripts/plugins e offline conforme
[fixtures/README.md](../../../fixtures/README.md), e execute:

```bash
python3 scripts/poc/run-language-matrix.py \
  --fixtures /caminho/para/copia/fixtures \
  --phpactor "$HOME/.local/share/arp/tools/phpactor/2026.11.22.0/phpactor.phar" \
  --output docs/poc/evidence/us2.json
```
