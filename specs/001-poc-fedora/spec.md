# Feature Specification: PoC do ArP no Fedora

**Feature Branch**: sem branch; Git não inicializado. Identificador: `001-poc-fedora`.

**Created**: 2026-12-01

**Status**: Esclarecida — pronta para planejamento; implementação e validação pendentes.

**Input**: User description: "Conduzir o projeto pelo Spec Kit, preservando decisões existentes,
pausando para esclarecer dúvidas. Usar este computador com Fedora 45 Workstation como referência;
objetivar compatibilidade futura com outras distribuições Linux; aceitar projetos PHP 7 em diante,
incluindo PHP 7. Testar PHP sem framework com Composer e Laravel."

## Clarifications

### Session 2026-12-01

- Q: Este computador com Fedora 45 será a referência da PoC? → A: Sim; outras distribuições
  Linux também são objetivo futuro, com suporte a validar gradualmente.
- Q: A versão mínima inclui PHP 7 ou começa no PHP 8? → A: Inclui PHP 7 e versões posteriores;
  o limite inferior é PHP 7.0.
- Q: Quais frameworks precisam entrar nos primeiros testes? → A: PHP sem framework com
  Composer e Laravel (opções A e B); Symfony não integra a validação inicial.
- Q: Qual é a versão mais antiga do Laravel que o ArP precisa atender? → A: Laravel 6;
  versões posteriores também integram a faixa-alvo.
- Q: A PoC deve exigir inteligência Eloquent/Facades ou avaliar e registrar limitações? → A:
  Testar esses recursos e registrar limitações, sem exigir cobertura completa agora (opção A).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Editar arquivos sem perder conteúdo (Priority: P1)

Como proprietário, quero abrir um projeto de demonstração, editar e salvar arquivos, verificar
alterações e usar teclado e clipboard, para avaliar se a base da IDE serve ao trabalho cotidiano.

**Why this priority**: edição e integridade de arquivos são condições para todo uso posterior.

**Independent Test**: executar a sequência de edição em arquivos conhecidos e comparar o conteúdo
final, sem depender de IA, terminal ou inteligência de linguagem.

**Acceptance Scenarios**:

1. **Given** um projeto de demonstração autorizado, **When** abro, edito, salvo e reabro um
   arquivo, **Then** o conteúdo corresponde à edição e preserva encoding e finais de linha.
2. **Given** texto com acentos, caracteres não latinos e composição de entrada, **When** digito,
   seleciono e copio/colo, **Then** o conteúdo permanece íntegro e o foco de teclado funciona.
3. **Given** um arquivo alterado no editor e externamente, **When** tento salvar,
   **Then** recebo indicação de conflito e nenhuma versão é sobrescrita silenciosamente.
4. **Given** duas versões conhecidas de um arquivo, **When** abro a comparação,
   **Then** adições e remoções correspondem às diferenças reais.
5. **Given** edição não salva, **When** ocorre falha simulada e reabro o protótipo,
   **Then** posso recuperar o buffer sem sobrescrever uma alteração externa.
6. **Given** o ambiente já preparado e a rede indisponível, **When** repito edição, navegação,
   busca e ferramentas locais, **Then** os recursos locais não exigem cadastro ou conexão.

---

### User Story 2 - Trabalhar com PHP 7 e posteriores (Priority: P1)

Como desenvolvedor, quero sugestões de classes e métodos, navegação para definições e referências
e indicação de problemas em projetos PHP 7.0 ou posteriores, para avaliar a utilidade da IDE
antes de investir na implementação completa.

**Why this priority**: o suporte a projetos PHP, incluindo os antigos, define o valor do ArP.

**Independent Test**: usar projetos pequenos com resultados esperados conhecidos para cada
versão-alvo avaliada, cobrindo PHP sem framework com Composer e Laravel, sem depender de Git
ou IA.

**Acceptance Scenarios**:

1. **Given** um projeto de demonstração compatível com PHP 7.0, **When** peço sugestões,
   definição e referências de uma classe ou método conhecido, **Then** os resultados correspondem
   ao código e não exigem modernizar o projeto para obter esses recursos.
2. **Given** projetos de versões posteriores, **When** repito os mesmos recursos e introduzo
   erros conhecidos, **Then** navegação e indicação de problemas são verificadas por versão.
3. **Given** ferramentas ausentes ou incompatíveis com o projeto, **When** solicito o recurso,
   **Then** vejo a limitação e sua causa, sem declaração falsa de suporte.
4. **Given** uma solicitação em andamento, **When** cancelo ou fecho o projeto,
   **Then** o trabalho termina e resultados obsoletos não substituem os atuais.
5. **Given** projetos de demonstração PHP sem framework com Composer e projetos Laravel da
   matriz definida, incluindo Laravel 6 em uma versão PHP compatível, **When** verifico sugestões de classes/métodos, definição, referências
   e indicação de problemas, **Then** os resultados são conferidos e registrados
   separadamente por tipo de projeto e versão.
6. **Given** exemplos conhecidos de Eloquent e Facades em cada projeto Laravel da matriz,
   **When** avalio sugestões e navegação, **Then** registro resultados e limitações por caso;
   falhas desses recursos exploratórios não são ocultadas nem exigem cobertura completa para
   concluir a PoC. Falhas em classes e métodos PHP convencionais continuam bloqueantes.

---

### User Story 3 - Validar ferramentas locais (Priority: P2)

Como proprietário, quero executar um terminal autorizado, pesquisar arquivos e realizar o ciclo
básico de versionamento em repositórios de demonstração, sem expor projetos profissionais.

**Why this priority**: esses fluxos verificam se a base escolhida atende ao trabalho diário.

**Independent Test**: usar diretório descartável e repositório remoto local, sem autenticação
externa e sem depender de IA ou inteligência PHP.

**Acceptance Scenarios**:

1. **Given** um projeto confiável e terminal aberto por minha ação, **When** executo um comando
   de demonstração e redimensiono o painel, **Then** entrada, saída e dimensões funcionam.
2. **Given** alterações conhecidas, **When** consulto status/diff, seleciono alterações, crio um
   commit e sincronizo com o remoto local, **Then** os estados e arquivos são os esperados.
3. **Given** uma operação que falha ou sincronização com conflito, **When** ela termina,
   **Then** recebo erro explícito e o estado local é preservado, inclusive em sucesso parcial.
4. **Given** arquivos com resultados de busca conhecidos e padrões de exclusão,
   **When** pesquiso e depois cancelo, **Then** vejo apenas resultados permitidos e a busca para.
5. **Given** arquivo modificado externamente, **When** retorno à aplicação,
   **Then** a mudança é detectada sem apagar conteúdo ainda não salvo.

---

### User Story 4 - Verificar limites de acesso e segredos (Priority: P1)

Como proprietário, quero comprovar que entradas inválidas e projetos não confiáveis não provocam
acessos ou execução indevidos e que dados sensíveis ficam protegidos.

**Why this priority**: a PoC não pode justificar uma base que comprometa dados ou o computador.

**Independent Test**: usar arquivos sentinela e segredos fictícios, sem qualquer credencial real.

**Acceptance Scenarios**:

1. **Given** entradas malformadas, caminhos que escapam do projeto ou links para fora dele,
   **When** solicito uma operação sem autorização correspondente, **Then** ela é negada e os
   arquivos sentinela permanecem intactos.
2. **Given** um projeto não confiável com comandos ou regras próprias, **When** o abro,
   **Then** nada é executado e suas regras não reduzem as políticas globais.
3. **Given** um segredo fictício, **When** testo armazenamento e recuperação autorizados,
   **Then** o valor não aparece em arquivos compartilháveis, logs ou exportações.
4. **Given** o cofre indisponível, **When** tento usar a credencial,
   **Then** a operação falha com mensagem clara, sem armazenamento alternativo em texto aberto.

---

### User Story 5 - Avaliar sugestão de commit sem envio externo (Priority: P2)

Como proprietário, quero visualizar o contexto e testar regras de mensagem de commit por projeto
com respostas simuladas, para verificar o controle do fluxo sem enviar código a provedores.

**Why this priority**: valida a personalização e o consentimento sem custos ou exposição de dados.

**Independent Test**: usar alterações e segredos fictícios com respostas simuladas determinísticas.

**Acceptance Scenarios**:

1. **Given** alterações selecionadas e não selecionadas para commit, **When** peço uma sugestão,
   **Then** vejo o contexto que seria usado, contendo por padrão somente as selecionadas.
2. **Given** regras de um projeto confiável, **When** recebo a sugestão simulada,
   **Then** posso revisá-la e editá-la, sem execução automática ou comunicação externa.
3. **Given** um segredo fictício ou instrução maliciosa no diff, **When** preparo o contexto,
   **Then** o segredo é excluído e o conteúdo não altera as permissões do assistente.
4. **Given** contexto preparado, **When** as alterações mudam antes da confirmação,
   **Then** a sugestão anterior é invalidada ou exige nova revisão explícita do contexto.
5. **Given** geração simulada em andamento, **When** cancelo ou ocorre erro,
   **Then** vejo o estado final e nenhum commit ou comando é executado.

---

### User Story 6 - Decidir com evidências se a base deve avançar (Priority: P1)

Como proprietário, quero um relatório reproduzível de funcionamento, consumo e limitações para
decidir entre seguir com a fundação modular ou revisar riscos da PoC.

**Why this priority**: a entrega é uma decisão informada, não uma declaração de produto pronto.

**Independent Test**: revisar o relatório, conferir rastreabilidade dos resultados e repetir as
medições documentadas sem depender de uma aprovação prévia das tecnologias.

**Acceptance Scenarios**:

1. **Given** este computador com Fedora 45, **When** realizo as medições,
   **Then** o relatório identifica ambiente, hardware, versões, projeto e condições de teste.
2. **Given** as medições disponíveis do ArP, **When** reviso o desempenho,
   **Then** o relatório distingue medidas da árvore completa, explica o método e apresenta os
   valores observados sem tratar metas propostas como resultados. O proprietário dispensou a
   comparação com PhpStorm em 2026-12-08.
3. **Given** sessões com serviços ativos, **When** cancelo e fecho o protótipo,
   **Then** não permanecem processos de sessão atribuíveis a ele.
4. **Given** qualquer cenário com falha ou não executado, **When** reviso o relatório,
   **Then** encontro a evidência ou impedimento e a recomendação de seguir ou revisar; a etapa
   seguinte não começa sem aprovação do proprietário.

### Edge Cases

- Arquivo sem permissão, removido ou alterado durante a leitura/escrita: erro explícito sem
  sobrescrita nem perda de buffer.
- Caminhos com espaços, Unicode, links simbólicos e alteração do destino durante a operação:
  autorização reavaliada e acesso indevido bloqueado.
- Projeto vazio, arquivo grande ou ferramenta ausente: estado explicativo e operação limitada;
  ausência de resultado não equivale a sucesso.
- Saída intensa no terminal, muitos resultados de busca e serviço de linguagem sem resposta:
  recursos limitados, cancelamento e encerramento verificáveis.
- Projeto PHP 7 aberto em máquina com ferramentas executadas em PHP mais recente: declarar
  separadamente a versão do projeto e os requisitos de execução das ferramentas.
- Cofre bloqueado ou indisponível: sem fallback para arquivo com segredo em texto aberto.
- Ambiente sem acesso gráfico, sem editor de comparação ou sem ferramenta de medição:
  documentar bloqueio; não substituir medição real por estimativa ou simulação.
- Distribuição Linux diferente do Fedora: registrar como fora da validação desta PoC, sem
  declarar compatibilidade universal comprovada.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A PoC DEVE usar este computador com Fedora 45 Workstation e registrar hardware,
  versões e condições de execução, sem usar projetos profissionais como dados de teste. (US6)
- **FR-002**: O usuário DEVE abrir, editar, salvar, reabrir e comparar arquivos de demonstração,
  preservando conteúdo, encoding e finais de linha. (US1)
- **FR-003**: Edição DEVE suportar composição de entrada, Unicode, clipboard e ações por teclado;
  conflitos com atalhos do ambiente DEVEM ser registrados. (US1)
- **FR-004**: Alterações externas e buffers não salvos DEVEM ser protegidos contra sobrescrita
  silenciosa, inclusive após falha simulada e recuperação. (US1, US3)
- **FR-005**: A faixa-alvo dos projetos DEVE começar no PHP 7.0 e incluir versões posteriores;
  a matriz de validação DEVE identificar cada versão avaliada e limitações, sem transformar
  ausência de teste em suporte comprovado. (US2)
- **FR-006**: Sugestões de classes/métodos, definição, referências e indicação de problemas
  DEVEM ser verificadas com resultados conhecidos por versão avaliada. (US2)
- **FR-007**: Os projetos de demonstração DEVEM incluir PHP sem framework com Composer e
  Laravel 6 ou posterior, com resultados registrados por versão e tipo de projeto. A matriz
  DEVE respeitar as combinações compatíveis de PHP e Laravel; os dois limites mínimos
  não implicam compatibilidade entre si. Symfony não integra a validação inicial. Chamadas
  dinâmicas Eloquent/Facades DEVEM ser testadas com limitações registradas; cobertura completa
  desses casos NÃO É condição de aprovação da PoC. O aceite básico de classes e métodos
  PHP convencionais permanece obrigatório. (US2)
- **FR-008**: O usuário DEVE abrir um terminal autorizado com diretório do projeto, enviar
  entrada, receber saída, redimensionar e encerrar a sessão. (US3)
- **FR-009**: A PoC DEVE demonstrar status, diferenças, seleção/remoção de alterações para commit,
  commit, pull e push em repositório remoto local; erros e sucesso parcial DEVEM ser visíveis.
  Autenticação real não faz parte desta validação. (US3)
- **FR-010**: Busca DEVE respeitar exclusões, apresentar resultados incrementais e permitir
  cancelamento; alterações externas DEVEM ser detectadas. (US3)
- **FR-011**: Operações privilegiadas DEVEM rejeitar entradas inválidas e caminhos não
  autorizados, sem execução irrestrita de shell nem ações automáticas em projeto não confiável.
  (US4)
- **FR-012**: Segredos fictícios DEVEM testar o cofre e a ausência de vazamento em logs,
  configurações e exportações; cofre indisponível DEVE causar falha segura. (US4)
- **FR-013**: A sugestão simulada de commit DEVE mostrar o contexto selecionado, excluir segredos
  fictícios e aplicar regras somente de projeto confiável, sem enviar código externamente. (US5)
- **FR-014**: Respostas simuladas DEVEM permitir revisão, edição, cancelamento e erro explícito;
  alterações posteriores do contexto exigem nova revisão. A simulação NÃO DEVE executar
  comandos, modificar arquivos ou realizar commit/push. (US5)
- **FR-015**: Toda operação longa DEVE permitir cancelamento e ter limites de recursos;
  encerramento DEVE liberar recursos e processos vinculados à sessão. (US2–US6)
- **FR-016**: Recursos locais DEVEM ser avaliados offline após preparação do ambiente, sem
  necessidade de cadastro, backend remoto ou envio de dados de projeto. (US1–US4)
- **FR-017**: O relatório DEVE registrar medições disponíveis de memória da árvore completa,
  CPU, inicialização, latências e processos residuais, com cenários e impedimentos explícitos.
  Comparação com PhpStorm foi dispensada pelo proprietário. (US6)
- **FR-018**: Cada cenário DEVE ter resultado aprovado, falhou ou não executado, com evidência
  ou impedimento e instruções de reprodução. Nenhuma falha pode ser ocultada. (US6)
- **FR-019**: O relatório DEVE propor seguir ou revisar a base; mudanças relevantes exigem ADR
  e aprovação. A implementação da fundação modular depende da decisão do proprietário. (US6)
- **FR-020**: Compatibilidade futura com outras distribuições Linux DEVE permanecer como objetivo
  de portabilidade; esta PoC NÃO DEVE declarar suporte comprovado fora do ambiente testado. (US6)

### Key Entities *(include if feature involves data)*

- **Projeto de demonstração**: conjunto identificado de arquivos e dependências fictícias,
  versão-alvo de PHP, nível de confiança e resultados esperados; nunca um projeto profissional.
- **Ambiente de validação**: hardware, distribuição, sessão gráfica, versões e ferramentas,
  associado às execuções e condições de cache.
- **Cenário e resultado**: identificador, história/requisito coberto, preparação, passos,
  resultado esperado, estado observado, evidência redigida e impedimentos.
- **Sessão de ferramenta**: projeto autorizado, operação, estado de execução, cancelamento e
  encerramento; resultados pertencem à sessão que os originou.
- **Contexto de sugestão**: alterações autorizadas, regras de projeto confiável, exclusões,
  revisão do usuário e identificação de mudança posterior do conteúdo.
- **Relatório de decisão**: execuções, medições, limitações por versão, riscos, alternativas,
  recomendação e decisão explícita do proprietário, quando obtida.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% dos cenários de aceite possuem estado explícito e evidência reproduzível ou
  impedimento; nenhum cenário não executado aparece como aprovado.
- **SC-002**: Todos os cenários executados de edição e proteção de arquivos preservam os dados
  esperados; qualquer perda, corrupção ou sobrescrita silenciosa impede aprovação da base.
- **SC-003**: A matriz de versões inclui o limite inferior 7.0 e versões posteriores publicadas
  identificadas no planejamento, com quatro recursos de inteligência avaliados por versão e
  sem alegações de compatibilidade para versões não testadas.
- **SC-004**: O ciclo local de versionamento, busca e terminal pode ser repetido com resultados
  esperados conhecidos, sem projeto profissional ou comunicação com provedor externo.
- **SC-005**: Os cenários de segurança produzem zero acessos indevidos aos arquivos sentinela,
  zero execuções não autorizadas e zero vazamentos dos segredos fictícios nos canais avaliados.
- **SC-006**: O relatório identifica medições disponíveis e todos os processos contabilizados;
  cancelamento e fechamento deixam
  zero processos residuais de sessão nos cenários testados.
- **SC-007**: O proprietário recebe relatório com os resultados de todas as histórias, riscos,
  limites por versão e recomendação fundamentada, podendo decidir seguir ou revisar. Isso não
  equivale ao aceite do MVP nem exige cumprir metas de consumo ainda propostas.

## Assumptions

- O proprietário é o usuário e revisor da PoC; não há colaboração multiusuário ou serviço público.
- Fonte principal: [tarefa 000](../../docs/tasks/000-poc.md), complementada por
  [requisitos](../../docs/REQUIREMENTS.md), [arquitetura](../../docs/ARCHITECTURE.md),
  [segurança](../../docs/SECURITY.md), [desempenho](../../docs/PERFORMANCE.md),
  [testes](../../docs/TESTING.md), [decisões iniciais](../../docs/decisions/000-initial.md) e
  [constituição](../../.specify/memory/constitution.md). As escolhas técnicas existentes são
  restrições para o plano, sem nova seleção de stack nesta especificação.
- A versão PHP do projeto é distinta da versão necessária para executar ferramentas de análise.
  Intérpretes configuráveis não significam instalação automática de todas as versões.
- Há necessidade de acesso gráfico ao Fedora e ao editor de comparação para as medições reais;
  sua disponibilidade será verificada no planejamento, sem presumir resultado.
- A PoC valida riscos antes do produto; não entrega toda a central de configurações, atalhos,
  módulos, sessões, empacotamento ou recursos R01–R10. As superfícies mínimas de cada história
  servem somente aos cenários definidos aqui.
- Provedores IA reais, autenticação remota, código profissional, publicação e instalação de
  ferramentas sem autorização estão fora do escopo desta validação.
- Outras distribuições Linux são objetivo posterior; Windows/macOS continuam possibilidades
  futuras da documentação, sem ampliar a validação desta PoC.
- As metas numéricas de memória e inicialização já documentadas continuam hipóteses; o aceite
  desta etapa exige medições reais e decisão, sem promover essas hipóteses a garantias.
