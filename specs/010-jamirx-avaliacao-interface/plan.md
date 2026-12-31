# Plano de implementação: JamirX — avaliação externa pela interface

**Branch Git atual**: `003-melhorias-piloto` | **Data**: 2026-12-24 | **Spec**: [spec.md](spec.md)

**Estado:** planejamento condicional; emenda constitucional aprovada. A arquitetura técnica e os controles de execução ainda não foram aprovados nem demonstrados. O setup do Spec Kit informou `010-jamirx-avaliacao-interface` em `BRANCH` como identificador da funcionalidade; `git branch --show-current` retornou a branch real indicada acima. Nenhuma branch foi criada.

## Resumo

Planejar um cliente externo que observe e teste o ArP exclusivamente pela interface e produza avaliação crítica baseada em evidências. A primeira candidata técnica é uma sessão gráfica descartável, com fixture isolada e uma instância do ArP, sujeita a prova e ADR. A seleção do fluxo piloto pertence ao proprietário após a verificação do ambiente. Veja [pesquisa](research.md).

## Contexto técnico

- **Plataforma:** Fedora, com GNOME/Wayland observado nesta sessão. Outros ambientes não são prometidos.
- **Tipo e linguagem:** cliente externo local; linguagem e modelo não escolhidos, pois dependem do mecanismo, maturidade e prova. Sem alterações presumidas no IPC do ArP, shell genérico ou serviço permanente.
- **Dependências:** candidatas de interação gráfica serão comparadas por prova controlada; não instalar nem habilitar componentes por este plano. Nenhum provedor de IA foi escolhido ou autorizado.
- **Armazenamento:** fixture descartável e relatórios locais no repositório do ArP; caminho e retenção devem ser definidos de forma segura na ADR técnica, separados da fixture. Evidências não devem conter dados reais ou segredos.
- **Testes:** demonstrar interface por captura/entrada, isolamento com sentinelas sintéticas, falhas e cancelamento, e depois piloto autorizado; comparar relatos com observações. Mocks são padrão; chamadas reais e envio externo exigem autorização específica e prévia.
- **Desempenho e recursos:** uma execução ativa e uma instância alvo no piloto; propor prazo, limite de ações, capturas, tamanho de evidências e limpeza em ADR após medição. O planejamento não declara metas como resultados.
- **Escopo:** um fluxo existente escolhido pelo proprietário; fetch continua prioridade na fila 009. Commit/push automáticos e execução de comandos arbitrários não integram a exceção constitucional.

## Verificação constitucional

| Princípio | Antes da pesquisa | Reavaliação após desenho |
| --- | --- | --- |
| I · Escopo | Conforme a direção aprovada: Fedora, um piloto e cliente externo. | Mantido; fluxo depende de escolha do proprietário. |
| II · Arquitetura | Cliente e mecanismo não escolhidos. | Candidata documentada sem alterar IPC/stack; ADR técnica e aprovação precedem implementação dependente. |
| III · Segurança | Isolamento e identificação ainda não demonstrados. | Portões e testes propostos; execução mutável permanece bloqueada até demonstração e aceite. |
| IV · Controle de IA | Emenda constitucional 3.0.0 aprovada na [ADR 037](../../docs/decisions/037-proposta-constituicao-jamirx.md). | Exceção somente para agente externo e fixtures; prévia e autorização para envio externo e proibições da IA do ArP preservadas. Controles precisam de ADR aprovada e demonstração antes da execução. |
| V · Testes | Fixtures e evidências propostas. | [Quickstart](quickstart.md) inclui resultados negativos, mas nenhum teste do JamirX foi executado. |
| VI · Recursos | Limites e cancelamento necessários. | Concorrência inicial definida; outros limites exigem decisão e prova na ADR técnica. |
| VII · Governança | Direção e emenda aprovadas; decisões técnicas abertas. | Este plano é proposta, não aprova implementação dependente nem execução. |

**Portão para planejamento: aprovado quanto à divergência constitucional.** Portões de arquitetura, garantias e escolha do fluxo continuam abertos; não declarar execução ou segurança aprovadas.

## Estrutura do projeto

```text
specs/010-jamirx-avaliacao-interface/
├── spec.md             # Requisitos e critérios de aceite
├── plan.md             # Este plano
├── research.md         # Decisões de pesquisa e lacunas
├── data-model.md       # Entidades e estados propostos
├── contracts/          # Contratos do cenário e relatório
└── quickstart.md       # Roteiro de validação futuro
```

A localização concreta do cliente externo e o eventual repositório separado continuam sem decisão. Relatórios iniciais devem ser locais neste repositório, em diretório a definir com política de privacidade e retenção. Nenhum diretório de código ou `tasks.md` é criado nesta fase.

## Fases propostas

1. **Preparar decisão técnica:** caracterizar a sessão Fedora, captura, entrada e restrições; comparar sessão dedicada e contenção de filesystem/processos/rede; elaborar ADR com mecanismos, permissões, dependências, limites e riscos. Obter aprovação do proprietário antes da implementação dependente.
2. **Demonstrar barreiras:** em ambiente de demonstração aprovado, testar identidade do alvo e fixture, isolamento com sentinelas externas, janelas erradas, dados indisponíveis, limites, revogação, cancelamento e limpeza. Provar o comportamento do mecanismo real; se falhar ou não puder ser demonstrado, manter a operação dependente indisponível.
3. **Selecionar piloto:** apresentar funcionalidades realmente acessíveis; o proprietário escolhe o fluxo. Definir cenário, resultado esperado e critérios observáveis antes do teste.
4. **Construir cliente e relatório:** somente após os aceites aplicáveis, criar integração de interação pela interface e avaliação crítica, com falha explícita, limites, revisão humana e contratos desta pasta. Nenhuma ação em produto real ou tarefas automáticas.
5. **Validar integração e piloto:** antes do piloto, demonstrar os controles da integração efetiva do cliente, mecanismo e sessão aprovados com provas sintéticas controladas; revalidar após alterações que afetem esses controles. Só então executar o roteiro autorizado com fixture e mocks, registrar dados observados, relatórios e impedimentos e apresentar resultados ao proprietário.

## Riscos e decisões pendentes

- Sessão gráfica isolada não comprova segurança do filesystem; mecanismos e testes devem provar ambos e não expor socket gráfico da sessão cotidiana sem avaliação.
- Um modelo pode interpretar conteúdo da tela como instrução ou executar ações indevidas; controles independentes do modelo são obrigatórios, com falha fechada.
- Encerramento abrupto pode deixar processos ou fixture alterados; limitar recursos, testar limpeza e relatar estado incerto.
- Envio de telas/contexto pode expor dados; usar conteúdo sintético, prévia e autorização específica antes de qualquer envio externo.
- Escolha de tecnologia, modelo, fluxo, limites precisos e eventual repositório próprio seguem dependentes de evidências e decisões. Não há aceite de arquitetura ou teste neste plano.

## Acompanhamento de complexidade

A sessão gráfica dedicada e o isolamento candidato são justificados pelo requisito visual e pela proteção de dados; o mecanismo mais simples que demonstrar os controles deverá ser preferido. Nenhuma violação constitucional foi justificada ou dispensada: a exceção aprovada mantém os portões técnicos.
