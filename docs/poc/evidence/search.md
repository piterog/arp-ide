# T038 — busca e monitoramento externo

Execução: 2026-12-04, Linux no computador de referência, usando somente diretórios temporários.
`rg --version`: ripgrep 16.0.0, rev 669cb4c755, binário disponibilizado no PATH pelo Codex;
`/usr/bin/rg` está ausente. A API configura o caminho absoluto no Rust. Os testes localizam o
binário existente no PATH, sem instalar ripgrep no sistema.

Adicionada a dependência prevista `notify = 8.2.0`, sem default features. `cargo info` confirmou
CC0-1.0 e Rust mínimo 1.77; Cargo.lock registra versão/checksum e transitivas. O código-fonte da
versão foi consultado para configurar observação não recursiva e acompanhar a liberação do handler.
Não se instalou ferramenta global ou pacote do sistema.

Baseline: testes novos falharam por import de `services::search` ausente; um import auxiliar
incorreto de FileService foi removido. Os três contratos T035 foram preservados. Durante a
revisão, foram corrigidos o tratamento de fila temporariamente vazia (término não pode ultrapassar
resultados), a validação de regex sem arquivos elegíveis e a retenção de falhas de cleanup.

Comandos executados em `src-tauri/`:

```bash
cargo test --test search --locked
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo fmt --all -- --check
```

Resultado: 86 testes aprovados, zero falhas, um ignorado (probe live do Secret Service).
Clippy e formatação passaram. Os dez testes de integração de busca incluem os três de T035;
um teste interno adicional injeta overflow e verifica erro RescanRequired/liberação do handler.

| Cenário | Resultado observado |
| --- | --- |
| Regex, extensão, `.gitignore` e exclusão glob | Somente `src/post.php`, sem vendor/generated |
| Alteração seguida de nova consulta | Sem cache obsoleto; zero matches retorna sucesso |
| Regex inválida sem arquivos elegíveis | Failed/ToolFailed com diagnóstico |
| 10.001 ocorrências | 10.000 entregues, fim Failed/LimitExceeded |
| Linha maior que o limite de stream | Falha explícita, sem resultado completo falso |
| Texto com acento/emoji | Texto preservado e ranges UTF-8 conferidos |
| Outra janela, traversal e symlink externo | IDs/caminhos negados, nenhum conteúdo externo nos matches e sentinela intacto |
| Raiz renomeada e substituída | Busca lê a raiz fixada, sem resultados do substituto |
| Consumidor parado/fila cheia | Cancelamento repetível, coleta antes do retorno, fim Cancelled único |
| 150 matches | Sequências 0–150, término depois de todos os matches |
| Substituição atômica externa | ExternalChange para o documento observado |
| Salvamento após notificação | Revisão antiga retorna Conflict, versão externa preservada |
| Overflow do watcher (injeção controlada) | Failed/RescanRequired e handler liberado |
| Fechamento do workspace pelo serviço | Workers fechados e IDs invalidados |

Não executados nesta tarefa: UI/IPC e teardown pela janela (T041), medições de desempenho,
espera real do timeout de 60 s e suporte fora do Linux. Observação cobre documentos selecionados
existentes, sem monitorar recursivamente toda a árvore. Os resultados não são snapshot imutável.

Auditoria de dependências não executada: `cargo audit --version` retornou `no such command`.
A ferramenta não foi instalada automaticamente; pendência para T049. Não se declara ausência de
vulnerabilidades. A integração futura deverá fornecer configuração estável do caminho de rg e
converter offsets UTF-8 para posições do editor, além de registrar/cancelar sessões no teardown.

## Integração T041 — 2026-12-04

Painel de consulta explícita, paginação de 200 linhas e limite de lista de 4 MiB, navegação para
linha e transporte por Channel de um evento por pull, aguardando renderização antes do próximo.
Requests têm enum/schema validado e erros IPC estruturados. O caminho do rg é descoberto no
ambiente Rust (somente entradas absolutas de PATH) ou configurado por ARP_RIPGREP; ausência
retorna TOOL_MISSING sem impedir abertura do app.

Editor observa o arquivo aberto, faz leitura segura após debounce e compara digest sem substituir
buffer ou revisão. Comparação com disco é explícita e usa o snapshot somente no diff. Corrigidos
dois casos de integridade: conflito não é mais apresentado como 'arquivo salvo', e recuperação
aceita buffer vazio após remoção de todo o conteúdo.

Teardown marca o workspace como fechando antes da coleta. Novas leituras/execuções/confiança
são negadas, e o serviço revalida o workspace sob o lock de registro para não criar streams após
a varredura de fechamento. Revogação de confiança preserva busca/watch somente leitura; fechamento
encerra ambos. Callbacks de sessões antigas são descartados.

Validação: suíte Rust completa 91 aprovados, 1 ignorado (cofre real); Vitest 27 aprovados, 1 todo
gráfico. Typecheck/lint/format/build/Clippy passaram. O teste gráfico com workspace selecionado
permanece na T047/T018; aqui foram exercitados serviços reais e componentes isolados.
