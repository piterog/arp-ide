# Evidência G05.4 — criação e troca de branches locais

Data: 2026-12-14. Fixture e repositório descartáveis sob `/tmp/arp-poc-validation-*`.

## Escopo implementado

- Criar branch a partir de ID opaco de base retornado pelo backend. Nome é simples, validado no
  backend e sem opções Git; a ação não move HEAD nem modifica índice/worktree.
- Criação permite alterações locais ordinárias, mas recusa conflitos e operações Git em andamento.
- Trocar branch exige prévia e confirmação explícita e worktree limpo. A operação usa somente o
  destino resolvido no backend, desabilita hooks Git e não oferece stash, descarte ou force.
- Revalidação sob lock cobre refs, HEAD, status e geração de confiança; prévias são de uso único.
  Mudança após prévia invalida a confirmação. Sessões são vinculadas a janela/workspace.

## Validação executada

- Suíte Rust completa (`cargo test --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml -- --test-threads=1`):
  passou, incluindo a suíte Git (34 passaram, 1 medição exploratória ignorada).
- Clippy (`cargo clippy --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`)
  e formatação Rust: passaram após correção de complexidade de tipo.
- Frontend: `npm run typecheck`, `npm run lint`, `npm run format:check` e
  `npm run test:unit -- --run` passaram; 58 testes passaram, com 1 todo preexistente.
- Build de produção: `npm run tauri -- build --no-bundle -- --locked` passou.
- Smoke Fedora, `tests/desktop/git-file-comparison.spec.ts`, com D-Bus privado, portal simulado e
  fixture descartável: passou (1 teste). Criou `desktop-created` a partir de `main` sem mover HEAD,
  trocou para `feature-preview`, recusou a prévia com arquivo rastreado modificado e voltou para
  `main` após restaurar o arquivo. O índice permaneceu inalterado nos fluxos anteriores do smoke.

Os smokes imprimiram avisos de acessibilidade GTK e fallback de rolagem WebDriver; não afetaram os
resultados aprovados. Uma tentativa anterior falhou com resposta `STALE` no cenário de worktree
modificado; a causa não foi determinada. Duas repetições em fixtures novas passaram, inclusive a
execução final no binário reconstruído. Não houve mutação naquela tentativa falha nem perda de
conteúdo observada. A limitação funcional desta etapa é deliberada: troca só é permitida com
worktree limpo. Resolução de conflitos permanece fora do escopo e exige ADR dedicada (G05.5).
