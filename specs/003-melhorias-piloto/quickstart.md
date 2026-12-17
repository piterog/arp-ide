# Roteiro futuro de validação no Fedora

Usar após implementar cada história. Seguir o [guia de ambiente](../001-poc-fedora/quickstart.md) no Fedora 45 com Node, Rust, Tauri, WebKitGTK, Git, rg e dependências locais preparadas. Para LSP usar o PHAR verificado e runtime da [especificação PHP](../../docs/modules/LANGUAGE.md). Para terminal usar contas de demonstração já configuradas com Fish e Bash. Não mudar o shell da conta pessoal.

## Preparar demonstrações

Da raiz do projeto em Bash, em perfil de teste, executar após implementação. O gerador cria repositório e remoto descartáveis locais.

```bash
set -e
npm run tauri -- build --no-bundle -- --locked
BIN="$PWD/src-tauri/target/release/arp-poc"
DEMO=$(python3 scripts/poc/prepare-manual-demo.py | python3 -c 'import json,sys;print(json.load(sys.stdin)["base"])')
mkdir -p "$DEMO/php" "$DEMO/laravel" "$DEMO/faixa" "$DEMO/outra/repo"
cp -R fixtures/php/php-8.2/. "$DEMO/php/"
cp -R fixtures/laravel/laravel-11/. "$DEMO/laravel/"
printf '%s\n' '{"require":{"php":"^8.1"}}' > "$DEMO/faixa/composer.json"
export ARP_PHP_RUNTIME="$(command -v php)"
export ARP_PHP_ACTOR="${ARP_PHP_ACTOR:-${XDG_DATA_HOME:-$HOME/.local/share}/arp/tools/phpactor/2026.11.22.0/phpactor.phar}"
export XDG_DATA_HOME="$DEMO/data" XDG_CONFIG_HOME="$DEMO/config"
export XDG_CACHE_HOME="$DEMO/cache" XDG_STATE_HOME="$DEMO/state"
(cd "$DEMO/php" && "$BIN" .)
"$BIN" "$DEMO/laravel"
"$BIN"
```

Fechar cada instância para seguir à próxima. Com o atalho já instalado e apontando para o mesmo binário, repetir `(cd "$DEMO/php" && arpi .)`. Para abertura manual usar **Abrir projeto** e selecionar a pasta indicada. O seletor nativo requer escolha humana ou o portal simulado do projeto.

## Cenários independentes

1. **US1.** Esperar PHP 8.2 e PHP 8.4 com Laravel 11 nas duas primeiras aberturas. Em `faixa` esperar 8.1 identificado como mínimo. Em `repo` sem manifesto, adiar a escolha, abrir `src/demo.php` e escolher depois. Experimentar manifesto inválido, link e plataforma divergente em cópias temporárias. Nenhum PHP automático nesses casos. Abrir duas pastas homônimas em janelas diferentes e comparar rótulos. Confirmar que trocar alvo invalida diagnósticos antigos e que abrir ou restaurar arquivos não autoriza ferramentas.
2. **US2.** Em `repo`, usar só teclado para abrir um arquivo por caminho e outro por nome, voltar por recentes, copiar, cortar, colar, desfazer, abrir preferências e inspecionar Sobre. Comparar versão com `src-tauri/tauri.conf.json`. Tentar fechar com edição pendente. Alternar Git e terminal pelos atalhos do [contrato](contracts/interface.md), inclusive sem confiança. Verificar foco, leitura apenas, área de transferência negada e IME no WebKit real.
3. **US3.** Confiar somente na demonstração, iniciar com +, verificar o shell pelo nome exibido e pelo processo da PTY. Repetir em Fish e Bash, pelo menu e terminal. Abrir outra aba e usar `cd src`, verificar mudança apenas nela. Renomear a primeira, voltar à pasta anterior na segunda, testar Esc e limpar apelido. Fechar aba inativa e última com ×. Testar quarta e quinta sessões, recolhimento e revogação. Verificar ausência de processos residuais por identidade.
4. **US4.** Medir altura do painel e do contêiner central em janela normal e maximizada. Por arraste e End, razão ≥ 0,90. Testar Home, setas, janela estreita, ajuste da PTY, retorno ao Git, reabertura e leitura de sessão v1 com 500 px. A aba continua utilizável e o divisor permite reduzir.
5. **US5.** Conferir prova em 16, 32, 64 e 128 px, fundos claro e escuro. Após escolha visual, conferir boas-vindas, Sobre e menu do Fedora em perfil descartável com o instalador local. Checar legibilidade e funcionamento offline.

## Verificações de integração

```bash
npm run typecheck
npm run lint
npm run format:check
npm run test:unit
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml -j 2 -- --test-threads=1
ARP_STARTUP_DEMO="$DEMO/repo" bash scripts/poc/run-desktop-isolated.sh tests/desktop/startup.spec.ts "$DEMO/repo"
```

A última linha depende da futura regressão US1. O portal fornece somente a segunda seleção. Rodar o WebDriver diretamente sem esse portal exige que alguém escolha a pasta nessa etapa. Verificar um arquivo sentinela antes do fechamento e a confiança após reabrir. Para os demais fluxos usar as [receitas da 002](../../docs/evidence/002-ide-diaria.md) com demonstrações novas. Registrar por cenário ambiente, comando, resultado, limitações e falhas. Interromper o fluxo afetado se houver perda de texto, acesso externo ou execução inesperada. Não contar estes cenários como piloto profissional.
