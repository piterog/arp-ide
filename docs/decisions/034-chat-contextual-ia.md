# ADR 034 — Proposta de chat contextual somente de leitura

**Estado:** direção aprovada pelo proprietário em 23/12/2026; não implementada. A [ADR 021](021-ia-ferramentas-da-conta.md) autoriza geração de mensagem de commit e não comprova contenção suficiente para um chat com Codex ou Claude Code. O chat permanece indisponível até cumprir os portões.

## Objetivo e limite

Permitir perguntas sobre trechos ou arquivos selecionados e continuidade de conversa, com prévia exata e consentimento para cada envio. Respostas são dados não confiáveis: não podem executar comandos, editar arquivos, fazer commit ou push. Fechar projeto ou revogar confiança invalida contexto e cancela a operação quando possível. Persistência de conversa e chamadas reais não são autorizadas por esta proposta.

## Contrato proposto

1. Backend cria conversa e IDs opacos ligados a janela, workspace e geração de confiança. A UI seleciona arquivos e trechos disponibilizados pelo backend; caminhos e faixas são validados novamente no Rust, usando handles autorizados e limites. Rejeitar links, caminhos externos, arquivos especiais, conteúdo não suportado ou alterado, com erro claro; não presumir que toda referência na resposta corresponde a um arquivo válido.
2. Antes de cada envio, construir uma `ContextPreview` imutável com pergunta, conteúdo exato, arquivos/trechos, histórico efetivamente incluído, exclusões, ferramenta, modelo e destino. Aplicar exclusões de segredos por política conservadora antes da prévia; a filtragem não garante remover todos os segredos. Qualquer alteração relevante em conteúdo, escolha de ferramenta, histórico, workspace ou confiança invalida a autorização e exige nova prévia.
3. Uma confirmação explícita autoriza uma única operação vinculada àquela prévia; não transmitir conteúdo ao preparar, salvar preferência ou alterar seleção. A resposta deve ser exibida como texto escapado; nenhuma instrução recebida de arquivo ou provedor modifica permissões. Uso de links ou comandos pelo usuário permanece ação explícita fora desta autorização.
4. Propor limites iniciais para revisão: até 256 KiB de contexto completo por envio, 256 KiB de saída por fluxo, 32 mensagens incluídas, prazo de 120 s e no máximo uma geração ativa por conversa. Esses valores incluem pergunta e histórico onde aplicável e não podem resultar em truncamento silencioso. Definir também limites de arquivos, conversas por workspace, memória agregada, entrada IPC, limpeza e recursos de processo antes da implementação; testes e medições podem exigir revisão.
5. Conversas e prévias ficam apenas em memória na primeira versão, com descarte ao fechar projeto, revogar confiança, expirar ou encerrar o aplicativo. Cancelamento precisa coletar os processos; falha, timeout, revogação ou troca de workspace impedem entrega tardia. Não presumir que cancelamento retire dados já enviados ao provedor.
6. Ferramenta, modelo e destino são os mesmos da prévia. Preferências alteradas antes do envio exigem revisão; erros de autenticação, ausência de ferramenta e limites devem ser visíveis. Não registrar conteúdo, segredos ou credenciais em logs. Medição de custo só pode ser exibida quando fornecida pela ferramenta, sem inventar valores.

## Portão de contenção de provedores

Antes de habilitar cada provedor, demonstrar para a versão efetivamente suportada que a execução não pode editar arquivos ou acionar comandos/ferramentas fora do objetivo, inclusive por instruções no contexto, configurações de usuário, plugins, hooks e ferramentas auxiliares. Flags e diretório temporário vazio são evidência insuficiente por si só. Definir isolamento verificável e compatível com autenticação da conta, bloquear versões ou ambientes não demonstrados e falhar fechado quando não for possível estabelecer as propriedades. O executor de comparação Git das ADRs 010/011 foi aprovado para leitura sem rede; sua extensão a provedores de IA não é automática.

A solução deve especificar filesystem, rede de saída necessária ao provedor, credenciais/agente, processos filhos, descritores, limites, cancelamento e limpeza. Isso pode ser inviável ou incompatível com um provedor: nesse caso o chat desse provedor permanece indisponível, e o editor local continua funcionando. Não executar chamadas reais ou enviar dados sem autorização específica e fixture sintética.

## Testes e aceite antes da implementação

- Mocks para criação e continuação, contexto exato, segredos excluídos, histórico selecionado, limites exatos, consentimento por envio e ausência de transmissão ao preparar ou cancelar antes do envio.
- Alterar arquivos, seleção, modelo, regras, janela ou confiança entre prévia e envio e durante execução; testar cancelamento, timeout, fechamento e respostas atrasadas. Conferir que IDs de outra janela/conversa e prévias já usadas não autorizam envio.
- Respostas malformadas, conteúdo hostil, instruções para editar/executar e prompts de arquivo não podem causar ações ou escapar como HTML ativo. Usar sentinelas em fixtures para verificar ausência de execução e alteração, sem acessar dados profissionais.
- Testar recursos e cleanup em erros e encerramento abrupto. Confirmar que provedores e versões não comprovados falham fechados; apresentar resultados, limitações e compatibilidade por provedor ao proprietário.
- Validar interface, foco, teclado, mensagens de exclusão e fluxo de adiamento no desktop Fedora com mocks. Não afirmar suporte de conta, login ou rede externa pela execução simulada.

## Alternativas e decisão pendente

Reusar diretamente o processo da ADR 021 reduz código, mas as provas existentes são específicas de commit e não garantem contenção para chat. APIs diretas exigem nova política de credenciais e custos e não estão aprovadas. Manter chat indisponível é necessário quando a contenção não puder ser demonstrada.

Os detalhes técnicos, métricas e provas de cada adaptador continuam pendentes. O proprietário aprovou a direção em 23/12/2026, condicionando as funcionalidades ao cumprimento dos portões; o fechamento do portão de contenção precede implementação dependente.

A [documentação do Claude Code](https://code.claude.com/docs/en/sandboxing) distingue o sandbox de comandos das ferramentas internas e processos externos a ele. A [documentação do Codex](https://developers.openai.com/pt-BR/docs/sandboxing) distingue restrições de sandbox e política de aprovação. Essas descrições não demonstram o comportamento de todas as versões, configurações e ferramentas no ambiente do usuário; testes e contenção próprios continuam obrigatórios.
