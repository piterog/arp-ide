# Projetos de demonstração da PoC

## Fixtures de segurança

`security/` contém um arquivo PHP interno, um arquivo `0444` para regressões de permissão e um
sentinela externo. `src-tauri/tests/security.rs` usa essas amostras para testar traversal,
symlinks e corridas de troca por handles, além do isolamento de workspace por janela. Os testes
somente leem as amostras versionadas; verificam que o sentinela externo permanece intacto.

## Fixtures do editor

`editor/` contém amostras byte a byte: UTF-8 com LF e Unicode, UTF-8 com BOM e CRLF, finais
mistos, três versões distintas para conflito/recuperação e um arquivo somente leitura (`0444`).
Os testes `src-tauri/tests/filesystem.rs` leem essas amostras por workspace autorizado e cobrem
digest/revisão, salvamento, conflito e recuperação sem alterar as amostras versionadas.

O [manifesto](manifest.json) declara 12 alvos PHP com Composer e oito alvos Laravel com os pares
PHP do [contrato de validação](../specs/001-poc-fedora/contracts/validation.md). PHP 8.6 é um alvo
candidato de análise. As 20 fixtures têm fontes, `composer.json`/`composer.lock`, SHA-256 do lock,
perfil de consultas e IDs dos casos aplicáveis. Cada fixture PHP simples não adiciona pacotes; as
fixtures Laravel fixam o framework oficial em patch exato: 6.20.45, 7.30.7, 8.83.29, 9.52.24,
10.50.5, 11.57.2, 12.75.0 e 13.45.0. As versões foram consultadas no Packagist em 2026-12-02;
verifique novamente antes de regenerar os locks.

## Identidade e critérios dos casos

Cada alvo tem um `id`, um `phpTarget` no formato `major.minor`, um `laravelMajor` nulo ou inteiro
e um `directory` relativo a `fixtures/`. Cada caso de `appliesTo: all` vale para todos os alvos.
Os casos de `appliesTo: laravel` valem para alvos com `laravelMajor` preenchido. A identidade
combina `targets[].id` e `cases[].id`, por exemplo `php-7.0:completion` ou
`laravel-6:eloquent-definition`. São 80 casos obrigatórios e 32 exploratórios.

As consultas e posições de destino estão em `fixtureProfiles` no manifesto. Posições LSP são
0-based e usam UTF-16; `caseIds` associa cada alvo aos casos aplicáveis. O autoload PSR-4 aponta
para `Arp\Fixture\`. Execute o cenário de referências com a fixture limpa.
Introduza `examples/invalid.php` no workspace apenas durante o cenário de diagnósticos.
Use o framework oficial para o modelo Eloquent e a Facade de cache.
Nos casos exploratórios, registre o destino real e a limitação quando o analisador resolver
apenas parte do caminho. Grave estados e evidências em [resultados da PoC](../docs/poc/),
conforme o contrato. [Escopos Eloquent](https://github.com/laravel/framework/blob/13.x/src/Illuminate/Database/Eloquent/Model.php) · [Referência de Facades](https://laravel.com/docs/13.x/facades#facade-class-reference)

## Resolução e cache do Composer

Prepare apenas o diretório de demonstração indicado no manifesto. Fixe a versão exata de PHP
em `config.platform.php` e o patch de `laravel/framework` nos alvos Laravel. Inclua
`"allow-plugins": false` em `config`. O PHP-alvo orienta a resolução do Composer e a
configuração do analisador. Registre o PHP real de execução das ferramentas separadamente.
[Configuração do Composer](https://getcomposer.org/doc/06-config.md#platform)

Com o `composer.json` já preparado, use um cache e um diretório de configuração temporários
para a fixture. O exemplo seleciona `laravel-6`. Guarde o caminho do cache para a fase offline.
Execute a resolução `update --no-install` ao gerar ou revisar o lockfile. Em reproduções com
o lockfile existente, comece pela validação e auditoria. Preserve o código de saída do audit e
continue apenas a coleta explícita do cache, registrando o resultado. [Comandos do Composer](https://getcomposer.org/doc/03-cli.md)

```bash
(
  set -e
  arp_fixture="$PWD/fixtures/laravel/laravel-6"
  arp_composer_state=$(mktemp -d -t arp-poc-composer.XXXXXXXX)
  printf 'Estado do Composer para a fase offline: %s\n' "$arp_composer_state"
  unset COMPOSER COMPOSER_AUTH
  export COMPOSER_HOME="$arp_composer_state/home"
  export COMPOSER_CACHE_DIR="$arp_composer_state/cache"

  arp_composer() {
    composer --working-dir="$arp_fixture" --no-interaction --no-scripts --no-plugins "$@"
  }

  arp_composer update --no-install
  arp_composer validate
  set +e
  arp_composer audit --locked --format=json
  arp_audit_status=$?
  set -e
  printf 'Código de saída de composer audit: %s\n' "$arp_audit_status"
  arp_composer install --prefer-dist --download-only
  sha256sum "$arp_fixture/composer.lock"
)
```

Para o teste offline, use uma cópia limpa da fixture com o mesmo `composer.lock`, sem `vendor/`,
e reutilize o estado do Composer da preparação. `COMPOSER_DISABLE_NETWORK=1` limita os acessos
por melhor esforço. Registre a atividade de rede da sessão de validação sem mudar a conexão
global do Fedora. [Modo offline do Composer](https://getcomposer.org/doc/03-cli.md#composer-disable-network)

```bash
(
  set -e
  arp_fixture='/caminho/para/copia-limpa-da-fixture'
  arp_composer_state='/caminho/registrado/arp-poc-composer.XXXXXXXX'
  unset COMPOSER COMPOSER_AUTH
  export COMPOSER_HOME="$arp_composer_state/home"
  export COMPOSER_CACHE_DIR="$arp_composer_state/cache"
  export COMPOSER_DISABLE_NETWORK=1

  composer --working-dir="$arp_fixture" --no-interaction --no-scripts --no-plugins \
    install --prefer-dist
  sha256sum "$arp_fixture/composer.lock"
)
```

Compare o hash com o da preparação. O Composer pode emitir um aviso pelo requisito de versão
exata do framework. Registre falhas de plataforma, auditoria ou cache com o
alvo, a etapa e o código de saída. Mantenha a verificação de plataforma e as políticas de
auditoria ativas. Se a versão legada exigir outro runtime ou ambiente isolado, registre a
proposta e obtenha a decisão do proprietário. A validação usa análise estática das fontes e
dependências, sem executar Artisan, IDE Helper, servidor web ou banco de dados.
