# ArP 002 — da PoC à primeira versão de uso diário

**Planejamento de 15/12/2026** · Fedora · Candidata pessoal v0.1.0 · [Implementação em andamento](../../docs/evidence/002-ide-diaria.md)

[Objetivo e aceite](spec.md) · [Fila de trabalho](tasks.md) · [Roteiro para agentes](agentes.md) · [Demonstração](quickstart.md)

## Prioridade

O objetivo é passar um dia desenvolvendo PHP e Laravel no ArP. Para chegar lá, entregar primeiro uma janela em que seja possível navegar entre arquivos enquanto se edita. Cada rodada termina com uma versão local demonstrável. Medir o avanço pelo que já se consegue fazer dentro da IDE e pelos motivos que ainda obrigam a sair dela.

A [decisão T050](../../docs/poc/decision.md) permite usar a base atual. A lista de 50 tarefas da PoC fica como histórico. [G05.5](../../docs/poc/evidence/git-conflict-resolution.md) conserva aceite parcial. A próxima entrega da IDE independe de testes exaustivos de falha física do Git.

## Sequência de entregas

| Marco | O que fica utilizável | Distribuição em paralelo | Critério de saída |
| --- | --- | --- | --- |
| 1 · Editor de projeto | Janela com árvore à esquerda, abas e editor central, ferramentas recolhíveis e status. Busca abre outra aba sem interromper a anterior. | A constrói o layout, B gerencia documentos e C entrega a árvore. | Editar A, consultar e salvar B, voltar a A sem perda. Demonstrar a árvore com a listagem aprovada. |
| 2 · Fluxo PHP completo | Localizar arquivo, chegar à definição e voltar, abrir terminal, comparar arquivos, revisar e fazer commit local. | A cuida da busca rápida, B da navegação PHP e C integra terminal e Git. | Completar uma alteração de classe até o commit pelo ArP em demonstração. |
| 3 · Continuidade | Nova pasta e arquivo, preferências essenciais e restauração do ambiente ao reabrir o projeto. | A implementa sessão, B preferências e C criação. | Reabrir o trabalho no mesmo ponto, com proteção de arquivos e nova decisão de confiança. |
| Candidata privada | Binário local reproduzível, guia de uso e limitações conhecidas. | Coordenador integra e corrige bloqueios. | Percurso integrado no Fedora. Depois, piloto pessoal de um dia com autorização e backup. |

**Integração** — validar a árvore em uma pasta de demonstração com arquivos reais. Preservar a abertura manual por caminho e a busca textual como alternativas.

## Execução e custo

Um coordenador e até três agentes simultâneos. O coordenador define os tipos compartilhados, integra o aplicativo e registra o que foi entregue. Cada agente recebe uma frente, caminhos exclusivos e um cenário de saída. Encerrar a frente quando ela estiver pronta. Reutilizar contexto em correções do mesmo módulo. O [roteiro de despacho](agentes.md) contém os pacotes por rodada e a política de escolha de modelo. O despacho fica para uma ordem posterior.

A cada mudança, executar a menor regressão que detecte falha relevante no módulo. Consolidar typecheck, lint, formatação, Clippy quando houver Rust e uma demonstração integrada ao fechar a entrega. Reservar a suíte ampla para a candidata ou regressão transversal. Usar Rust em série caso os snapshots Git compartilhem o limite global. Nenhum agente repete o build completo feito pelo coordenador.

**Interromper a integração afetada** diante de perda de buffer, sobrescrita divergente, escape de diretório, execução sem confiança ou indisponibilidade do fluxo central. Uma falha localizada mantém a função afetada fora do marco entregue. Registrar detalhes cosméticos, cenários raros e melhorias para a próxima priorização. O caso intermitente de troca de branch com `STALE` continua registrado. Não repetir até obter um resultado favorável.

## Desenho técnico e limites

Manter Tauri 2, Rust, Vue 3, TypeScript estrito, Pinia quando necessário, Monaco, Phpactor, xterm.js, Git CLI, ripgrep e notify. Reusar versões e dependências do projeto. Uma janela por projeto, operação local offline e carregamento sob demanda. Sem meta numérica de desempenho nova. A comparação de consumo com PhpStorm foi dispensada pelo proprietário.

| Área | Lugar no projeto |
| --- | --- |
| Composição e comandos | `src/App.vue`, `src/layouts/`, `src/shared/commands/`, `src/shared/contracts/` |
| Documentos e navegação | `src/modules/editor/`, `src/modules/explorer/`, `src/modules/search/`, `src/modules/language/` |
| Ferramentas e preferências | `src/modules/terminal/`, `src/modules/git/`, `src/modules/settings/`, `src/modules/ai/` |
| Serviços e permissões | `src-tauri/src/services/`, `src-tauri/src/core/`, `src-tauri/src/security/`, `src-tauri/src/ipc/`, `src-tauri/capabilities/` |

O [diagnóstico](research.md) identifica o que reaproveitar. O [modelo](data-model.md) e o [contrato](contracts/integracao.md) tratam de uma fonte por documento, abertura por várias origens, recursos limitados e autorizações. Em 15/12/2026 o proprietário aprovou [consulta de nomes](../../docs/decisions/014-workspace-discovery.md), [criação](../../docs/decisions/015-create-entry.md) e [persistência](../../docs/decisions/016-private-session.md).

## Conformidade e riscos

A [constituição](../../.specify/memory/constitution.md) e [AGENTS.md](../../AGENTS.md) orientam escopo incremental, testes focados, integridade e controle do proprietário. A condição de início da fundação foi atendida por T050. Após o desenho, a execução que amplia IPC ou grava metadados privados depende das decisões pertinentes. Não há troca de stack, envio de código, mudança de credenciais ou automação de comandos proposta.

Os riscos imediatos são perder alterações ao trocar de aba, iniciar ferramentas ao exibir painéis, saturar os observadores e aceitar caminhos de outra janela. As responsabilidades e proteções estão no [contrato](contracts/integracao.md). Usar somente projetos descartáveis no desenvolvimento. Marcar uma tarefa concluída exige evidência curta e real.

## Depois da candidata

Ordenar pelos obstáculos observados no piloto. O restante do MVP permanece visível.

1. Fluxo diário e instalação — recentes, favoritos, copiar e mover com segurança, exclusão confirmada, divisão de editor, autosave opcional, busca de símbolos, formatação, atalhos editáveis e RPM privado. R01–R04, R08 e R10.
2. Ferramentas e Git — comandos personalizados, módulos configuráveis, diagnóstico, fetch e remoto autenticado mediante decisão, descarte confirmado. Manter histórico e branches já disponíveis. R05, R06 e R09.
3. Assistência de IA — primeiro resumo e mensagem de commit personalizados com prévia de contexto e provedor autorizado, depois chat, streaming e medição de consumo. R07. Manter o mock local até autorização específica.

Na trilha de integridade de G05.5, priorizar a disputa de duas instâncias pelo mesmo journal e lock, recuperação após interrupção e cancelamento pela interface. Registrar separadamente escrita parcial, falhas físicas e outras combinações concorrentes. Não ampliar resolução de conflitos nem declarar aceite completo antes de tratar os critérios da [ADR 013](../../docs/decisions/013-git-conflict-resolution.md).
