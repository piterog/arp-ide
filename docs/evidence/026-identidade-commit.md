# Identidade de commit — Fedora

O teste `cargo test --manifest-path src-tauri/Cargo.toml --test git
commit_identity_uses_local_then_global_without_global_hooks --locked -- --exact --nocapture`
passou com repositórios e contas sintéticos. Exercitou nome/e-mail local, configuração global
incluída por arquivo, nome local com e-mail global, autor e committer distintos e recusa
quando identidade é obrigatória e ausente. Um hook configurado apenas globalmente não executou.
O teste usa um processo separado e HOME temporário. Não fez commit em projeto real nem
avaliou todas as variações de includes e configuração concorrente.

Após o build `npm run tauri -- build --no-bundle -- --locked`, o cenário desktop
`tests/desktop/git-sync.spec.ts` passou em repositório temporário sem nome/e-mail local e
HOME temporário com identidade global fictícia. A interface criou o commit e sincronizou
com remoto bare descartável; consulta ao objeto confirmou a identidade global fictícia
para autor e committer. A execução usou rede isolada e portal simulado. Houve avisos de
GVfs e barramento de acessibilidade; acessibilidade não foi validada.

`cargo clippy --manifest-path src-tauri/Cargo.toml --lib --locked -- -D warnings`,
`cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` e `git diff --check`
passaram. O Clippy com `--all-targets` falhou ao compilar testes existentes do fetch em
`git.rs`: as duas iterações de URLs possuem padrões incompatíveis com os itens e uma
variável de caso ausente. Esses testes não foram alterados nesta correção.
