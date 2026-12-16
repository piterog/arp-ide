# Contratos negativos IPC

Data: 2026-12-01. Ambiente: Fedora 45, testes automatizados em projetos temporários.

## Antes dos testes T010

- O contrato declarava rejeição de IDs de outro workspace/janela, pares de versão ausentes,
  excesso de concorrência e callback após estado terminal.
- A T005 já rejeitava autorização cruzada do workspace; ainda não havia suíte dedicada a IPC,
  limite de operações ou callback tardio.
- A T009 gerava ACL para a capability `poc`; os comandos de aplicação ainda não estavam ligados
  ao handler Tauri. Portanto não foi afirmado um resultado de invocação frontend/backend.

## Depois dos testes T010

- `cargo test --manifest-path src-tauri/Cargo.toml --release --offline --locked --features tauri/custom-protocol`:
  quatro testes IPC e oito testes workspace/caminhos passaram. Casos negativos cobrem IDs
  cruzados, alvo inválido, quinta operação concorrente e conclusão tardia após cancelamento.
- `npm run test:unit`: quatro testes em dois arquivos passaram, incluindo validação do par
  PHP/Laravel do manifesto, UUID v4 e envelope de erro.
- `npm run typecheck`, `npm run lint` e `npm run format:check` passaram após formatação.
- A consistência da capability, do grupo de permissões e do manifesto de build foi verificada
  estaticamente. Chamadas reais via `invoke` ficam para a integração da T011.

Os testes verificam rejeição explícita. Não convertem erro, excesso de limite ou callback tardio
em sucesso; falhas de cleanup permanecem `CLEANUP_FAILED`.
