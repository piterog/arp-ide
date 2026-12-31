# Plano 009 · Git e IA para ArP 1.0 no Fedora

**Estado:** proposta para revisão, não autorização de implementação nem aceite arquitetural. [Spec](spec.md) · [tarefas](tasks.md) · [pesquisa](research.md) · [validação](quickstart.md).

## Contexto técnico

ArP em Fedora, Tauri 2/Rust, Vue 3/TypeScript, IPC tipado e arquitetura modular. Preservar ADRs 009–013, 021 e 022 e suas condições. Serviços Git existentes em `src-tauri/src/services/git*.rs`, UI em `src/modules/git/`; IA em `src-tauri/src/services/ai_tools.rs`, `ai_mock.rs`, `src/modules/ai/` e `src/modules/settings/AiSettings.vue`. Não adicionar serviço HTTP, shell genérico ou dependência sem justificativa. Nenhuma medição ou implementação é afirmada por este plano.

## Constituição e portões

- **Produto:** decisão do proprietário define 1.0 Fedora por Git e IA; a ADR 027 e a constituição 2.0.0 registram o encerramento do marco MVP, preservando os requisitos não demonstrados como pendentes.
- **Segurança:** projeto confiável, privilégio mínimo, verificação por janela, validação de caminhos, revalidação de estados, confirmações e tratamento de sucesso parcial; manter isolamento de leitura existente e não presumir sua extensão a novas operações.
- **IA:** prévia exata e consentimento a cada envio, segredos excluídos, prompt e resposta não confiáveis; nenhuma execução de comandos, alteração de arquivo, commit ou push pela IA. A ADR 021 cobre geração de commit, não chat.
- **Arquitetura:** cada mudança relevante (stage parcial, descarte/stash, histórico ampliado, configuração inicial e execução de chat) precisa de ADR apropriada com alternativas, limites e aceite do proprietário antes de implementar a parte dependente.
- **Testes e desempenho:** fixtures descartáveis e mocks; operações com prazos, limites e cancelamento, medições de interface e filhos; testes reais de rede/IA apenas com autorização específica e dados sintéticos. Registrar falhas, lacunas e recursos não exercitados.

**Revisão pós-desenho:** projeto proposto não demonstra segurança; a decisão de governança sobre o MVP foi registrada na ADR 027. Os portões são pré-requisitos explícitos nas tarefas; a implementação correspondente continua bloqueada até aprovação e evidências. Pesquisa e desenho independentes podem avançar.

## Prioridade vigente após aceite da US1

Em 30/12/2026, o proprietário aceitou US1 e priorizou US5/T026. O
[plano detalhado US5](us5-mensagens-commit/plan.md) começa por pesquisa/prova de identidade
e orçamento na ADR 035, preservando o bloqueio; integração e liberação por provedor têm
portões próprios. A sequência original abaixo é histórica, não exige concluir US2–US4
antes de US5. Preferências atuais são reutilizadas sem antecipar a primeira abertura US4.

## Sequência original

1. Inventário e matriz de capacidades/formatos, plano da interface e decisões de governança. Partir da proposta [006](../006-git-visual-atalhos/spec.md) sem presumir seu aceite.
2. Desenhar e demonstrar em fixtures os mecanismos; produzir ADRs para cada risco antes da implementação correspondente.
3. Git diário e remoto; depois seleção parcial, descarte e stash; depois histórico/branches/conflitos. Cada fatia inclui contrato, testes, UI e evidência.
4. Configuração inicial e posterior de provedores; consolidar commits; desenhar e implementar chat por fatias independentes após ADR, sempre com mock antes de chamadas reais.
5. Revisão integrada Fedora: regressões, desempenho, acessibilidade, instruções, evidências, pendências e aceite 1.0 pelo proprietário.

Git e pesquisa da IA podem avançar independentemente, mas tarefas que alteram os mesmos contratos ou arquivos devem ser sequenciais. Este plano não determina inclusão automática de todas as possibilidades da CLI Git.

## Artefatos

[Modelo](data-model.md), [contratos propostos](contracts/interface.md), [roteiro de validação](quickstart.md) e [tarefas](tasks.md). Soluções e formatos suportados serão detalhados em ADRs e testes antes de operações privilegiadas.

O [detalhamento da US1](us1-git-diario/plan.md) organiza o fechamento de Git diário e remoto, suas evidências e condições de aceite, preservando T006–T009 como fila de referência.

## Detalhamento US4 · preferências e primeira abertura

Escopo: T022–T024 e subfila T035–T045. Preservar as preferências atuais e a escolha
v1, incluindo `none`; não habilitar geração bloqueada pela ADR 035. Trabalhar em duas
fatias: primeiro gravação condicional nas preferências já vinculadas ao workspace;
depois acesso inicial sem workspace e integração da tela. A segunda não decorre da
primeira e exige prova própria de armazenamento e projeto futuro.

Sequência: (1) fechar ameaça, inventário de escritores, revisões e resultado incerto;
(2) propor e testar coordenação e identidade de diretório em processos separados e
namespaces, preservando a ADR 033; (3) após aceite do mecanismo e seus limites,
implementar comparação/gravação no backend e adaptar IPC e preferências na mesma
fatia; (4) decidir e demonstrar a política de armazenamento sem workspace antes da
janela principal; (5) integrar interface inicial, testes desktop e documentação.
Se o mecanismo não comprovar uma garantia, recusar a operação afetada, sem declarar
a história concluída. A aprovação da direção por revisão não selecionou uma primitiva.

**Portões ainda não resolvidos:** coordenação contra troca/restauração do caminho,
versões antigas e processos não cooperativos; resultado após falha de sincronização;
revisão de ausência e migração v1; política de sobreposição XDG/projeto futuro. Não
há solução aprovada para esses pontos. A [pesquisa](research.md) registra o estado;
desenvolvimento dependente permanece bloqueado, mas pesquisa e provas podem avançar.


## Detalhamento US5 · T026

[Plano de execução](us5-mensagens-commit/plan.md),
[pesquisa](us5-mensagens-commit/research.md), [modelo](us5-mensagens-commit/data-model.md),
[contratos propostos](us5-mensagens-commit/contracts/interface.md) e
[validação](us5-mensagens-commit/quickstart.md). Subfila canônica em tasks.md, sem
redefinir T025, aceite US1, portões US4 ou autorização de chamadas reais. Nenhuma
primitiva/versão é declarada aceita por esse planejamento.


## Incremento posterior · modelos e preferências de commit · 31/12/2026

[Plano complementar US4/US5](us5-mensagens-commit/preferencias.md), prioridade P2,
solicitado sem urgência: modelo selecionável, coautoria de IA, idioma, branch/tarefa
e estilo. Subfila T108–T120 em tasks.md, sem substituir/renumerar tarefas existentes
ou interromper T094–T096. Histórico de commits anteriores foi retirado pelo proprietário.
Catálogo interno não autoriza executar CLI ou enviar contexto; storage/permit seguem
portões existentes. Modelo/contratos/pesquisa/quickstart detalhados na subpasta US5.
