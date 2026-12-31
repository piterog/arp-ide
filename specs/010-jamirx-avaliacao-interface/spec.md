# Especificação: JamirX — avaliação externa pela interface

**Branch atual**: `003-melhorias-piloto` (nenhuma branch foi criada para esta especificação)  
**Criada em**: 2026-12-24  
**Estado**: rascunho  
**Entrada**: decisões do proprietário e [planejamento inicial](../../docs/tasks/003-fila-e-jamirx.md): cliente agente externo que testa funcionalidades pela interface, avalia criticamente e registra achados para decisão humana.

## Cenários de uso e testes

### US1 · Executar um piloto pela interface (P1)

Como proprietário, quero que o JamirX teste uma funcionalidade existente usando a interface do ArP e um projeto de demonstração, para avaliar o fluxo como um usuário.

**Por que esta prioridade**: um piloto demonstra se a avaliação externa é viável antes de ampliar o uso.

**Teste independente**: após verificar o ambiente e o proprietário escolher um fluxo existente, preparar um cenário de demonstração, executar o fluxo pela interface e apresentar o resultado e suas evidências.

**Cenários de aceite**:

1. **Dado** um fluxo existente escolhido pelo proprietário e um projeto de demonstração preparado, **quando** o JamirX executa o cenário, **então** interage com a interface e registra passos, versão avaliada, resultado e evidências disponíveis.
2. **Dado** que a funcionalidade não esteja disponível ou que o ambiente impeça o teste, **quando** o JamirX tentar executar o cenário, **então** informa o impedimento e os passos não executados, sem declarar aprovação.
3. **Dado** um cenário que altera arquivos ou estado Git, **quando** a execução estiver autorizada, **então** as ações ocorrem apenas na demonstração preparada; o ArP e os dados reais não são alvo de alterações pelo JamirX fora desse fluxo.

### US2 · Relatar e avaliar criticamente (P1)

Como proprietário, quero entender se o comportamento observado é um possível defeito, uma sugestão ou um impedimento, para decidir o que investigar ou melhorar.

**Por que esta prioridade**: a utilidade do teste depende de resultados claros e examináveis, incluindo críticas de experiência.

**Teste independente**: produzir um relatório a partir de observações de um cenário de demonstração contendo um desvio, uma oportunidade de melhoria e um impedimento simulado; verificar a classificação e os detalhes de cada achado.

**Cenários de aceite**:

1. **Dado** um resultado diferente do esperado, **quando** houver evidência suficiente para descrevê-lo, **então** o relatório registra um possível bug, resultado esperado e observado, passos e evidências disponíveis, sem afirmar uma causa não demonstrada.
2. **Dado** um comportamento que funciona mas pode melhorar a experiência, **quando** o JamirX o identifica, **então** registra uma sugestão com justificativa para discussão individual pelo proprietário.
3. **Dado** um teste interrompido ou uma observação inconclusiva, **quando** o relatório for entregue, **então** identifica o impedimento ou a incerteza, distingue o que foi observado e indica o que não foi possível avaliar.
4. **Dado** que não haja achados em um cenário, **quando** o relatório for entregue, **então** registra o cenário e seu resultado sem inventar defeitos ou afirmar cobertura geral.

### US3 · Apoiar a decisão humana (P2)

Como proprietário, quero consultar os relatórios e decidir o tratamento de cada achado, para manter controle sobre mudanças e aceite.

**Por que esta prioridade**: as avaliações informam decisões sem transformar sugestões automaticamente em trabalho ou bloqueios.

**Teste independente**: revisar um relatório com as três classificações e decidir o tratamento de cada item sem que o JamirX altere o produto ou crie tarefas automaticamente.

**Cenários de aceite**:

1. **Dado** um relatório com sugestões, **quando** o proprietário o revisa, **então** pode discutir cada sugestão e decidir se será implementada; nenhuma é implementada automaticamente.
2. **Dado** um possível bug ou impedimento, **quando** o proprietário avalia a entrega, **então** dispõe de detalhes e evidências para decidir sua gravidade e tratamento; nenhum resultado isolado declara aceite do produto.
3. **Dado** um relatório inicial concluído, **quando** for armazenado, **então** fica identificado como avaliação externa e acessível junto às evidências locais do projeto.

### Casos limite

- Ambiente visual indisponível, janela incorreta, perda de foco, ação sem confirmação observável ou encerramento inesperado: interromper o cenário afetado e relatar a limitação e o estado conhecido.
- Funcionalidade indisponível, erro do ArP ou resultado ambíguo: registrar o observado e não inferir sucesso, causa ou cobertura ausentes.
- Teste cancelado ou interrompido: indicar cenários concluídos e incompletos; tratar o estado da demonstração como potencialmente alterado.
- Evidência indisponível ou contendo dados sensíveis: não incluí-la sem revisão; indicar a ausência ou redação, sem inventar conteúdo.
- Cenário que possa atingir dados reais, credenciais ou alvos fora da demonstração: interromper e registrar o impedimento; a exceção constitucional para testes externos não autoriza esses alvos. Envio externo de conteúdo permitido segue separadamente as exigências de prévia e autorização específica.

## Requisitos

### Requisitos funcionais

- **FR-001**: O JamirX DEVE avaliar funcionalidades do ArP somente pela interface desktop, observando a tela e interagindo como usuário por mouse e teclado; testes diretos de interfaces técnicas estão fora do escopo.
- **FR-002**: O primeiro teste DEVE usar uma funcionalidade existente escolhida pelo proprietário após verificação do ambiente disponível.
- **FR-003**: Cada avaliação DEVE identificar funcionalidade, versão do ArP, ambiente e cenário, com pré-condições e passos suficientes para reprodução quando possível.
- **FR-004**: Os cenários DEVEM usar projetos e repositórios de demonstração descartáveis preparados para o teste; o JamirX NÃO DEVE alterar o código do ArP nem dados reais para executar o cenário.
- **FR-005**: Cada cenário DEVE registrar resultado esperado, observado, estado de conclusão e evidências disponíveis; etapas não executadas e evidências ausentes DEVEM ser identificadas.
- **FR-006**: Achados DEVEM ser classificados como possível bug, sugestão de melhoria ou impedimento de teste; o relato DEVE separar observação de hipótese e justificar a classificação.
- **FR-007**: A avaliação DEVE incluir análise crítica da experiência observada, sem inventar achados quando não houver evidência.
- **FR-008**: Sugestões DEVEM ser apresentadas para discussão individual; o JamirX NÃO DEVE implementá-las nem abrir ou modificar tarefas automaticamente.
- **FR-009**: Relatórios iniciais DEVEM ser guardados localmente no repositório ArP, identificados como avaliação externa; o local concreto e eventual repositório próprio do cliente permanecem para planejamento.
- **FR-010**: O relatório DEVE apoiar a decisão do proprietário; sugestões não bloqueiam automaticamente a entrega e nenhum relatório, por si só, constitui aceite do produto.
- **FR-011**: Se a avaliação não puder prosseguir com segurança, o JamirX DEVE interromper o cenário afetado, informar motivo, etapas não concluídas e estado conhecido, e não apresentar resultado não observado como aprovado.
- **FR-012**: O JamirX DEVE permitir interromper a execução e registrar resultados parciais disponíveis, sem presumir que uma ação iniciada foi revertida.
- **FR-013**: Evidências NÃO DEVEM expor segredos ou dados reais. A exceção constitucional para testes externos NÃO autoriza testes sobre dados reais nem acesso a credenciais. Envio de conteúdo permitido a serviços externos exige prévia e autorização explícita específica, além das demais condições aplicáveis.
- **FR-014**: O escopo do piloto DEVE ser limitado a um fluxo escolhido; expansão para outras funcionalidades ocorre conforme sua disponibilidade e priorização.

### Entidades principais

- **Avaliação**: funcionalidade, versão, ambiente, cenário, data, estado e relação com relatório.
- **Cenário**: pré-condições, projeto de demonstração, passos, resultados esperados e observados e conclusão.
- **Achado**: classificação, descrição, justificativa, passos, evidências, limitações e decisão humana quando houver.
- **Evidência**: registro disponível do observado, com origem e limitações; ausência ou redação identificada.
- **Relatório**: conjunto de cenários e achados, identificado como avaliação externa e com pendências explícitas.

## Critérios de sucesso

### Resultados mensuráveis

- **SC-001**: Um piloto escolhido pelo proprietário conclui um fluxo existente pela interface e gera relatório identificando versão, cenário, passos e resultado; um piloto bloqueado permanece não concluído e registra o impedimento.
- **SC-002**: Em 100% dos cenários relatados no piloto constam pré-condições, resultado esperado, resultado observado ou motivo da ausência e estado de conclusão.
- **SC-003**: Em 100% dos achados de uma avaliação demonstrativa constam classificação, justificativa, passos relevantes e evidência ou indicação explícita de sua ausência.
- **SC-004**: Um conjunto demonstrativo com possível bug, sugestão e impedimento permite ao proprietário distinguir os três e decidir seu tratamento, sem implementação automática de sugestões.
- **SC-005**: Nos cenários de interrupção e indisponibilidade do ambiente, 100% das etapas não executadas são identificadas no relatório e nenhuma é declarada aprovada.

## Premissas, dependências e limites

- Fedora é o ambiente inicial. O acesso visual e a capacidade de interação ainda precisam ser demonstrados; esta especificação não afirma que uma ferramenta ou piloto já funcione.
- O JamirX é externo ao ArP. Sua arquitetura, dependências, isolamento, retenção de relatórios, limites de execução e eventual repositório próprio serão analisados no planejamento, sem presumir serviços adicionais ou alterações no IPC do produto.
- O proprietário aprovou a direção para ações em fixtures descartáveis ([ADR 036](../../docs/decisions/036-jamirx-fixtures.md)) e a emenda constitucional restrita ([ADR 037](../../docs/decisions/037-proposta-constituicao-jamirx.md)). Os controles, sua aprovação técnica e demonstração no ambiente continuam necessários antes da execução dependente.
- A spec 009 e o fetch continuam com a prioridade registrada. A implementação completa do JamirX não bloqueia automaticamente as demais entregas da 1.0.
- O piloto usa dados sintéticos e fixtures descartáveis; dados reais e credenciais não são autorizados como alvos da exceção constitucional. Chamadas reais de IA e envio externo não são autorizados por esta especificação e dependem separadamente das condições e autorizações aplicáveis.
- Mudanças relevantes de arquitetura exigem ADR e aprovação do proprietário antes da implementação dependente. Nenhum resultado de teste ou aceite é declarado nesta fase.
