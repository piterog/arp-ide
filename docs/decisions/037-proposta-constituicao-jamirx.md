# ADR 037 — Proposta de emenda constitucional para o JamirX

**Estado:** aprovada pelo proprietário e aplicada em 24/12/2026; mecanismos técnicos e demonstração continuam pendentes. **Data:** 2026-12-24. **Tipo:** governança.

## Contexto

A constituição 2.0.0 estabelece no princípio IV que a IA não deve executar comandos, editar arquivos, fazer commit ou push automaticamente. A [ADR 036](036-jamirx-fixtures.md) registra a direção aprovada para permitir que o JamirX, cliente externo, teste pela interface cenários autorizados que podem alterar fixtures descartáveis. O texto atual não distingue esse caso; a ADR 036 não institui exceção.

## Alternativas

1. Manter a redação atual e restringir o JamirX a cenários que não dependam das ações automáticas abrangidas pela proibição.
2. Aprovar uma emenda explícita e estreita ao princípio IV para testes externos em fixtures descartáveis, sujeita aos controles abaixo. A proibição para a IA integrada ao ArP permanece.

## Redação aprovada

Acrescentar imediatamente após o parágrafo do princípio IV que proíbe ações automáticas:

> Excepcionalmente, um agente externo de testes autorizado pelo proprietário PODE operar a interface do ArP em cenários de demonstração previamente delimitados que alterem arquivos ou estado de projetos e repositórios de fixture descartáveis. Isso depende de controles de isolamento, identificação do alvo, cancelamento, tratamento de falhas e proteção de evidências definidos em ADR aprovada e demonstrados para o ambiente de teste antes da execução. A autorização não se estende a dados reais, código do ArP, credenciais, execução de comandos arbitrários, commit ou push automáticos, nem modifica as restrições da IA integrada ao ArP. Se os controles não puderem ser garantidos, o teste dependente DEVE permanecer indisponível. Envio a provedores externos continua sujeito a autorização explícita e prévia visualização do conteúdo, conforme este princípio.

Esta redação foi incorporada à constituição 3.0.0. Ela não autoriza chamadas reais, instalação de componentes, criação de repositório externo, alterações no código ou execução do piloto. Cenários que precisem de commit ou push automático exigiriam decisão própria e revisão das regras pertinentes.

## Impacto e migração

- A constituição foi atualizada para **3.0.0**, pois a exceção à proibição geral é uma alteração incompatível.
- A spec 010 e o plano devem refletir a emenda e preservar a ADR 036.
- Continuar exigindo ADR técnica e demonstração dos controles. Aprovação da emenda não comprova isolamento, não escolhe tecnologia e não permite contornar consentimento de envio.
- O proprietário aprovou explicitamente a redação e a versão 3.0.0 na conversa de 24/12/2026.

## Evidências

A direção de testes em fixtures foi aprovada pelo proprietário e está registrada na ADR 036. O exame da constituição e da spec 010 identificou a ausência de distinção explícita para esse agente externo; o proprietário aprovou a redação proposta na conversa. Nenhuma validação de mecanismo foi executada.
