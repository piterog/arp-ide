# Plano 003 · Melhorias do piloto do ArP

Branch atual `main` · 16/12/2026 · [Especificação](spec.md) · [Tarefas](tasks.md)

## Resumo

Priorizar o início de cada projeto. Detectar o alvo pelo Composer após selecionar a pasta, identificar o projeto no rodapé e manter o editor utilizável sem análise. Depois, organizar comandos em menus e melhorar o terminal. A marca recebe uma revisão visual separada. As nove observações vieram do piloto iniciado em 16/12. A rodada define trabalho futuro.

| Incremento | Pontos | Resultado observável |
| --- | --- | --- |
| US1 · P1 | 2, 4 | Abrir por CLI ou diálogo, conferir pasta e alvo, perguntar só se preciso |
| US2 · P1 | 3, 5 | Usar Arquivo, Editar, Exibir e Sobre por teclado e mouse |
| US3 · P1 | 6, 7, 8 | Iniciar o shell da conta, distinguir abas e encerrar por ID |
| US4 · P2 | 9 | Arrastar até 90% da área útil e restaurar a dimensão |
| US5 · P2 | 1 | Reconhecer a arpia neon nos três pontos de entrada |

## Contexto técnico

- Aplicativo desktop Fedora 45, Rust 2024 (mínimo 1.92), Tauri 2, Vue 3 e TypeScript estrito. Monaco, xterm.js, portable-pty, serde_json e Phpactor já integram o produto. Reutilizar versões fixadas. Sem nova dependência prevista.
- Uma raiz por janela, até quatro PTYs por projeto. Preferências e sessão local v1 conforme [ADR 016](../../docs/decisions/016-private-session.md). Rótulos e escolhas desta rodada em memória. Sem guardar caminhos absolutos, confiança, conteúdo copiado ou processos.
- Metas de [desempenho](../../docs/PERFORMANCE.md) continuam propostas. Evitar varredura na abertura, manter leituras fora da UI e limitar tráfego de diretório. Comparar tempos de abertura e responsividade antes e depois no mesmo ambiente. Registrar medições indisponíveis.
- Validação futura por regressões Rust, Vitest/Vue Test Utils, WebKitWebDriver e demonstração manual. [Roteiro](quickstart.md). Nenhum resultado futuro presumido.

## Verificação da constituição antes da pesquisa

A [constituição 1.0.0](../../.specify/memory/constitution.md) e o [aceite T050](../../docs/poc/decision.md) permitem planejar o incremento. I–II mantêm escopo e arquitetura modular. III–IV exigem autorização da janela, confiança explícita e operação local. V–VI exigem regressões, limites e evidências em demonstrações. VII exige decisões rastreáveis. O piloto continua aberto. Atalhos configuráveis completos e suporte a outras plataformas ficam no roadmap.

## Fase 0 · Pesquisa

A [pesquisa](research.md) registra o comportamento atual, decisões propostas, motivos e alternativas. Pontos sensíveis são a diferença entre restrição e versão PHP, a edição com foco transferido ao menu, o shell selecionado, nomes de pastas e a altura compartilhada. Cada ponto tem comportamento proposto e alternativa de falha.

## Fase 1 · Desenho e contratos

O [modelo](data-model.md) define estados e limites. O [contrato](contracts/interface.md) liga ações, IPC e controles. A [validação](quickstart.md) separa os cinco percursos. O primeiro incremento útil termina na US1. US2, US3 e US4 podem avançar de forma independente após a base comum. A integração de Sobre usa a marca atual até a US5.

Para retomar pelo Spec Kit na raiz do repositório, definir `SPECIFY_FEATURE_DIRECTORY="$PWD/specs/003-melhorias-piloto"` e `SPECIFY_FEATURE_NO_PERSIST=1` no ambiente do comando. O seletor local ainda aponta para a PoC.

### Estrutura do projeto

| Local | Responsabilidade |
| --- | --- |
| `specs/003-melhorias-piloto/` | Especificação, pesquisa, plano, modelo, contrato, roteiro e fila |
| `src-tauri/src/core/workspace.rs`, `src-tauri/src/services/` e `src-tauri/src/ipc/mod.rs` | Raiz, leitura Composer, análise, shell, PTY e dimensão persistida |
| `src/shared/contracts/`, `src/shared/commands/` | Estados públicos, validação e atalhos |
| `src/App.vue`, `src/layouts/` e `src/modules/` | Abertura, menu, foco, rodapé, terminal e redimensionamento |
| `src/assets/`, `src-tauri/icons/`, `scripts/install-local.sh` | Identidade visual e lançador |
| `src-tauri/tests/`, `tests/unit/`, `tests/browser/`, `tests/desktop/` | Regressões dos contratos e da interface |

### Verificação após o desenho

Planejamento conforme os sete princípios. A implementação das decisões relevantes requer ADR e aprovação explícita. As propostas abaixo não foram aprovadas nesta rodada.

- **D1 · US1.** Revisar a regra do primeiro alvo da [ADR 017](../../docs/decisions/017-arpi.md), leitura limitada antes da confiança e o novo IPC para escolha manual. Preservar sigilo da raiz.
- **D2 · US3.** Registrar fontes permitidas para o shell, confirmação de alternativa e metadados mínimos de pasta entregues à janela.
- **D3 · US4.** Documentar a ampliação do limite da sessão v1 e comportamento ao voltar para binário antigo, que pode recusar valores acima de 500 px.
- **US2 e US5.** Verificar se as ações de edição funcionam com as permissões atuais e revisar a direção visual antes da troca. Se o WebKit exigir nova permissão, documentar alternativa e obter aprovação antes de ampliar a ACL.

Sem exceções arquiteturais propostas. Trabalho independente pode avançar quando autorizado, mesmo com decisão pendente em outra história. O aceite exige evidência por história e revisão dos riscos. Próxima etapa de planejamento em [tasks.md](tasks.md).
