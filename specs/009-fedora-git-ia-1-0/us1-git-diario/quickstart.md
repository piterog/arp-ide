# Roteiro de validação · US1

Roteiro proposto, **não executado por este plano**. Executar no Fedora, em revisão identificada, com repositórios e usuários sintéticos e diretórios temporários isolados. Não usar projetos profissionais. Registrar comandos completos, versões, saída redigida, resultados, ignorados e limpeza em [evidência 012](../../../docs/evidence/012-fedora-1-0.md).

## Matriz de aceite

1. **Local:** criar fixture com arquivo alterado staged e unstaged e arquivo não rastreado; conferir status e comparação; stage/unstage por arquivo, conferir índice e disco, fazer commit e verificar identidade e OID. Incluir identidade ausente, arquivo inválido e índice indisponível. Confirmar navegação por teclado e que rede ausente não impede fluxo local.
2. **Remoto local:** usar remoto bare e clone de fixture; exercitar fetch, pull e push e verificar refs, HEAD, índice e disco conforme operação. Cobrir ausência de upstream, push rejeitado, pull com conflito e estado alterado externamente. Conferir que Fetch não busca tags nem remove refs por prune.
3. **Transporte sintético:** após confirmar que a autorização existente cobre exatamente a execução proposta, usar o roteiro de loopback documentado para Fetch e verificar separadamente cobertura de Pull/Push por SSH e HTTPS. Cobrir sucesso, host desconhecido e autenticação inválida; caso falte fixture para uma combinação, registrar como pendente e preparar a prova apropriada. O teste loopback não comprova ambiente SSH real.
4. **Segurança e ciclo de vida:** verificar janela/workspace incorretos, projeto sem confiança, revogação durante operação, cancelamento, limite de tempo, processo residual e resposta obsoleta. Conferir que a UI informa possível alteração quando aplicável e não promete rollback. Exercitar separadamente serviço e IPC/desktop onde necessário.
5. **Compatibilidade SSH real:** preparar cenário de demonstração com dados sintéticos, endpoint, conta, limites e limpeza concretos. Obter autorização específica antes de qualquer uso de serviço externo ou credencial real; registrar versão, ambiente e limitações sem registrar segredos. Se indisponível ou não autorizado, marcar pendente e não fechar T006 automaticamente.
6. **Encerramento:** executar os testes relevantes da revisão candidata, build, lint e verificações de interface; investigar falhas e avisos relevantes. Registrar acessibilidade e responsividade observadas, sem extrapolar para leitor de tela ou benchmark não executados. Apresentar evidências e riscos ao proprietário para aceite da US1.

## Comandos existentes a selecionar conforme mudança

Na raiz do repositório, após verificar ambiente e escopo dos testes:

```bash
cargo test --manifest-path src-tauri/Cargo.toml --test git --locked -- --test-threads=1
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings
npm run typecheck
npx vitest run tests/unit/git.spec.ts tests/unit/git-status-bar.spec.ts
```

Testes ignorados exigem execução explícita e condições próprias. Para desktop e loopback, seguir os roteiros e pré-requisitos em `tests/desktop/`, `scripts/poc/run-desktop-isolated.sh` e [README da fixture](../../../scripts/poc/fetch-loopback/README.md), distinguindo seus avisos históricos da ADR 045. Antes de rodar o ambiente gráfico ou servidores locais, conferir os efeitos e autorização aplicável; não instalar dependências automaticamente. Os comandos são exemplos existentes, não garantia de cobertura integral da matriz.


## Rodada candidata executada · T063 · 30/12/2026

Este roteiro originou a rodada de consolidação descrita na seção T063 da
[evidência 012](../../../docs/evidence/012-fedora-1-0.md), com comandos, hashes, resultados,
ignorados, falhas iniciais, ambientes, amostras de memória e limpeza. Frontend, suítes
Rust pertinentes, build e quatro specs desktop passaram. As provas especiais de
transporte/prazo/SSH real têm execução específica nas T055/T057/T058/T060 e não foram
repetidas desnecessariamente; nenhuma publicação nova.

A comparação de arquivos não foi validada no executor com namespaces externos: houve
recusa explícita, seguida de sucesso no modo Fedora/D-Bus já documentado, sem alterar
Landlock/seccomp do aplicativo. Não tratar aprovação em um modo como aprovação no outro.
Startup/idle, comparação com PhpStorm e leitor de tela não foram validados. A rodada
não substitui a decisão de aceite da T064 nem fecha automaticamente T006–T008.
