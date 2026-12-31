# Pesquisa e decisões propostas · 009

## Base e alternativas

- **Fedora primeiro:** decisão do proprietário; piloto [macOS 008](../008-piloto-macos-completo/plan.md) continua separado.
- **Git existente:** reutilizar backend e interface existentes em vez de nova biblioteca ou serviço; o histórico atual cobre somente ancestrais de HEAD, e comparações/histórico têm isolamento Linux limitado pelas ADRs 010/011. Ampliar refs ou detalhes exige demonstrar proteção adequada; não presumir cobertura existente.
- **Stage por linha:** propor seleção estruturada e validação no backend com revalidação do índice e disco; estudar patches parciais, EOL, ausência de newline, renomes, binários e arquivos mistos antes de escolher mecanismo. Patches arbitrários do frontend não são contrato aprovado.
- **Descarte e stash:** propor prévia, confirmação quando houver perda e revalidação; testar conflitos, não rastreados, falhas parciais e restauração. A semântica de inclusão de não rastreados e formatos suportados precisa de decisão na ADR.
- **Remoto:** reaproveitar a política de autenticação/diagnóstico da ADR 022, estudar fetch sem ampliar automaticamente permissões. SSH/HTTPS reais ainda não foram validados conforme [evidência](../../docs/evidence/004-ia-e-git-rapido.md).
- **Configuração de IA:** primeira abertura ou preferências, com adiamento; reutilizar a seleção existente em vez de instalar ferramentas silenciosamente. Detecção de autenticação e orientação precisam ser demonstradas, não presumidas.
- **Chat:** propor reuso da execução de ferramentas da conta somente se a ADR demonstrar que não podem executar comandos ou editar arquivos, com contexto e histórico exatos na prévia. Alternativa é manter indisponível até encontrar mecanismo que satisfaça o requisito; diretório temporário isolado, por si só, não prova contenção. Evitar provedores ou infraestrutura adicionais sem necessidade.
- **Retenção:** proposta inicial é manter conversa apenas em memória; persistência não está aprovada. Consumo é apresentado apenas quando informado.

## Questões abertas e portões

A matriz concreta de recursos Git, formatos, remotos, conflitos e ações destrutivas deve ser definida e aceita pelo proprietário por incremento. Escolha de mecanismo de patch e proteção contra corridas, cobertura de refs, modelo de contenção e consentimento para chat, autenticação e UX de configuração exigem pesquisa/provas e ADRs. O encerramento do marco MVP consta na ADR 027 e não é evidência de implementação de R01–R10. As alternativas acima são direção de pesquisa, não decisão técnica aprovada.

## Inventário inicial · T001

O levantamento de `GitRequest`, `GitPanel.vue`, `ai_tools.rs`, `AiSettings.vue` e das evidências anteriores foi consolidado em [Git](../../docs/modules/GIT.md#inventário-para-a-10-fedora--009) e [IA](../../docs/modules/AI.md#inventário-para-a-10-fedora--009). Não foram executados testes ou chamadas externas nesta revisão. A análise distingue funcionalidade existente, limite de cobertura e trabalho pendente; ausência de uma variante no contrato Git não é evidência sobre comandos externos executados pelo usuário.

## Matriz de produto · T002 parcial

A [matriz](spec.md#matriz-de-git-para-planejamento-da-10) registra o escopo aprovado. Permanecem decisões de formatos, conflitos, refs, tags, efeitos de fetch e segurança por incremento; o aceite do escopo não aprova automaticamente esses mecanismos. T002 permanece aberta até a matriz técnica e suas condições serem resolvidas.

## Fetch upstream · prova inicial

A [ADR 028 aprovada em sua direção](../../docs/decisions/028-fetch-upstream.md) especifica uma primeira fatia e seus portões. `python3 tests/integration/git_fetch_probe.py -v` passou em 22/12/2026 em repositório bare de fixture local. Esse teste exercita o Git diretamente, não o ArP, e não é prova dos demais efeitos ou garantias da proposta. T004 e T006–T009 permanecem abertas enquanto faltam os testes e decisões indicados na fila.

## Seleção parcial · índice privado

A [ADR 030 proposta](../../docs/decisions/030-selecao-parcial-git.md) descreve um recorte inicial, suas recusas e portões. `python3 tests/integration/git_partial_index_probe.py -v` passou em quatro fixtures de EOL/EOF com aplicação e reversão de um patch fixo, preservando índice real e arquivo. Não há gerador de patch, implementação da jornada ou garantia de segurança demonstrada; T010 e T011 permanecem abertas.

## Descarte e stash · pesquisa inicial

A [ADR 031 proposta](../../docs/decisions/031-descarte-e-stash-git.md) descreve preview, confirmação, exclusão inicial de não rastreados e dúvidas de concorrência e falhas parciais. `python3 tests/integration/git_stash_probe.py -v` passou três provas limitadas em repositórios descartáveis, incluindo mudança de posição de stash; elas usam Git diretamente e não comprovam proteção da aplicação. T014 e T015 continuam abertas.

## Histórico de branches conhecidas · pesquisa inicial

A [ADR 032 proposta](../../docs/decisions/032-historico-refs-git.md) delimita refs locais/remotas, cursores, detalhes e conflitos existentes. `python3 tests/integration/git_history_refs_probe.py -v` passou em fixtures SHA-1/SHA-256 de pontas divergentes; não prova extensão do executor isolado, IPC ou UI. T018 e T019 continuam abertas.

## Configuração inicial de IA · pesquisa inicial

A [ADR 033 proposta](../../docs/decisions/033-configuracao-inicial-ia.md) descreve adiamento, migração e acesso sem workspace. A validação atual do armazenamento depende da identidade de um workspace para proibir pasta privada dentro do projeto; a segurança antes da seleção e em projetos futuros requer decisão e regressões. T022–T024 continuam abertas.

### US4 · limites e investigação pendente

**Decisão aprovada:** comparar revisão opaca sob coordenação compartilhada antes de
gravar, recusando estado antigo; ausência e escolha explícita `none` são diferentes.
O mecanismo concreto e acesso sem workspace ainda não foram aprovados nem demonstrados.

**Ameaça a delimitar:** processos ArP da mesma conta, inclusive versões antigas e
namespaces de rede distintos com armazenamento compartilhado; alterações de diretório,
links, permissões e interrupção durante escrita. Definir explicitamente se processos
externos não cooperativos estão cobertos e que resultado emitir quando o estado do
caminho ou o sucesso da gravação não puderem ser confirmados. Não considerar uma
checagem de identidade anterior ao rename como prova atômica contra troca posterior.

**Evidência atual:** descritores fixados preservam a identidade do diretório, mas
podem gravar num diretório renomeado; `flock` por diretório não coordena inodes
substituídos e socket abstrato não coordena namespaces de rede distintos. Consultar
[evidência 012](../../docs/evidence/012-fedora-1-0.md); essas provas não demonstram
impossibilidade geral. Uma revisão apenas pelo conteúdo não detecta A→B→A.

**Alternativas a investigar:** gravação em diretório fixado com protocolo que trate
troca e confirmação; mecanismo transacional com migração e análise da identidade do
arquivo; restrições de ambiente verificáveis com recusa segura. Comparar dependências,
condições de uso, múltiplas versões e custo; submeter mecanismo concreto e limites
à ADR 033 antes da integração. Não escolher uma alternativa sem evidência.

## Chat contextual · pesquisa inicial

A [ADR 034 proposta](../../docs/decisions/034-chat-contextual-ia.md) delimita prévia, consentimento, memória e portão de contenção. A ADR 021 e seus testes são específicos da geração de commit; não demonstram impossibilidade de execução/edição em chat. Nenhuma chamada real nem prova de contenção de chat foi realizada; T027 permanece aberta.

Consulta documental em 23/12/2026: a [referência da CLI Claude Code](https://code.claude.com/docs/en/cli-reference) descreve opções para controlar ferramentas e MCP, enquanto a [documentação de sandbox do Claude Code](https://code.claude.com/docs/en/sandboxing) distingue o sandbox de comandos das ferramentas internas e de outros processos. A [documentação do sandbox Codex](https://developers.openai.com/pt-BR/docs/sandboxing) descreve o modo de leitura e a relação entre sandbox e aprovações. Essas fontes orientam o desenho, mas não comprovam que as versões instaladas no usuário nem os argumentos da ADR 021 satisfaçam o requisito de chat sem edição ou execução. Nenhum comando de provedor ou envio foi realizado nessa consulta.

A inspeção offline `python3 scripts/poc/ai-cli-help-probe.py` encontrou Codex CLI 0.179.0 e Claude Code 2.1.357, diferentes das versões das provas reais de commit de 18/12. A [ADR 035 proposta](../../docs/decisions/035-versoes-ferramentas-ia.md) registra que o resolvedor atual não bloqueia versões não validadas e propõe um portão sujeito à decisão do proprietário. Ajuda e versão não são prova de contenção; não houve login, envio ou chamada de geração.


## Atualização de planejamento US5/T026 · 30/12/2026

Após o aceite US1, o proprietário priorizou US5 e solicitou speckit-plan seguido de
speckit-tasks. O estado atual é bloqueio de toda geração: ADR 035 aprovada em direção,
sem identidade/política de artefatos reais validadas. O trecho histórico de 23/12 sobre
resolvedor sem bloqueio não representa a implementação atual. A T025 tem provas com
mocks; não substitui qualificação das CLIs nem revogação integrada pelo IPC.

[Pesquisa detalhada](us5-mensagens-commit/research.md),
[plano](us5-mensagens-commit/plan.md) e subfila T076–T106 em tasks.md. Mecanismo, orçamento,
contrato concreto e liberações por provedor têm portões explícitos; a primeira entrega
é pesquisa/prova local. Não foi executada CLI real ou nova prova durante o planejamento.
