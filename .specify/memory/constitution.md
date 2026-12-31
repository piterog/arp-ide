# ArP (Artisan PHP) Constitution

## Core Principles

### I. Identidade e escopo incremental

O ArP DEVE ser uma IDE desktop pessoal com foco inicial em PHP e Fedora Linux. O proprietário
define prioridades. Cada entrega DEVE atender somente à tarefa corrente, com critérios de aceite
explícitos e evidências; implementar o MVP inteiro em uma etapa é proibido. Recursos de V2/V3,
incluindo plugins externos e suporte validado a Windows/macOS, NÃO DEVEM ser antecipados sem
decisão registrada e aprovação do proprietário. O marco MVP foi encerrado por decisão do
proprietário em 2026-12-22 (ADR 027). R01–R10 de `docs/REQUIREMENTS.md` permanecem como
catálogo de requisitos: itens não demonstrados continuam pendentes e DEVEM ser priorizados
em marcos posteriores; o encerramento NÃO comprova sua implementação ou validação.

Essa delimitação permite validar riscos antes de ampliar o produto e evita reproduzir funções
do PhpStorm sem necessidade demonstrada.

### II. Arquitetura modular e componentes maduros

O sistema DEVE manter o monólito modular: Vue 3 e TypeScript no frontend, Tauri 2 e Rust no core,
com IPC tipado e restrito para operações privilegiadas. NÃO DEVE existir backend Node.js em
execução, serviço HTTP local ou banco externo. O editor DEVE reutilizar um componente maduro;
criar um motor de edição próprio é proibido no escopo definido.

Módulos DEVEM ter responsabilidades e contratos explícitos, registrar comandos por IDs estáveis
e liberar recursos no encerramento ou desativação quando não utilizados. Dependências e novas
abstrações DEVEM ter necessidade documentada; serviços adicionais sem justificativa são
proibidos. Mudanças relevantes de stack ou arquitetura exigem ADR e aprovação do proprietário.

### III. Segurança e integridade por padrão

Toda operação IPC DEVE validar parâmetros, permissões, workspace autorizado e caminhos,
incluindo traversal, links simbólicos e condições de corrida. O core DEVE aplicar privilégio
mínimo, capabilities restritas e CSP; o frontend NÃO DEVE receber acesso irrestrito ao
filesystem ou a shell genérico. Conteúdo remoto não confiável DEVE ficar fora da WebView
privilegiada. Projetos não confiáveis NÃO DEVEM executar ferramentas, hooks ou prompts
automaticamente. Terminal e modo shell de comandos personalizados exigem autorização explícita;
o terminal usa privilégios do usuário e NÃO DEVE ser apresentado como sandbox.

Operações de arquivos DEVEM preservar permissões e encoding, detectar conflitos externos e
usar escrita segura/atômica quando aplicável. Sobrescrita silenciosa é proibida; exclusões e
operações destrutivas exigem confirmação. Buffers não salvos DEVEM ter recuperação prevista.
Credenciais DEVEM permanecer no cofre do SO; sua indisponibilidade DEVE causar falha segura.
Segredos NÃO DEVEM aparecer em JSON, logs, exportações ou repositórios. Logs locais DEVEM
aplicar redação de dados sensíveis; telemetria NÃO DEVE ser habilitada por padrão.

### IV. IA subordinada ao controle do usuário

Envio de código ou contexto a provedores externos exige autorização explícita e prévia
visualização do conteúdo. A seleção DEVE excluir credenciais, `.env`, chaves e arquivos
sensíveis, respeitando regras próprias do projeto; a interface NÃO DEVE prometer que a filtragem
elimina todos os segredos. Arquivos, diffs e respostas de modelos DEVEM ser tratados como dados
não confiáveis; prompts do projeto só podem ser ativados após confiança explícita.

A IA NÃO DEVE executar comandos, editar arquivos, fazer commit ou push automaticamente.
Sugestões de commit DEVEM usar o diff staged por padrão, permitir edição e verificar se o diff
mudou antes da confirmação. Chamadas DEVEM ter timeout, limites e cancelamento; consumo DEVE
ser registrado quando mensurável, sem inventar custos ou equivalências entre assinaturas e APIs.
Políticas de segurança globais NÃO PODEM ser enfraquecidas por preferências do projeto.

Excepcionalmente, um agente externo de testes autorizado pelo proprietário PODE operar a interface do ArP em cenários de demonstração previamente delimitados que alterem arquivos ou estado de projetos e repositórios de fixture descartáveis. Isso depende de controles de isolamento, identificação do alvo, cancelamento, tratamento de falhas e proteção de evidências definidos em ADR aprovada e demonstrados para o ambiente de teste antes da execução. A autorização não se estende a dados reais, código do ArP, credenciais, execução de comandos arbitrários, commit ou push automáticos, nem modifica as restrições da IA integrada ao ArP. Se os controles não puderem ser garantidos, o teste dependente DEVE permanecer indisponível. Envio a provedores externos continua sujeito a autorização explícita e prévia visualização do conteúdo, conforme este princípio.

### V. Confiabilidade demonstrada por testes

Cada módulo DEVE ser testado antes da integração. Mudanças DEVEM manter testes de regressão,
documentação e changelog coerentes com o comportamento entregue. Validações iniciais DEVEM usar
fixtures e repositórios de demonstração, incluindo remote Git local e provedor IA mock sem
custo; projetos profissionais só podem ser usados após backup e estabilização.

Os testes pertinentes DEVEM cobrir contratos IPC inválidos, caminhos e permissões, conflitos
externos, recuperação de buffers, vazamento de segredos, cancelamento e encerramento de
processos. Falhas DEVEM ser reportadas e corrigidas ou registradas como pendências explícitas;
ignorá-las ou declarar testes não executados como aprovados é proibido. Ausência de falhas nos
cenários testados NÃO DEVE ser apresentada como garantia absoluta de segurança ou integridade.

### VI. Desempenho medido e recursos limitados

A interface NÃO DEVE ser bloqueada por operações de arquivos, ferramentas, LSP, Git ou IA.
Trabalho obsoleto DEVE ser cancelável; filas, caches, buffers, payloads e processos DEVEM ter
limites definidos. Serviços DEVEM iniciar sob demanda e liberar modelos de editor, watchers e
processos filhos ao encerrar. Polling e serviços permanentes sem necessidade demonstrada
DEVEM ser evitados; IA local NÃO DEVE permanecer ativa por padrão.

Medições DEVEM incluir a árvore de processos do ArP, WebKitGTK, LSP e filhos, usando PSS quando
disponível e registrando RSS sem dupla contagem. Comparações com PhpStorm DEVEM usar o mesmo
hardware, projeto e estado de cache, com versões e metodologia registradas. As metas propostas
de até 150 MB sem projeto, até 400 MB com projeto PHP médio e startup de 1–2 s NÃO SÃO resultados
nem critérios definitivos: DEVEM ser revistas com evidências da PoC. Regressões e vazamentos
DEVEM ser investigados antes de declarar o desempenho validado.

### VII. Execução transparente e decisões rastreáveis

Antes de editar, agentes DEVEM ler `AGENTS.md`, README, requisitos, arquitetura, segurança,
desempenho, roadmap e a especificação do módulo afetado. Decisões aprovadas DEVEM ser preservadas;
metas e propostas NÃO DEVEM ser convertidas em requisitos validados sem evidências. Mudanças
relevantes exigem ADR com contexto, alternativas, decisão, consequências, evidências, status e
data, além de aprovação do proprietário.

Comandos destrutivos, publicação, envio de arquivos a serviços externos e alterações de
credenciais exigem autorização. Cada entrega DEVE informar mudanças, testes efetivamente
executados e resultados, pendências, riscos, decisões e próximo passo. Não esconder falhas,
inventar resultados ou afirmar conclusão sem evidências. Essa rastreabilidade mantém o
proprietário no controle da evolução do ArP.

## Restrições técnicas e de produto

- Fedora é a plataforma inicial; RPM é o empacotamento prioritário e AppImage é opcional.
  Recursos locais DEVEM funcionar offline. O MVP mantém um projeto por janela.
- A base tecnológica documentada inclui Monaco, Phpactor por LSP, xterm.js com portable-pty,
  Git CLI, ripgrep e notify. Compatibilidade com Fedora/WebKitGTK, versões exatas, PTY, LSP,
  cofre e empacotamento DEVEM ser validados pela PoC antes de afirmações de suporte.
- Versões de dependências DEVEM ser justificadas e fixadas após validação; lockfiles DEVEM ser
  versionados. Auditorias Rust/frontend e verificação de integridade dos pacotes fazem parte
  da preparação de releases privadas. Atualizações remotas exigem estratégia segura aprovada.
- Rust DEVE usar `Result` e erros estruturados; `unwrap` em produção DEVE ser evitado e `unsafe`
  exige justificativa. TypeScript DEVE operar em modo strict, com contratos IPC tipados.
- Configurações DEVEM seguir defaults → usuário → projeto confiável, somente para chaves
  permitidas, com schema, validação e migração. Preferências compartilháveis, estado local e
  credenciais DEVEM permanecer separados; exportações NÃO DEVEM conter segredos.
- A interface DEVE oferecer navegação por teclado, atalhos configuráveis e detecção de
  conflitos. Serviços locais do produto NÃO DEVEM exigir cadastro ou servidor próprio.
  Monetização e marketplace não integram o MVP. A licença de distribuição permanece não
  definida; não presumir autorização de distribuição pública.

## Fluxo de desenvolvimento e critérios de aceite

1. Delimitar a tarefa e consultar `docs/` e a especificação pertinente. Ao usar Spec Kit,
   especificação, plano e tarefas DEVEM explicitar critérios de aceite, riscos e conformidade
   com esta constituição. Desvios relevantes exigem ADR e aprovação antes da implementação.
2. A próxima etapa de produto é somente a PoC de `docs/tasks/000-poc.md`, no Fedora real.
   Antes de instalar dependências, consultar documentação oficial atual e registrar ambiente,
   hardware e versões. Usar fixtures e mock de IA, sem envio de código profissional.
3. Validar editor/WebKitGTK, PHP LSP, PTY, Git local, busca, monitoramento, cofre e IPC restrito;
   medir consumo e processos residuais. Registrar falhas e alternativas. A fundação modular só
   pode começar após relatório de evidências e aprovação do proprietário.
4. Executar verificações pertinentes à entrega: testes Rust, Vitest/Vue Test Utils, integração
   e UI desktop quando suportados, formatação, Clippy, ESLint e auditorias conforme
   `docs/TESTING.md` e `docs/TECH-STACK.md`. Ferramenta indisponível ou teste não executado DEVE
   ser identificado como limitação, nunca como aprovação.
5. Entregar mudanças pequenas e revisáveis. Atualizar documentação, changelog, roadmap e
   registro de decisões quando a etapa afetar esses registros, respeitando o escopo autorizado.
   O aceite do produto exige evidências dos cenários de `docs/TESTING.md`, inclusive um dia de
   trabalho sem PhpStorm e consumo significativamente menor em comparação equivalente.

## Governance

Esta constituição consolida os princípios de `AGENTS.md` e `docs/`, sem substituir as
especificações detalhadas nem validar propostas ainda abertas. `AGENTS.md` continua obrigatório
para agentes. Em caso de conflito entre artefatos, o responsável DEVE registrar a divergência
e obter decisão do proprietário antes de executar trabalho dependente dela.

Toda proposta de emenda DEVE registrar motivo, regras afetadas, impacto sobre documentação e
planos e, quando necessário, migração. Alterações relevantes de princípios ou arquitetura
exigem ADR e aprovação explícita do proprietário.

O versionamento DEVE seguir SemVer: MAJOR para remoções ou redefinições incompatíveis de regras;
MINOR para novos princípios, seções ou ampliação material de orientação; PATCH para correções
ou esclarecimentos sem mudança semântica. A ratificação registra a adoção inicial; a data de
emenda só muda quando o conteúdo é alterado. A versão 1.0.0 registra a primeira consolidação
dos princípios existentes, em 2026-12-01.

Toda revisão de especificação, plano, tarefas e entrega DEVE verificar conformidade com esta
constituição, incluindo escopo, segurança, testes e desempenho. Pendências e desvios DEVEM
permanecer explícitos; não podem ser ocultados para aprovar uma etapa. Templates e comandos
dependentes leem a constituição em tempo de execução e não são alterados por este fluxo.

**Version**: 3.0.0 | **Ratified**: 2026-12-01 | **Last Amended**: 2026-12-24
