# ADR 027 — Encerramento do marco MVP

**Estado:** aprovada pelo proprietário em 22/12/2026. **Tipo:** governança de produto.

## Contexto

A constituição 1.0.0 vinculava o encerramento do MVP ao atendimento integral dos requisitos R01–R10. O proprietário considera a base atual suficiente para encerrar esse marco e estabeleceu a versão 1.0 Fedora com foco em Git completo e integração de IA. Parte dos requisitos originais ainda não foi demonstrada.

## Alternativas

1. Manter o marco MVP aberto até que todos os requisitos originais sejam cumpridos.
2. Encerrar o marco por decisão do proprietário e preservar os requisitos originais não demonstrados para priorização posterior.

## Decisão

O proprietário escolheu a alternativa 2. A constituição passa à versão 2.0.0 porque a definição anterior do marco foi alterada de maneira incompatível. O encerramento não equivale à implementação, teste ou aceite de cada item R01–R10. A [especificação 009](../../specs/009-fedora-git-ia-1-0/spec.md) organiza os critérios propostos da 1.0 Fedora; seu planejamento não representa conclusão nem substitui aceite de segurança e arquitetura.

## Consequências e migração

`docs/REQUIREMENTS.md` preserva R01–R10 como catálogo; capacidades sem evidência permanecem pendentes para priorização. Roadmap e plano 009 refletem a decisão. Critérios de segurança, testes, evidências, aprovação de mudanças relevantes e validação final não são enfraquecidos. A emenda não aprova publicação, mudanças de implementação ou despesas.

## Evidência

Decisão expressa pelo proprietário na conversa de 22/12/2026, após apresentação das duas consequências: encerramento do marco e manutenção dos itens não implementados como trabalho futuro.
