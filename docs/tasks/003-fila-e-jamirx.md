# Fila 1.0 Fedora e planejamento inicial do JamirX

**Estado:** planejamento acordado com o proprietário; ainda não é implementação nem resultado de teste.
A [fila 009](../../specs/009-fedora-git-ia-1-0/tasks.md) é a referência das tarefas da 1.0.
O [piloto macOS](../../specs/008-piloto-macos-completo/tasks.md) segue separado.

## Ordem e decisões de produto

1. Priorizar fetch, suas garantias e validação (009 T006–T008); o IPC continua bloqueado até
   cumprir os portões das ADRs aplicáveis.
2. Manter as demais histórias Git e IA e a validação final na fila 009. A ordem entre elas
   ainda não foi decidida; a pesquisa de outras frentes não torna fetch concluído.
3. Inventariar os itens R01–R10 não demonstrados e pedir decisão individual de prioridade.
   A spec 009 é o núcleo da 1.0; os demais itens não entram automaticamente no escopo.
4. Decidir a relação entre v0.1.0, 1.0 e RPM. RPM não foi decidido como portão da 1.0.

### Triagem inicial do catálogo original

A tabela indica pontos para revisão, não um inventário completo nem um diagnóstico definitivo
de ausência. Cada item exige consulta às evidências e, quando necessário, verificação posterior.
O [catálogo R01–R10](../REQUIREMENTS.md) é a fonte dos requisitos completos.

| Requisito | Relação com a 1.0 ou ponto a verificar | Fontes para a triagem |
| --- | --- | --- |
| R01 · projeto e árvore | Verificar recentes/favoritos e operações de copiar, mover e excluir. | [Editor/workspace](../modules/EDITOR-WORKSPACE.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R02 · editor | Verificar autosave, divisão e demais itens não demonstrados. | [Editor/workspace](../modules/EDITOR-WORKSPACE.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R03 · PHP | Verificar hover, estrutura, símbolos e demais capacidades por evidência. | [Linguagem](../modules/LANGUAGE.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R04 · pesquisa | Verificar filtros e busca de símbolos além dos fluxos já registrados. | [Editor/workspace](../modules/EDITOR-WORKSPACE.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R05 · terminal | Verificar shell configurável e comandos personalizados. | [Terminal](../modules/TERMINAL-TOOLS.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R06 · Git | Parcialmente coberto por 009 US1–US3; conferir cada item original e seus limites. | [Fila 009](../../specs/009-fedora-git-ia-1-0/tasks.md), [Git](../modules/GIT.md) |
| R07 · IA | Parcialmente coberto por 009 US4–US6; conferir streaming e registro de consumo separadamente. | [Fila 009](../../specs/009-fedora-git-ia-1-0/tasks.md), [IA](../modules/AI.md) |
| R08 · configurações | Verificar temas, atalhos editáveis, perfis e importação/exportação. | [Configurações](../modules/SETTINGS-MODULES.md), [evidência 002](../evidence/002-ide-diaria.md) |
| R09 · módulos | Verificar ativação/desativação e configuração de ferramentas. | [Configurações e módulos](../modules/SETTINGS-MODULES.md), [arquitetura](../ARCHITECTURE.md) |
| R10 · instalação e operação | Verificar instalação Fedora, offline, janelas e diagnóstico; decidir o papel do RPM. | [Roadmap](../ROADMAP.md), [evidência desktop](../poc/evidence/desktop.md) |

## JamirX · cliente externo de avaliação

O escopo foi formalizado na [spec 010](../../specs/010-jamirx-avaliacao-interface/spec.md).
O proprietário aprovou a direção de ações em fixtures na [ADR 036](../decisions/036-jamirx-fixtures.md) e a emenda constitucional restrita na [ADR 037](../decisions/037-proposta-constituicao-jamirx.md). O [plano técnico proposto](../../specs/010-jamirx-avaliacao-interface/plan.md) e a [fila 010](../../specs/010-jamirx-avaliacao-interface/tasks.md) registram as decisões e portões; a aprovação técnica, a demonstração dos controles e o piloto permanecem pendentes.

**Objetivo:** testar funcionalidades do ArP pela interface desktop, como usuário, e avaliar
criticamente o comportamento e a experiência. O JamirX prepara cenários, executa os testes e
entrega relatórios com evidências. Não altera código do ArP nem implementa sugestões próprias.
O escopo do cliente é teste pela interface; não se planeja testar interfaces técnicas diretamente.

- Usar projetos e repositórios de demonstração descartáveis e cenários reproduzíveis.
- Testar por visão da tela, mouse e teclado; investigar a viabilidade e os limites das
  ferramentas disponíveis no Fedora antes de escolher a tecnologia.
- Para cada achado, registrar funcionalidade e versão testadas, cenário, passos, resultado
  esperado e observado, classificação e evidências disponíveis. Distinguir **possível bug**,
  **sugestão de melhoria** e **impedimento de teste**; não apresentar hipótese como fato.
- Apresentar sugestões para decisão pontual do proprietário. Resultados apoiam a decisão de
  aceite; sugestão não bloqueia automaticamente uma entrega. Bugs e impedimentos são avaliados
  conforme gravidade e contexto.
- Planejar localmente primeiro e registrar relatórios iniciais neste repositório, identificados
  como avaliações externas. Decidir posteriormente se o cliente terá repositório separado.
- Testar funcionalidades quando estiverem acessíveis pela interface. Primeiro verificar o
  ambiente e propor ao proprietário uma funcionalidade existente para o piloto.

### Próximas tarefas do planejamento

- [ ] Verificar ferramentas e ambiente de interação com o desktop Fedora, capacidade de
  observar resultados e restrições; registrar o que foi realmente demonstrado.
- [ ] Propor ao proprietário o fluxo piloto e critérios observáveis, a partir do que estiver
  disponível; preparar fixture descartável e roteiro reproduzível após a escolha.
- [ ] Projetar execução, isolamento, limpeza, coleta e armazenamento de evidências, limites,
  dependências e tratamento de falhas; avaliar privacidade de capturas e conteúdo exibido.
- [ ] Apresentar decisões relevantes de arquitetura em ADR para aprovação do proprietário antes
  da implementação dependente, conforme as instruções do projeto.
- [ ] Definir formato e local concreto dos relatórios e sua ligação às tarefas, sem abrir ou
  modificar tarefas automaticamente; decidir depois sobre repositório separado.
- [ ] Após definição e aprovação aplicáveis, implementar e executar o piloto, registrar
  resultados e limitações e apresentar os achados para avaliação.

Nenhuma ferramenta, execução, repositório novo, mudança no produto ou publicação foi criada por
este planejamento. Chamadas reais de IA, envio remoto e acesso a dados reais continuam sujeitos
às autorizações específicas já exigidas pelo projeto.
