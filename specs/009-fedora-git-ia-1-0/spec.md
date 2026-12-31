# Especificação 009 · ArP 1.0 Fedora: Git e IA

**Criada:** 22/12/2026 · **Estado:** proposta de planejamento; não é autorização para mudanças arquiteturais nem evidência de implementação. **Branch de trabalho:** `003-melhorias-piloto` (não foi criada branch).

**Entrada:** proprietário considera o MVP pronto e define a 1.0 por Git completo planejado e IA com mensagens de commit e chat contextual, configurável na instalação/primeira abertura e durante o uso, inicialmente Codex e Claude Code. Fedora primeiro; macOS é piloto separado.

## Clarifications

### Session 2026-12-22

- Q: Qual é o escopo de Git completo para a 1.0? → A: Status e diff; stage/unstage por arquivo, trecho e linha; descarte confirmado; commit e histórico visual de todas as branches com detalhes; listar branches locais e remotas, criar, trocar e comparar; fetch/pull/push por SSH e HTTPS; criar, listar, visualizar, aplicar e remover stash; resolver conflitos de texto e orientar resolução manual dos demais. Force push, reset, rebase e exclusão de branches com trabalho não mesclado ficam fora; edição por linha não é prometida para binários, links e formatos sem comparação textual segura.

## Cenários e testes de usuário

### US1 · Git diário e remoto (P1)

Como usuário, quero inspecionar alterações e sincronizar meu trabalho de forma segura. **Teste independente:** em repositórios descartáveis, revisar alterações, stage/unstage por arquivo, commit, fetch, pull e push, incluindo SSH e HTTPS de demonstração e falhas de autenticação.

1. Com alterações staged e unstaged, ao abrir comparação vejo os lados identificados e consigo voltar sem perder contexto.
2. Com upstream válido, fetch/pull/push apresentam progresso, sucesso, conflitos ou rejeição; sem upstream explicam a condição.
3. Com estado alterado externamente ou confiança revogada, a ação obsoleta é recusada e a atualização solicitada.

### US2 · Seleção parcial, descarte e stash (P1)

Como usuário, quero preparar apenas o que desejo e guardar ou descartar alterações conscientemente. **Teste independente:** selecionar trechos e linhas em arquivos de fixture, conferir índice e disco, descartar após confirmação e criar, aplicar e remover stash.

1. Seleciono linhas de uma mudança e somente elas entram ou saem do índice; alterações restantes permanecem intactas.
2. Antes do descarte vejo exatamente o alvo e confirmo; cancelar preserva dados. Estado alterado após prévia invalida a operação.
3. Posso listar, visualizar e criar stash, aplicá-lo ou reaplicá-lo conforme ação identificada e removê-lo somente após confirmação; conflitos e sucesso parcial são explícitos.

### US3 · Histórico, branches e conflitos (P1)

Como usuário, quero navegar no histórico visual e administrar branches com segurança. **Teste independente:** fixture com branches divergentes, merge, commits e conflitos permite navegar, examinar mudanças de um commit, comparar e criar/trocar branches.

1. O grafo cobre as branches locais e remotas conhecidas, identifica refs, commits carregados e limites da cobertura; abre detalhes e alterações de commit sem sugerir dados ausentes.
2. Posso listar branches locais e remotas e criar, trocar e comparar branches; as operações exibem o estado e recusam condições inseguras, sem alterar trabalho local silenciosamente.
3. Conflitos suportados mostram versões e resultado para revisão e confirmação; tipos não suportados são identificados com instrução clara.

### US4 · Preparar e configurar IA (P1)

Como usuário, quero configurar Codex ou Claude Code na instalação ou primeira abertura e alterar depois. **Teste independente:** em ambiente de demonstração, percorrer configuração inicial, adiar, escolher cada ferramenta simulada e alterar a escolha depois de reabrir.

1. A tela inicial oferece configuração ou adiamento; preferências permitem configurar novamente.
2. Ferramenta ausente, não autenticada ou indisponível apresenta diagnóstico e orientação; configurações não enviam contexto automaticamente nem alteram credenciais silenciosamente.
3. Escolha e modelo informados persistem sem credenciais em texto claro; nenhum provedor permite continuar usando recursos locais.
4. Melhoria posterior P2: escolher modelo em select por ferramenta, incluindo padrão e estado de modelo legado indisponível, nas preferências e na configuração inicial. Sem texto livre ou descoberta remota automática; não conclui as pendências originais da US4.

### US5 · Mensagem de commit com IA (P1)

Como usuário, quero revisar o diff e gerar uma mensagem editável. **Teste independente:** criar diff sintético staged, revisar prévia e gerar com cada adaptador simulado; alterar índice e cancelar.

1. Antes de cada envio vejo conteúdo, destino e ferramenta e autorizo explicitamente; a seleção de segredos é conservadora e revisão humana continua necessária.
2. A sugestão é editável; se o índice mudar, a sugestão é invalidada sem perder edição. A IA nunca faz commit nem push.
3. Falhas e cancelamento são visíveis e não deixam trabalho em execução observado.
4. Melhoria posterior P2: preferências de sugestão oferecem remover coautoria de IA,
   idioma Português/Inglês e identificação por branch atual ou tarefa; como opções
   adicionais, corpo/descrição, emojis, Conventional Commits e limite do título.
   Idioma/modelo/origem da identificação usam select; opções booleanas usam checkbox.
5. Valores efetivos e referência exata são mostrados antes do envio e vinculados à
   autorização. Mudança relevante invalida resultado sem apagar edição; coautores
   humanos não são removidos pelo filtro de atribuição de IA.

**Escopo complementar de 31/12/2026:** proprietário solicitou planejamento sem urgência.
As opções de usar títulos/conteúdo dos commits anteriores foram retiradas após seu
esclarecimento (“Esquece essa parte, não faz sentido”); diff staged atual continua
base da sugestão, sem coletar histórico adicional. Detalhes, limites e precedência no
[plano de preferências](us5-mensagens-commit/preferencias.md). Testes do incremento devem
cobrir contratos, migração, autoria humana, regras de projeto, estado obsoleto e fluxo
offline pelos dois provedores falsos antes de qualquer ativação real.


### US6 · Chat contextual e explicação (P1)

Como usuário, quero perguntar sobre uma seleção ou arquivos escolhidos e receber explicação em conversa. **Teste independente:** com conteúdo sintético e provedor simulado, selecionar contexto, revisar exatamente o envio, perguntar, continuar a conversa e cancelar.

1. Cada envio permite rever destino, pergunta, arquivos/trechos e histórico incluído; apenas após consentimento explícito ocorre envio.
2. A resposta é exibida como conteúdo não confiável; a IA não executa comandos nem altera arquivos. Ao mudar projeto ou revogar confiança, contexto e operações associados ficam indisponíveis.
3. Excesso de contexto, erro, indisponibilidade, cancelamento ou mudança durante a preparação produzem resultado claro, sem envio parcial silencioso.

### Casos limite

Arquivos binários, renomeados, sem newline, alterações mistas, conflitos não suportados, repositório alterado por outro processo, índice bloqueado, cancelamento após mutação parcial, rede ausente, credenciais inválidas, projeto não confiável, conteúdo sensível, resposta malformada, processo órfão e indisponibilidade do cofre devem ter tratamento explícito e testes pertinentes. Não presumir que todo formato ou operação Git é seguro por existir na CLI.

## Requisitos

### Funcionais

- **FR-001**: A interface deve oferecer US1–US3 com identificação acessível, contexto, estados de progresso, erro e obsolescência; navegação por teclado deve ser testada.
- **FR-002**: Ações mutáveis exigem workspace confiável, alvo validado e revalidação antes da execução; descartes e remoção de stash exigem prévia e confirmação. Nenhum force push, reset ou overwrite silencioso.
- **FR-003**: Seleção por arquivo, trecho e linha deve refletir com precisão o resultado no índice e preservar alterações não selecionadas; seleção por linha de binários, links ou formatos sem comparação textual segura não é prometida e deve falhar explicitamente.
- **FR-004**: Histórico deve expor grafo das branches locais e remotas conhecidas e commits abrangidos e permitir examinar arquivos e alterações de cada commit; limites e paginação devem ser visíveis.
- **FR-005**: Configuração de IA deve estar disponível na instalação ou primeira abertura e nas preferências, com opção de adiar, detecção, diagnóstico e instruções; configuração não realiza envio.
- **FR-006**: Codex e Claude Code são os provedores iniciais; escolha/modelo são da conta, não impostos por projeto. Expansão futura não exige adicionar provedores à 1.0.
- **FR-007**: Antes de cada envio de commit ou chat, apresentar contexto, pergunta quando aplicável, ferramenta, modelo e destino, e exigir consentimento; conteúdo do projeto é dado não confiável. Exclusões globais de segredos prevalecem.
- **FR-008**: Chat deve permitir perguntas sobre trechos/arquivos selecionados e continuidade com histórico explicitamente incluído na prévia. Nenhuma edição de arquivo ou execução de comando pela IA.
- **FR-009**: Operações longas devem ter limites, timeout, cancelamento e erros claros; revogação e fechamento encerram operações associadas quando possível; nenhum processo restante observado nos testes de aceite.
- **FR-010**: Ferramentas, credenciais e custos nunca são presumidos; ausência de autenticação ou rede não impede uso local. Chamadas reais de IA e envio remoto exigem autorização específica e conteúdo sintético.
- **FR-011**: Manter comportamento e segurança existentes no Fedora; macOS e outros provedores não são portões da 1.0.
- **FR-012 (P2 posterior)**: Modelo deve ser selecionado em catálogo por ferramenta, com opção padrão, sem digitação livre, credenciais ou consulta automática de rede/CLI; preservar escolhas legadas e explicar incompatibilidade antes de salvar/enviar.
- **FR-013 (P2 posterior)**: Preferências de sugestão devem expor os controles US5 acima, persistir em armazenamento privado com compatibilidade definida, respeitar regras de projeto permitidas e mostrar resultado efetivo. Não alterar autoria Git/histórico nem remover coautores humanos; revisão humana e consentimento a cada envio permanecem obrigatórios.


### Entidades principais

Workspace e geração de confiança; estado Git e suas revisões; seleção parcial; confirmação de mutação; stash; configuração da ferramenta; conversa, contexto aprovado e operação cancelável. Detalhes propostos estão em [data-model.md](data-model.md).

## Critérios de sucesso

- **SC-001**: 100% dos cenários de aceite de US1–US6 passam em demonstrações descartáveis no Fedora e têm evidência registrada, incluindo ambos os provedores simulados.
- **SC-002**: Nos testes de seleção parcial, o resultado do índice e do disco corresponde byte a byte às expectativas de cada fixture; nenhuma mudança não selecionada é perdida.
- **SC-003**: Cada envio de IA testado tem prévia e consentimento; testes de recusa, revogação e cancelamento não registram envio indevido nem segredos nos logs examinados.
- **SC-004**: Os fluxos SSH e HTTPS de demonstração cobrem sucesso e falhas previstas quando houver ambiente e autorização; resultados não executados permanecem pendentes.
- **SC-005**: Uma pessoa consegue executar os fluxos principais por teclado e percorrer configuração inicial e posterior sem instalar um provedor para usar o editor local.

## Premissas e limites

Primeira abertura satisfaz a opção de configurar durante a instalação; a solução concreta será especificada. Considerar conteúdo de conversa em memória por padrão até decisão de retenção; histórico persistente, outros provedores, agentes que editam ou executam comandos e distribuição macOS não estão aprovados por esta especificação. Force push, reset, rebase e exclusão de branches com trabalho não mesclado estão fora da 1.0. A palavra “completo” refere-se aos fluxos aprovados acima, não a paridade integral com todas as capacidades da CLI Git. Detalhes técnicos, formatos e mecanismos seguros serão analisados por incremento.

O marco MVP foi encerrado por decisão do proprietário, conforme [ADR 027](../../docs/decisions/027-encerramento-marco-mvp.md) e constituição 2.0.0. Os requisitos R01–R10 não demonstrados permanecem pendentes; esse encerramento não comprova sua implementação.

## Matriz de Git para planejamento da 1.0

O proprietário aprovou o escopo de produto em 22/12/2026. A tabela distingue alvo de produto de execução demonstrada; limites técnicos não decididos permanecem sujeitos a projeto, testes e ADRs.

| Área | Alvo aprovado para a 1.0 | Limite ou decisão técnica pendente |
| --- | --- | --- |
| Alterações | Status, diff, stage/unstage por arquivo, trecho e linha; descarte com confirmação | Seleção por linha requer comparação textual segura; binário, symlink e formatos sem suporte falham explicitamente. Renomeações, EOL e EOF precisam de matriz de testes. |
| Commits e histórico | Commit, grafo de todas as branches conhecidas, detalhes e arquivos/diffs de commit | Cobertura, paginação e segurança dos snapshots de refs locais/remotas precisam de projeto. Tags não foram incluídas no escopo aprovado. |
| Branches | Listar locais/remotas, criar, trocar e comparar | Definir tratamento de refs remotas desatualizadas, tracking e diferenças de escopo; excluir branch com trabalho não mesclado fora da 1.0. |
| Remoto | Fetch, pull e push SSH/HTTPS com autenticação do sistema | Fetch e seus efeitos em refs, tags e configurações locais precisam de decisão; testar SSH/HTTPS reais com autorização. |
| Stash | Criar, listar, visualizar, aplicar e remover com confirmação para remoção | Política para arquivos não rastreados, binários, conflitos e recuperação parcial depende de ADR. |
| Conflitos | Exibir e resolver texto, orientar resolução manual nos demais casos | Matriz de estágios e formatos suportados, incluindo add/add e delete/modify, ainda precisa de decisão e testes. |
| Fora da 1.0 | Force push, reset, rebase e exclusão de branches com trabalho não mesclado | Reavaliação futura exige decisão própria. |

Todas as capacidades devem recusar operações não suportadas ou inseguras com mensagem clara. O estado atual e evidências constam no [inventário Git](../../docs/modules/GIT.md).

### Matriz técnica de formatos · proposta incremental

Esta matriz organiza a análise de T002; os limites propostos não representam funcionalidades implementadas nem substituem aprovação das ADRs de cada incremento.

| Caso | Comparação existente | Seleção parcial proposta | Descarte/stash e conflitos |
| --- | --- | --- | --- |
| Arquivo regular UTF-8, LF ou CRLF | Coberto no escopo e limites das ADRs 009/010; a apresentação pode normalizar finais de linha. | [ADR 030](../../docs/decisions/030-selecao-parcial-git.md): aceitar apenas combinações demonstradas byte a byte; seleção é calculada pelo backend. | [ADR 031](../../docs/decisions/031-descarte-e-stash-git.md) aprovada em direção; garantias e implementação pendentes. Resolução de conflito somente nos três estágios suportados da ADR 013. |
| BOM ou ausência de newline final | Leitura preserva bytes e metadados conforme ADR 009. | Exige preservar resultado exato, inclusive seleção junto ao EOF; casos não demonstrados devem ser recusados. | Sem garantia adicional além dos fluxos existentes; testes e política próprios pendentes. |
| Índice misto staged/unstaged | Lados identificados por escopo; comparação não altera índice nem disco. | Preservar alterações e entradas não selecionadas; recusar estado obsoleto. | Prévia, confirmação, revalidação e sucesso parcial estão na direção da ADR 031; mecanismos e testes de produto pendentes. |
| Binário, UTF-8 inválido ou NUL | Comparação textual recusa. | Recusar seleção por linha. | ADR 031 exige política e provas específicas para formatos e prévia; resolução textual recusa. |
| Symlink, gitlink/submódulo, modo especial | Comparação de arquivo recusa no escopo atual. | Recusar na fatia inicial. | Decisões próprias pendentes; resolução textual existente recusa. |
| Renomeação, cópia, criação, exclusão ou mudança de modo | Limites da comparação constam na ADR 009 e evidências. | Recusar na fatia inicial proposta; não inferir paridade de arquivos inteiros. | Definir separadamente prévia e tratamento de efeitos parciais; tipos de conflito fora da ADR 013 seguem recusados. |
| Filtros, LFS, encoding ou atributos com conversão | Exibição e conversão dependem das limitações das ADRs aplicáveis. | Política de detecção e segurança pendente; recusar se não comprovada. | Sem política nova aprovada. |
| Conflitos add/add, delete/modify, rename e outros tipos fora de 1/2/3 | Não tratados como comparação normal. | Recusar. | Fluxo G05.5 recusa; orientação e ampliação exigem ADR e testes. |

Para referências, a 1.0 visa branches locais e remotas conhecidas; tags não integram o escopo aprovado e o fetch inicial não as busca nem remove refs desaparecidas. Configurações Git, concorrência externa, autenticação e formatos de repositório exigem as decisões e evidências de cada ADR. A matriz permanece aberta à revisão do proprietário e aos resultados das provas.
