# Preparação Composer das fixtures — T019

**Data**: 2026-12-02. Escopo: 20 projetos estáticos de análise; nenhum runtime PHP antigo foi
instalado ou executado.

## Preparação e integridade

- Host: PHP 8.4.1 e Composer 2.8.12. Os `config.platform.php` simulam a versão-alvo somente na
  resolução; não comprovam execução nesse runtime.
- Foram gerados 12 projetos PHP sem dependências de terceiros e oito projetos que exigem apenas o
  pacote oficial `laravel/framework`, com patch exato por major. Composer marcou todos os locks
  válidos. O manifesto mantém caminho, contagem de pacotes e SHA-256 de cada `composer.lock`.
- Os 20 `composer update --no-install` e os 20 `composer install --download-only` terminaram com
  código 0. `composer validate` terminou com código 0 em 20/20, com avisos visíveis: falta licença
  declarada nos projetos e o pin exato do framework é intencional para reproduzir versões.
- Scripts e plugins ficaram desabilitados em todas as operações. `COMPOSER_AUTH` e `COMPOSER` foram
  removidos do ambiente dos comandos. Não foi executado Artisan, servidor web, banco, IDE Helper,
  stubs ou código da aplicação.
- O cache temporário foi preparado em `/tmp/arp-poc-composer.Butt4tjX` (35 MiB no fim desta etapa).
  Com `COMPOSER_DISABLE_NETWORK=1`, oito instalações temporárias limpas, uma por Laravel, passaram
  usando somente esse cache. `vendor/` não foi criado nas fixtures versionadas.

As versões fixadas foram as disponíveis no índice Composer/Packagist no momento da resolução:

| Fixture    | PHP-alvo | Laravel fixado | Pacotes no lock | `composer audit`                                          |
| ---------- | -------: | -------------: | --------------: | --------------------------------------------------------- |
| laravel-6  |      7.4 |        6.20.45 |              48 | exit 3; 31 advisories em 7 pacotes; 2 pacotes abandonados |
| laravel-7  |      7.4 |         7.30.7 |              51 | exit 3; 17 advisories em 3 pacotes; 1 abandonado          |
| laravel-8  |      7.4 |        8.83.29 |              57 | exit 3; 7 advisories em 2 pacotes; 1 abandonado           |
| laravel-9  |      8.2 |        9.52.24 |              60 | exit 1; 7 advisories no framework                         |
| laravel-10 |      8.3 |        10.50.5 |              61 | exit 1; 5 advisories no framework                         |
| laravel-11 |      8.4 |        11.57.2 |              73 | exit 1; 5 advisories no framework                         |
| laravel-12 |      8.5 |        12.75.0 |              74 | exit 0; sem advisories reportados                         |
| laravel-13 |      8.5 |        13.45.0 |              74 | exit 0; sem advisories reportados                         |

As 12 fixtures sem framework têm zero dependências externas; Composer reportou “No packages -
skipping audit”, exit 0. Os resultados completos, IDs, pacotes, severidades e códigos de saída por
alvo estão em [composer-audit.json](composer-audit.json). Nenhum advisory foi ignorado nem
convertido em sucesso. Composer/PHP e as versões oficiais do framework podem mudar; reauditar antes
de reproduzir. Fontes: [Packagist `laravel/framework`](https://packagist.org/packages/laravel/framework),
[CLI Composer](https://getcomposer.org/doc/03-cli.md).

## Fontes e expectativas

- Cada fixture PHP tem `src/Greeting.php`, casos separados de completion, duas chamadas para
  referências e um template de erro guardado fora do workspace. O projeto Laravel acrescenta
  `src/Post.php` que usa o Eloquent oficial, chamada de scope e uso da Facade `Cache`.
- As quatro queries required e quatro exploratory por Laravel estão mapeadas em `fixtureProfiles`
  no [manifesto](../../../fixtures/manifest.json), com arquivo, posição LSP 0-based UTF-16, prefixo
  ou destino esperado. `caseIds` lista a cobertura por versão.
- `php -l` no host 8.4.1 passou para 104 fontes; não é validação de execução PHP 7.0–8.6. O
  template intencionalmente inválido `fixtures/templates/invalid.php` retornou erro de parêntese
  não fechado, que deve ser diagnosticado quando copiado temporariamente como
  `examples/invalid.php` no teste.
- Os locks e hashes não atestam compatibilidade do LSP nem eliminam os advisories observados.
  Execução de queries por versão pertence às tarefas T020–T023.
