# 008 · Piloto completo macOS Apple Silicon

**Data:** 22/12/2026 · **Estado:** planejamento; nenhuma implementação ou paridade declarada. **Referências:** [plano de produto](../../docs/tasks/002-piloto-macos.md), [ADR 026](../../docs/decisions/026-piloto-macos.md).

## Objetivo

Permitir que um colega use e avalie no macOS Apple Silicon atualizado a experiência já disponível no Fedora, por meio de um pacote obtido pelo GitHub, sem instalação manual prévia de Git, PHP ou Phpactor. O proprietário não possui Apple Developer Program e escolheu pré-release pública no repositório existente quando o pacote estiver validado. Fedora continua suportado; este piloto não implica suporte Intel ou recursos ainda inexistentes no Fedora.

## US1 · P1 · Abrir, editar e recuperar projeto

Abrir projeto, navegar, pesquisar, editar e salvar arquivos, manter sessão e recuperação de texto e controlar confiança. **Aceite independente:** em fixtures macOS, ler e salvar sem perder bytes, detectar alterações externas, restaurar sessão e recuperação sem sobrescrita; recusar travessia, links e estados inseguros; demonstrar os limites de montagens, movimentação concorrente e hardlinks antes de habilitar a operação afetada. Revogar confiança mantém modo restrito. Testar isolamento por janela e regressões Fedora.

## US2 · P1 · Usar terminal e inteligência PHP

Usar terminal, shell da conta, navegação e diagnósticos PHP, sem preparar PHP e Phpactor manualmente. **Aceite independente:** em fixtures, duas janelas, abas e cwd, diagnósticos/definição/referências, cancelamento, revogação e encerramento; documentar e testar ciclo de vida em morte abrupta. Ferramentas ausentes ou não verificadas causam erro explícito.

## US3 · P1 · Usar Git existente no ArP

Consultar e revisar alterações, histórico, branches, comparação, seleção, commit, conflitos e Pull/Push no escopo disponível no Fedora. **Aceite independente:** Git incluído ou preparado pelo ArP em repositórios descartáveis; isolamento das leituras comprovado; diferenças HEAD/índice/disco corretas, cancelamento e estados obsoletos seguros; remoto bare local e, com autorização para envio e ambiente adequado, SSH e HTTPS com falhas de autenticação/host testadas. Sem force ou mudança silenciosa no índice.

## US4 · P1 · Usar IA e configurações

Configurar a IA existente, visualizar contexto e gerar sugestão de commit com consentimento, usando cofre e autenticação disponíveis. **Aceite independente:** testes com mock sem envio, permissão e contexto verificáveis, segredo ausente de logs e persistência; cofre indisponível falha explicitamente. Ferramenta ou conta ausente apresenta configuração guiada; chamadas reais apenas com autorização específica e dados sintéticos.

## US5 · P1 · Instalar e testar sem preparar ferramentas

Baixar um DMG de pré-release pública para ARM64, instalar, abrir e remover o aplicativo, com ferramentas necessárias preparadas de forma rastreável. **Aceite independente:** pacote identifica versão/commit/arquitetura, inclui ou prepara Git/PHP/Phpactor com licenças e integridade, informa Gatekeeper e limites de assinatura, passa verificações e demonstrações em Mac real; coleta de feedback sem enviar dados ou credenciais automaticamente.

## US6 · P2 · Operar com conforto no macOS

Usar menus, teclado, múltiplas janelas, foco e recursos já presentes no Fedora. **Aceite independente:** atalhos Command/Control documentados e verificados em WKWebView, com IME, terminal, menus e diálogos; duas janelas preservam buffers, confiança e isolamento.

## Regras transversais

Sem fallback inseguro: recursos não validados ficam indisponíveis com erro estruturado. Conteúdo remoto e ferramentas externos exigem consentimento aplicável; sem shell genérico no IPC. Testes em projetos de demonstração; preservar cancelamento, limites e regressões Fedora. Nenhuma alegação de que a prova de Git reduzido sem HTTPS cobre o piloto. A ADR 026 aprovou a direção; mecanismos concretos ainda indefinidos exigem evidência e aceite antes de habilitar operações privilegiadas.
