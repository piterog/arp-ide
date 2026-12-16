# Como despachar a entrega 002

**Estado** — três rodadas de desenvolvimento. Após as aprovações de D1 a D3, A assumiu a busca nativa, B implementou o armazenamento privado em Rust e C entregou árvore e criação. A coordenação implementou a retomada no editor, os comandos e a integração da interface. Consultar a [fila atual](tasks.md) e a [evidência](../../docs/evidence/002-ide-diaria.md) antes de distribuir o restante.

## Instrução para o coordenador

> Trabalhe em `specs/002-ide-diaria/`. Leia [spec.md](spec.md), [plan.md](plan.md), [tasks.md](tasks.md) e o [contrato](contracts/integracao.md). A PoC foi aceita em [T050](../../docs/poc/decision.md). Use os IDs desta pasta e distribua somente tarefas abertas com dependências atendidas. Integre cada resultado assim que estiver pronto. Preserve alterações existentes, não abra projetos profissionais e não amplie permissões sem a decisão pertinente. Busque primeiro a demonstração com duas abas. Avance pelas entregas autorizadas, mantendo disponível a última versão funcional.

Se usar Spec Kit na execução, apontar `SPECIFY_FEATURE_DIRECTORY` para `specs/002-ide-diaria` com `SPECIFY_FEATURE_NO_PERSIST=1`. O seletor persistente ainda aponta à PoC. As propostas D1 a D3 foram registradas nas ADRs 014 a 016.

## Donos de arquivos e custo

| Responsável | Exclusividade durante a rodada | Perfil sugerido |
| --- | --- | --- |
| Coordenador | `src/App.vue`, `src/main.ts`, `src/shared/contracts/`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/ipc/mod.rs`, `src-tauri/src/services/mod.rs`, `src-tauri/build.rs`, permissões, capabilities, manifestos, testes de integração comuns e registros de entrega. | Modelo com bom julgamento de integração e segurança. |
| A | Layout e comandos na rodada 1, busca na 2, sessão na 3. | Econômico para componentes isolados. Maior capacidade se houver persistência ou concorrência complexa. |
| B | Documentos e Monaco na rodada 1, PHP e editor na 2, preferências na 3. | Maior capacidade para estado assíncrono e LSP. Econômico para preferências visuais. |
| C | Explorador na rodada 1, ferramentas e seleção na 2, criação na 3. | Maior capacidade para permissões e escrita Rust. Intermediário para integração visual. |

Escolher entre os modelos disponíveis ao iniciar. Limitar a três agentes de desenvolvimento e um coordenador. Reutilizar o mesmo agente se a próxima tarefa aproveitar seu contexto. Evitar despachar um agente só para revisar, repetir uma suíte ou aguardar aprovação.

Cada pacote inclui apenas os caminhos das tarefas indicadas e regressões locais correspondentes. Novos comandos Rust ficam prontos no serviço com assinatura combinada. O coordenador registra os comandos assim que a assinatura estiver disponível, inclusive para viabilizar compilação e regressões locais antes da integração final. Mudanças em contratos e arquivos fora do pacote voltam ao coordenador. A posse dos arquivos muda entre rodadas somente após a entrega do dono anterior.

## Instrução comum a todos os agentes

> Leia AGENTS.md, README, requisitos, arquitetura, segurança, desempenho, roadmap e a especificação do seu módulo. Use o plano 002 e o pacote abaixo. Reuse o código existente. Trabalhe somente nos seus arquivos, sem criar agentes filhos, instalar pacotes, publicar ou acessar projetos profissionais. Uma decisão pendente bloqueia só a parte dependente. Entregue a parte independente. Rode a verificação focada do seu módulo em demonstração antes da integração. Informe o que já funciona, arquivos alterados, interface que o coordenador deve conectar, cenário observado, verificações de fato executadas, riscos e pendências. Não altere a fila, documentos centrais ou arquivos de outro agente.

## Pacotes prontos para distribuição

Enviar a instrução comum e apenas uma linha da rodada ao respectivo agente. Os IDs remetem a [tasks.md](tasks.md).

| Rodada | Agente | Instrução específica |
| --- | --- | --- |
| 1 | A | T003–T004. Entregue a janela com áreas encaixáveis por slots, foco e comandos. Demonstre que recolher e reabrir um painel preserva seu conteúdo. Devolva os nomes dos slots e eventos. |
| 1 | B | T005–T006. Entregue abas e edição de múltiplos documentos com proteção agregada. Mostre que salvar B deixa A alterado e que voltar a A preserva desfazer. Devolva a API do EditorWorkspace. |
| 1 | C | T007–T008. Entregue a árvore por pasta, com teclado e evento de abertura. Passe cedo ao coordenador a assinatura da listagem. Aplique D1 apenas após aprovação. Mantenha dados simulados fora do produto. |
| 2 | A | T010–T011. Entregue abertura rápida com teclado, cancelamento e retorno ao editor. Mostre o resultado mais recente após duas consultas. A parte nativa depende de D1. |
| 2 | B | T012–T013. Exponha primeiro a entrada de comparação usada por C e pelo coordenador. Conecte definição, referências e retorno entre abas. Preserve edições e informações de diagnóstico. |
| 2 | C | T015–T017. Entregue terminal recolhível, seleção de dois arquivos e navegação Git para o editor. Demonstre revisão staged/unstaged e commit local. Não ampliar o escopo da ADR 013. |
| 3 | A | T020. Restaure a sessão após escolha da mesma pasta. Demonstre que abrir outro projeto não reutiliza os dados. Gravação local depende de D3. |
| 3 | B | T021. Entregue fonte e indentação com aplicação imediata, retorno aos padrões e persistência conforme D3. Coordene a atualização do editor via props. |
| 3 | C | T022. Após D2 e T008, entregue criação de pasta e arquivo. Mostre criação bem-sucedida e colisão sem sobrescrita. |

## Integração contínua

1. Registrar tarefas atribuídas e receber assinaturas cedo. Se duas frentes precisarem do mesmo arquivo, o coordenador publica a alteração comum uma única vez.
2. Rodada 1 — compor layout e abas, conectar busca existente e depois a árvore. Rodada 2 — integrar navegação e ferramentas em sequência. Rodada 3 — aplicar preferências, criação e reabertura conforme a disponibilidade. T019 pode ser preparada durante a rodada 2.
3. Demonstrar o fluxo pelo [roteiro](quickstart.md), registrar evidência curta e atualizar fila e changelog ao entregar. Uma falha deve apontar o fluxo afetado e o responsável pela correção. Evitar duas compilações globais ou execuções desktop simultâneas.
4. Informar ao proprietário o que ele já consegue fazer, o que ainda o obriga a sair do ArP e quais decisões concretas precisam dele. Não confundir binário gerado, piloto concluído e MVP completo.
