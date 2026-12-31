# ADR 036 — Ações do JamirX em cenários de demonstração

**Estado:** direção aprovada pelo proprietário em 24/12/2026; emenda constitucional aprovada na [ADR 037](037-proposta-constituicao-jamirx.md); mecanismos e demonstração pendentes. **Tipo:** governança e segurança de testes.

## Contexto

O [JamirX](../../specs/010-jamirx-avaliacao-interface/spec.md) é um cliente externo planejado para avaliar o ArP pela interface. Alguns cenários exigem ações que alteram um projeto de demonstração, por exemplo criar um arquivo ou modificar o estado Git. A constituição determina que a IA não execute comandos nem edite arquivos automaticamente; a aplicação dessa regra ao cliente externo e às alterações em fixtures pela interface não está explicitada.

## Alternativas

1. Restringir o JamirX a cenários sem qualquer alteração de dados, deixando fluxos de criação e edição fora dos testes automatizados.
2. Permitir, como direção de produto, ações de teste pela interface em cenários autorizados, limitadas a projetos e repositórios de demonstração descartáveis; exigir garantias verificáveis e resolver o enquadramento constitucional antes de implementar ou executar ações dependentes.

## Decisão

O proprietário escolheu a segunda direção. O objetivo é permitir ações automáticas necessárias ao cenário aprovado somente sobre fixtures descartáveis preparadas para esse fim. O JamirX não deve alterar código do ArP ou dados reais, implementar sugestões, criar ou modificar tarefas automaticamente, nem ganhar autorização para executar comandos arbitrários. Relatórios continuam sujeitos a revisão humana; sugestões são discutidas individualmente.

Essa aprovação registra a direção desejada e não demonstra isolamento. A exceção constitucional restrita foi posteriormente aprovada e aplicada na [ADR 037](037-proposta-constituicao-jamirx.md); os controles ali exigidos continuam pendentes.

## Portões e consequências

- Definir os cenários autorizados, identificar com segurança o aplicativo e o projeto de demonstração, proteger dados fora da fixture e falhar de modo explícito quando os limites não puderem ser garantidos.
- Projetar e demonstrar controles de interação, isolamento, cancelamento, limpeza, tratamento de falhas e proteção de evidências antes de liberar testes que alterem estado. Cancelamento não implica reversão automática.
- Registrar as escolhas técnicas relevantes em ADR e obter a aprovação aplicável. Uma decisão de governança não prova que o ambiente consegue impor esses limites.
- A exceção constitucional não autoriza dados reais nem credenciais como alvos dos testes. Serviços externos e chamadas reais de IA seguem separadamente as condições e autorizações específicas estabelecidas no projeto.
- A escolha do primeiro fluxo virá após verificar o ambiente e será apresentada ao proprietário conforme a spec 010.

## Evidência

Na conversa de 24/12/2026, o proprietário aceitou a recomendação de permitir ações limitadas a projetos de demonstração descartáveis e cenários autorizados, preservando o código do ArP e dados reais. Nenhum mecanismo foi implementado ou testado por esta decisão.
