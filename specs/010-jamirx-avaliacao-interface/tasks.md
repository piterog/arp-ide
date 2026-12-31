---
description: "Fila do cliente externo JamirX para avaliação crítica pela interface"
---

# Tarefas: JamirX — avaliação externa pela interface

**Entrada:** [spec](spec.md), [plano](plan.md), [pesquisa](research.md), [modelo](data-model.md), [contrato](contracts/avaliacao.md) e [roteiro](quickstart.md). Tarefas abertas são propostas, não funcionalidades ou testes concluídos. A prioridade de fetch na [fila 009](../009-fedora-git-ia-1-0/tasks.md) permanece.

**Formato:** `- [ ] T001 [P?] [USn?] ação e caminho`; `[P]` indica tarefas com pré-requisitos concluídos, arquivos diferentes e sem dependência entre si. As histórias incluem testes porque a spec exige cenários e evidências. A exceção constitucional não autoriza dados reais nem credenciais como alvos dos testes; publicação e envio externo de conteúdo permitido dependem separadamente das autorizações aplicáveis, incluindo prévia e autorização específica para provedores externos.

**Caminhos futuros:** a linguagem e a localização do cliente ainda não foram escolhidas. As tarefas de implementação e testes apontam para `docs/decisions/038-jamirx-arquitetura.md`, onde T004 deve registrar os caminhos concretos de código, testes, fixtures e relatórios antes de trabalho dependente. Não criar esses caminhos nem escolher stack por suposição; após aceite da ADR, atualizar esta fila com caminhos exatos, preservando IDs e dependências.

T033 foi inserida antes de T018 para preservar os IDs existentes; a execução segue as dependências, não a ordem numérica isolada.

## Fase 1 · Preparação

**Objetivo:** produzir informação suficiente para decidir um mecanismo sem tocar a sessão cotidiana ou dados reais.

- [X] T001 [P] Inventariar ambiente Fedora, sessão gráfica, captura e entrada disponíveis sem interagir com janelas existentes; registrar versões, comandos de leitura e resultados em `docs/evidence/013-jamirx-ambiente.md`.
- [X] T002 [P] Comparar candidatos de sessão gráfica dedicada e isolamento de arquivos, processos, rede e credenciais com documentação e restrições observáveis; registrar opções, custos, limitações e provas necessárias em `docs/evidence/014-jamirx-candidatos.md`.
- [X] T003 Definir a matriz de ameaças, pré-condições, ações permitidas, sentinelas sintéticas, critérios de interrupção e resultados esperados em `specs/010-jamirx-avaliacao-interface/quickstart.md`, usando T001–T002 e sem declarar isolamento demonstrado.

## Fase 2 · Fundação e portões

**Objetivo:** aprovar mecanismo técnico e demonstrar suas garantias antes de executar testes mutáveis do JamirX. A constituição 3.0.0 exige ADR aprovada e controles demonstrados no ambiente antes da execução dependente; a aprovação da ADR não é prova das garantias.

- [ ] T004 Elaborar `docs/decisions/038-jamirx-arquitetura.md` com opções e escolha proposta, caminhos concretos de código/testes/fixtures/relatórios, justificativa de dependências, proteção da sessão e dados reais, identidade do alvo, isolamento, consentimento, estados de erro, limites e limpeza; apresentar ao proprietário e obter aprovação antes de implementação dependente. Parcial: direção e candidata complementar da `docs/decisions/039-jamirx-configuracao.md` aprovadas para preparar provas; preparação do experimento em `docs/decisions/040-jamirx-foco-weston.md` aprovada; `docs/decisions/041-jamirx-experimento-grafico.md` registra escopo e bloqueios e `docs/decisions/042-jamirx-emissor-sintetico.md` propõe o emissor. Configuração efetiva e controles pendentes.
- [ ] T005 Atualizar os caminhos das tarefas dependentes em `specs/010-jamirx-avaliacao-interface/tasks.md` conforme `docs/decisions/038-jamirx-arquitetura.md` aprovada; preservar histórias, portões e IDs e registrar divergências antes de prosseguir.
- [ ] T006 Especificar e preparar, nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`, provas controladas para `Fixture.identidade` e `Alvo.identidade` de `specs/010-jamirx-avaliacao-interface/data-model.md`, além de janela errada, recusa de acesso a dados e credenciais representados por sentinelas sintéticas, rede e perda de sessão; registrar roteiro e critérios em `docs/evidence/015-jamirx-isolamento.md`. Parcial: roteiro, modelos sintéticos em memória, sondas locais e modelo sintético de foco criados; revisão de fronteiras e provas futuras em `docs/evidence/024-jamirx-fronteiras-bootstrap.md`; configuração final e demais provas continuam pendentes.
- [ ] T007 Após aprovação de T004 e conclusão de T005–T006, preparar o mecanismo candidato de isolamento e interação nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para as provas sintéticas em `docs/evidence/015-jamirx-isolamento.md`; não executar o JamirX nem o piloto mutável antes dos portões de T008–T009.
- [ ] T008 Após T004–T007 e autorizações aplicáveis, executar as provas do mecanismo candidato de T007 em ambiente de demonstração e registrar comandos, versões, resultados e limites em `docs/evidence/015-jamirx-isolamento.md`; se um controle falhar ou não puder ser demonstrado, manter a execução dependente indisponível.
- [ ] T009 Definir por medição e registrar em `docs/decisions/038-jamirx-arquitetura.md` prazos, máximo de ações/capturas/tamanho, concorrência, estado incerto, encerramento e retenção; obter aceite aplicável e comprovar cancelamento, falhas e limpeza em `docs/evidence/015-jamirx-isolamento.md`.
- [ ] T010 Definir e testar, nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`, modelo compartilhado de `Avaliação.estado`, `Avaliação.alvo` e `Avaliação.fixture` conforme `specs/010-jamirx-avaliacao-interface/data-model.md`; implementar revalidação do alvo e exclusão mútua para uma avaliação no piloto.
- [ ] T011 Com base em T008–T009, inventariar fluxos existentes acessíveis em `docs/evidence/016-jamirx-piloto.md`, apresentar opções ao proprietário e registrar sua escolha; nenhum fluxo ou aceite deve ser presumido.

**Marco:** T004 aprovado, T008–T009 demonstrados no ambiente e T011 escolhido antes da execução mutável do piloto. Se a barreira falhar, relatar bloqueio em vez de tentar contorná-la.

## Fase 3 · US1 — Executar piloto pela interface (P1)

**Objetivo:** avaliar um fluxo existente pela tela, com mouse e teclado, em fixture escolhida e com relatórios de execução básicos.

**Teste independente:** executar o fluxo escolhido em demonstração e apresentar etapas, versão, resultado e evidências; indisponibilidade deve gerar impedimento, não aprovação.

- [ ] T012 [P] [US1] Criar regressões, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para `Cenário.estado`, `Passo.ação` e `Passo.observação` de `specs/010-jamirx-avaliacao-interface/data-model.md`, incluindo passo não executado, cancelamento, estado incerto e registro básico local com falha de gravação explícita.
- [ ] T013 [P] [US1] Criar regressões, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para alvo incorreto, perda de identidade, captura indisponível, foco errado e bloqueio antes de ação; usar `specs/010-jamirx-avaliacao-interface/contracts/avaliacao.md` como contrato.
- [ ] T014 [US1] Após T012–T013, implementar modelos e transições de `Cenário.estado`, `Passo.ação` e `Passo.observação` de `specs/010-jamirx-avaliacao-interface/data-model.md`, nos caminhos de código aprovados em `docs/decisions/038-jamirx-arquitetura.md`.
- [ ] T015 [US1] Implementar interação visual com mouse e teclado, validação e revalidação de `Fixture.identidade` e `Alvo.identidade` conforme `specs/010-jamirx-avaliacao-interface/data-model.md`, recusa e interrupção nos caminhos de código aprovados em `docs/decisions/038-jamirx-arquitetura.md`, aplicando T008–T010 e `specs/010-jamirx-avaliacao-interface/contracts/avaliacao.md` sem acesso direto às interfaces técnicas do ArP.
- [ ] T016 [US1] Preparar o roteiro e fixture descartável para o fluxo escolhido em `docs/evidence/016-jamirx-piloto.md`, incluindo passos, esperado, versão e limites; usar somente os caminhos de fixture aprovados em `docs/decisions/038-jamirx-arquitetura.md`.
- [ ] T017 [US1] Após T012, implementar registro básico local identificado como avaliação externa nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`, com versão, ambiente, cenário, passos, esperado, observado, evidências ou ausência e estado ou impedimento; aplicar `Relatório.estado`, `Relatório.cenários` e `Relatório.achados` de `specs/010-jamirx-avaliacao-interface/data-model.md`, incluindo falha de gravação explícita e resultado parcial quando possível.
- [ ] T033 [US1] Após T008–T010 e T012–T017, validar em provas sintéticas controladas a integração efetiva do JamirX com o mecanismo e a sessão aprovados em `docs/decisions/038-jamirx-arquitetura.md`, repetindo a matriz de ameaças T003 de `specs/010-jamirx-avaliacao-interface/quickstart.md`, P01–P12 de `docs/evidence/015-jamirx-isolamento.md` e os controles de T008–T009, inclusive revogação, perda do supervisor, concorrência, armazenamento e comunicação inesperada. O piloto T018 não faz parte desta repetição. Registrar versões, comandos, resultados e limites em `docs/evidence/015-jamirx-isolamento.md`; bloquear o piloto se qualquer controle falhar ou não puder ser demonstrado e revalidar controles afetados após mudanças na configuração.
- [ ] T018 [US1] Após T008–T017, T033 e autorizações aplicáveis, executar o piloto pela interface, gerar o registro básico de T017 e registrar evidências ou bloqueios e versões em `docs/evidence/016-jamirx-piloto.md`; não declarar sucesso se o fluxo não terminar.

## Fase 4 · US2 — Relatar e avaliar criticamente (P1)

**Objetivo:** classificar observações e apresentar análise crítica fundamentada, incluindo falhas de teste e ausência de evidência.

**Teste independente:** com observações sintéticas, produzir relatório com possível bug, sugestão e impedimento, conferindo passos, justificativas e evidências ou ausência.

- [ ] T019 [P] [US2] Criar regressões com observações sintéticas, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para `Achado.classificação`, `Achado.evidências` e `Achado.decisão` de `specs/010-jamirx-avaliacao-interface/data-model.md`, incluindo ausência de achados e hipóteses não comprovadas.
- [ ] T020 [P] [US2] Criar regressões, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para `Evidência.referência` e `Evidência.revisão` de `specs/010-jamirx-avaliacao-interface/data-model.md`, incluindo evidência ausente, redação, dado sensível, falha de gravação e recusa de envio sem prévia e autorização específica.
- [ ] T021 [US2] Após T019–T020, implementar os modelos de `Achado.classificação`, `Achado.evidências`, `Achado.decisão`, `Evidência.referência` e `Evidência.revisão` conforme `specs/010-jamirx-avaliacao-interface/data-model.md`, nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`.
- [ ] T022 [US2] Implementar avaliação crítica baseada em observações e evidências sintéticas, com limites, recusa de envio externo sem prévia/autorização específica e sem inventar achados, nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`; aplicar `specs/010-jamirx-avaliacao-interface/contracts/avaliacao.md`.
- [ ] T023 [US2] Após T017, ampliar o registro básico com classificação e análise crítica, preservando geração e gravação local de `Relatório.estado`, `Relatório.cenários` e `Relatório.achados` de `specs/010-jamirx-avaliacao-interface/data-model.md`, nos caminhos aprovados em `docs/decisions/038-jamirx-arquitetura.md`, com falha explícita e resultado parcial quando possível.
- [ ] T024 [US2] Validar o relatório com as três classificações e caso sem achados usando dados sintéticos, registrando comandos, resultados e ausências em `docs/evidence/017-jamirx-relatorios.md` conforme `specs/010-jamirx-avaliacao-interface/quickstart.md`.

## Fase 5 · US3 — Apoiar a decisão humana (P2)

**Objetivo:** apresentar relatórios locais para decisão individual sem implementar sugestões nem transformar achados em tarefas automaticamente.

**Teste independente:** revisar relatório sintético com as três classificações, decidir o tratamento de cada item e confirmar que nenhuma alteração automática de produto ou tarefas ocorreu.

- [ ] T025 [P] [US3] Criar regressões de apresentação e persistência, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para `Relatório.estado`, `Relatório.cenários` e `Relatório.achados` de `specs/010-jamirx-avaliacao-interface/data-model.md`, incluindo relatório parcial e falha de gravação.
- [ ] T026 [P] [US3] Criar regressões, nos caminhos de testes aprovados em `docs/decisions/038-jamirx-arquitetura.md`, para revisão de `Achado.decisão` de `specs/010-jamirx-avaliacao-interface/data-model.md` e ausência de criação automática de tarefas, alterações no produto ou aceite automático.
- [ ] T027 [US3] Após T025–T026, implementar apresentação local identificada como avaliação externa e revisão de `Achado.decisão` conforme `specs/010-jamirx-avaliacao-interface/data-model.md`, nos caminhos de código e relatórios aprovados em `docs/decisions/038-jamirx-arquitetura.md`.
- [ ] T028 [US3] Demonstrar revisão humana com relatório sintético de bug, sugestão e impedimento e registrar decisões e limites em `docs/evidence/017-jamirx-relatorios.md`, sem executar automaticamente as sugestões.

## Fase 6 · Finalização e preocupações transversais

- [ ] T029 Executar os testes pertinentes, incluindo limites de recursos, perda de foco, revogação e término abrupto definidos em `specs/010-jamirx-avaliacao-interface/quickstart.md`; registrar comandos, resultados e não executados em `docs/evidence/015-jamirx-isolamento.md` e `docs/evidence/016-jamirx-piloto.md`.
- [ ] T030 Conferir evidências e privacidade, ausência de dados reais e cumprimento dos portões das ADRs 036–038; registrar riscos e pendências em `docs/evidence/016-jamirx-piloto.md`.
- [ ] T031 Atualizar `docs/tasks/003-fila-e-jamirx.md`, `docs/ROADMAP.md` e `CHANGELOG.md` conforme comportamento efetivamente demonstrado, sem afirmar aceite de testes não executados.
- [ ] T032 Apresentar ao proprietário cenários, resultados, sugestões, impedimentos e riscos registrados em `docs/evidence/016-jamirx-piloto.md` e `docs/evidence/017-jamirx-relatorios.md` para avaliação do piloto.

## Dependências e ordem

- T001 e T002 são pesquisas independentes; T003 depende de ambas. T004 depende de T003 e exige aprovação do proprietário antes de T005–T010 e implementação dependente. T006 prepara provas; T007 prepara o mecanismo candidato; T008–T009 executam e registram provas no ambiente. T010 define fundação compartilhada; T011 depende das provas e da escolha do proprietário.
- US1 exige a fundação e fluxo escolhido; T012–T013 precedem implementação e T017 fornece o registro básico. T033 demonstra os controles da integração efetiva antes de T018; o piloto depende de T008–T017, T033 e autorizações aplicáveis.
- US2 pode ser desenvolvida e testada com observações sintéticas após fundação e aprovação técnica; não pressupõe conclusão do piloto. T019–T020 precedem T021–T023; T023 também depende do registro básico T017. A integração com observações reais depende de US1.
- US3 pode ser verificada com relatório sintético após fundação e aprovação técnica, sem esperar piloto; a integração com o relatório produzido por US2 depende de T023. T025–T026 precedem T027.
- A finalização depende das tarefas correspondentes e não marca testes ausentes como aprovados. Alterações em arquivos comuns e decisões compartilhadas são sequenciais.

## Exemplos de paralelismo

- Preparação: T001 e T002 escrevem evidências distintas; T003 aguarda ambas.
- US1: T012 e T013 podem ser desenvolvidas em arquivos de teste distintos após os portões de arquitetura; T014–T015 aguardam as regressões pertinentes.
- US2: T019 e T020 podem usar arquivos de teste distintos após os portões de arquitetura; T021–T023 aguardam os resultados pertinentes e T023 também depende de T017.
- US3: T025 e T026 podem usar arquivos de teste distintos após os portões de arquitetura; T027 aguarda ambas.

## Estratégia incremental

Primeiro preparar e obter aceite da arquitetura, demonstrar as barreiras e escolher o fluxo. O menor incremento utilizável é US1 com registro básico e validação do piloto; US2 acrescenta avaliação crítica estruturada e US3 a revisão humana. A spec completa requer as três histórias, não apenas US1. Nenhum fluxo em fixtures mutáveis será executado antes de atender os controles exigidos pela constituição e ADRs.
