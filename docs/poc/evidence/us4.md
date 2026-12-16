# Evidência US4: limites de acesso e cofre

**Data:** 2026-12-03  
**Ambiente:** Fedora 45, sessão GNOME/Wayland, usuário local; Secret Service fornecido pela sessão.  
**Escopo:** apenas dados fictícios e fixtures versionadas. Nenhuma credencial real foi lida,
criada, alterada ou removida.

## Resultados

| Cenário                                                        | Resultado observado                                                                                |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Traversal `../`, caminho absoluto e symlinks internos/externos | Negados; fixture interna legível                                                                   |
| Troca concorrente de symlink durante leitura                   | 2.000 trocas; cada leitura retornou conteúdo interno ou recusa segura                              |
| Permissão `0444`                                               | Salvamento recusado como somente leitura; bytes e modo preservados                                 |
| Isolamento de janelas                                          | ID de workspace da outra janela retornou `UNAUTHORIZED`                                            |
| Secret Service indisponível                                    | Contrato do adaptador falso retorna falha, sem fallback em arquivo                                 |
| Secret Service disponível                                      | Probe real criou item fictício único, recuperou/comparou o valor em Rust e removeu o item          |
| IPC na janela `main`                                           | Retornou somente `{"status":"available"}`                                                          |
| IPC na janela `workspace-*`                                    | Comando `credentials_probe` negado pela ACL                                                        |
| CSP e workers                                                  | Build produziu workers locais; testes confirmam `worker-src 'self' blob:`, sem origem HTTPS na CSP |

## Integridade das fixtures

SHA-256 observado após os testes:

- `workspace.php`: `5e4c9721f1492f8ec7283639f43758d7bf87332c0a87b2d6fd34054edeb6e7fd`
- `read-only.php`: `fa46f4c649089818d67c2c9524707b3765d8197251f446ce808fcfe9bacbef7d` (modo `0444`)
- `external-sentinel.php`: `f392a033542c180184ffd2091af0b1205c47b1d1c9968604500c4e3e689085d4`

Os testes de segurança abrem as fixtures para leitura e verificam o sentinela externo sem
escrevê-lo. O probe usa UUID aleatório em rótulo/atributos/valor; não inclui esse conteúdo no
resultado IPC. Os canais inspecionados foram o objeto JSON retornado ao WebDriver e a saída
capturada da suíte desktop: nenhum contém o valor fictício ou a referência interna do item.

## Validação executada

- `cargo test --test security --locked`: 4 passaram.
- `cargo test --test credentials --locked`: 4 passaram; 1 teste live ignorado por padrão.
- `cargo test --test credentials live_secret_service_round_trip_removes_item_and_serializes_status_only -- --ignored --exact --nocapture`: 1 passou contra o Secret Service da sessão.
- `cargo test --all-targets --locked --quiet`: 52 passaram; 1 live ignorado por padrão.
- `cargo clippy --all-targets --locked -- -D warnings`, `cargo fmt --all -- --check`, `npm run typecheck`, `npm run lint`, `npm run build` e `npm run test:desktop`: passaram. Desktop: 3 specs, 4 testes.

O primeiro teste desktop revelou que o tauri-driver expõe a recusa da ACL como erro do próprio
WebDriver, antes do catch JavaScript. O teste passou a capturar esse canal; a segunda execução
confirmou a recusa esperada. O build Vite mantém o aviso conhecido de chunks grandes do Monaco.

## Limites

Esta evidência valida o probe de credencial fictícia e as regras de IPC nesta sessão. Não demonstra
armazenamento de credenciais reais, recuperação entre sessões, comportamento sob bloqueio manual
do cofre ou variações de implementações Secret Service. Nenhum fallback plaintext existe.
