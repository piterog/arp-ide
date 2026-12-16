# Evidência G05 — branches locais e comparação de commits

Data: 2026-12-14. Escopo executado: G05.1–G05.3, dentro dos limites da ADR 012.

## Implementação verificada

- Enumera somente `refs/heads` por consulta fechada no auxiliar Git isolado.
- A interface envia IDs opacos emitidos pelo backend; refs e OIDs enviados pelo cliente são
  rejeitados. A sessão está vinculada à janela, workspace e geração de confiança.
- Mudança em qualquer ref local invalida a sessão. Comparações têm até 4.096 caminhos, páginas de
  até 50 entradas e cursor de uso único. Conteúdo é consultado por ID de arquivo, sem argumento de
  caminho vindo do frontend.
- A UI compara as pontas de duas branches locais e usa Monaco em modo somente leitura.

## Testes executados

- `cargo test --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml -- --test-threads=1`:
  suíte Rust completa passou, sem testes falhando.
- `cargo test --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml --test git -- --test-threads=1`:
  31 passaram, 1 ignorado (medição exploratória sem limiar).
- `npm run typecheck`, `npm run lint`, `npm run format:check` e `npm run test:unit -- --run`:
  passaram; 56 testes passaram e 1 permaneceu como todo preexistente.
- `cargo clippy --locked --offline -j 2 --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`:
  passou.
- `npm run tauri -- build --no-bundle -- --locked`: build Tauri de produção passou.
- `tests/desktop/git-file-comparison.spec.ts`: passou em fixture descartável com D-Bus privado e
  portal de arquivo simulado. O cenário conferiu merge, adição, remoção, renomeação, diff visual,
  ref movida durante a sessão, erro de sessão obsoleta, atualização de branches, revogação de
  confiança e bytes do índice/HEAD inalterados.

## Condições da execução desktop

O wrapper com namespace de usuário falhou neste ambiente. A execução aprovada usou uma sessão
D-Bus privada e o seletor de arquivo simulado; o helper Git manteve a verificação de isolamento
seguro e completou as consultas. Warnings do serviço de acessibilidade e do WebDriver ocorreram,
mas não afetaram o resultado do cenário. A paginação de 51 arquivos e cursor de uso único está
coberta por teste de integração backend; o smoke visual exercitou a primeira página.

Não há evidência desta etapa para operações de criação/troca de branches, commits entre refs
arbitrárias ou resolução visual de conflitos; essas etapas continuam fora do escopo aprovado.
