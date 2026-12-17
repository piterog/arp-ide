# Retomar o ArP no Fedora

O piloto pessoal começou em 16/12/2026. A entrega 003, concluída em 17/12, tratou das observações de abertura de projetos, menus, terminal e marca. O relato de uso profissional continua em aberto.

Para retomar, confira a [fila 003](specs/003-melhorias-piloto/tasks.md), a [evidência Fedora](docs/evidence/003-melhorias-piloto.md) e o [roteiro de validação](specs/003-melhorias-piloto/quickstart.md). Antes de editar, leia as instruções do repositório e os documentos dos módulos afetados.

- ADRs 018 a 020 integradas. O alvo PHP/Laravel vem do Composer da pasta, os comandos ficam nos menus, o terminal usa o shell da conta e chega a 90% da altura central. A rodada final passou em Rust, Vitest, MiniBrowser e no WebKit real. A falha intermitente de `git-file-comparison` foi corrigida, e o caso de cofre passou com o Secret Service real.
- ADRs 014 a 017 integradas. Árvore, busca por nome, criação exclusiva e sessão privada disponíveis. No Fedora, instale os atalhos com `bash scripts/install-local.sh` e abra a pasta atual com `arpi .`. O proprietário confirmou a abertura do projeto e dos arquivos.
- A suíte Rust completa passou. Quatro fluxos desktop passaram. A abertura por `arpi .` foi confirmada manualmente pelo proprietário. O piloto de uso começou em 2026-12-16 e aguarda registro dos resultados. G05.5 foi aceita pelo proprietário no escopo documentado.
