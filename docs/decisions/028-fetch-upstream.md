# ADR 028 — Fetch das branches do remoto upstream

**Atualização:** a [ADR 045](045-fetch-git-sistema.md) altera a política de confiança
e as condições de Fetch posteriormente; os registros históricos abaixo permanecem
como evidência da direção anterior.

**Estado:** direção aprovada pelo proprietário em 22/12/2026; implementação e validação em andamento. O IPC mantém fetch indisponível até concluir as verificações pendentes. Complementa a [ADR 022](022-git-remoto-do-projeto.md) apenas para fetch; preserva as demais políticas e a segurança das ADRs 010/011.

## Contexto

O proprietário incluiu fetch e listagem de branches remotas no escopo da 1.0 Fedora. O contrato Git atual fornece `PullUpstream` e `PushUpstream`, mas não fetch. Executar fetch com refspecs configuradas no repositório pode atualizar referências fora do conjunto esperado; tags e prune automáticos também podem alterar ou remover referências sem a ação ser óbvia. A WebView não pode fornecer remotos, comandos ou refspecs arbitrários.

## Proposta para uma primeira fatia

1. Oferecer `FetchUpstream {}` no IPC tipado, disponível apenas em workspace confiável. Resolver no backend a branch ativa e seu remoto upstream usando a mesma política de validação de `sync_upstream`; HEAD destacado, ausência de upstream ou remoto local especial `.` falham explicitamente. A busca considera apenas o remoto upstream atual, não todos os remotos.
2. Validar o nome do remoto como componente seguro para referência remota e nome de remoto configurado, rejeitando opções, controles e formato inválido. O formato inicial aceita letras ASCII, dígitos, hífen, sublinhado e ponto, começando por letra ou dígito; recusa `..`, ponto ou `.lock` finais e valida a referência gerada com `git check-ref-format`. Construir no backend o único destino permitido, `refs/remotes/<remoto>/*`; nunca aceitar nome/refspec do frontend. Nomes válidos em Git fora desse subconjunto falham explicitamente.
3. Propor fetch de `refs/heads/*` para essas refs remotas com refspec explícita e `--refmap=`, usando `--porcelain --atomic --no-tags --no-prune --no-prune-tags --no-recurse-submodules --no-write-fetch-head --no-auto-maintenance`. A atualização de refs de acompanhamento pode substituir seu valor quando o servidor reescreveu histórico; isso não é force push e não reescreve branches locais. A saída estruturada permite avisar quando houve reescrita. Não buscar tags nem apagar refs desaparecidas nesta fatia; a interface deve informar que refs removidas do servidor podem permanecer visíveis.
4. Usar a política da ADR 022: apenas `ssh`, `https` e `file`, sem prompts no terminal ou comandos definidos pelo repositório, validação das chaves locais, ambiente de autenticação da conta, host SSH estrito na ausência de configuração global própria, timeout de 120 s, serialização por repositório, limites e cancelamento do processo. Reavaliar chaves locais específicas de fetch, helpers, URLs e configuração global antes do aceite; a política anterior não demonstra automaticamente que essa lista é suficiente para fetch.
5. Revalidar workspace/confiança, branch, upstream e configuração local imediatamente antes da operação; invalidar os dados Git exibidos após a execução ou falha com possível mudança. Falha, cancelamento ou timeout devem informar que objetos ou metadados podem ter sido alterados: `--atomic` protege a transação de refs, não significa rollback de todos os efeitos.

## Alternativas

- `git fetch` sem refspec: rejeitada como proposta inicial, pois pode obedecer a mapeamentos de refs, tags e prune não explicitados.
- Fetch de todos os remotos: adiado; requer seleção segura de cada remoto, estados parciais e testes adicionais.
- Manter fetch apenas no terminal: não satisfaz o fluxo solicitado.

## Evidências e limites

O teste local [git_fetch_probe.py](../../tests/integration/git_fetch_probe.py) usa somente repositório bare descartável e Git do sistema. Na execução em 22/12/2026, com uma refspec local adversa e prune/tags configurados, observou atualização da ref remota de fixture e preservação da branch, índice, arquivo, tag e ref remota ausente. O teste demonstra somente essa combinação. A [evidência 012](../evidence/012-fedora-1-0.md) registra os testes adicionais do serviço, sua janela de corrida residual e os cenários não exercitados; a prova isolada não comprova SSH/HTTPS reais nem política completa de configuração.

## Critérios antes de implementar/aceitar

- A direção foi aprovada pelo proprietário; verificar os detalhes de validação do remoto e da configuração potencialmente perigosa antes do aceite da operação.
- Regressões de IPC e serviço para projeto não confiável, vínculo à janela, HEAD destacado, ausência de upstream, remoto `.` ou inválido, refspec local adversa, refs e tags, cancelamento, timeout, revogação e atualização concorrente.
- Confirmar que HEAD, branches locais, índice e arquivos não mudam; demonstrar ausência de prune/tag involuntário e apresentação de atualização não rápida da ref de acompanhamento.
- Remoto bare local para testes automáticos; SSH e HTTPS de demonstração, autenticação negada e host desconhecido somente em ambiente disponível e com autorização específica. Não afirmar que a UI de branches remotas está concluída por este fetch.
- Registrar resultados e limites; se uma garantia não puder ser comprovada, manter a função indisponível.

## Revisão incremental da configuração · 23/12/2026

Esta tabela registra os controles demonstrados; não é uma lista exaustiva nem autoriza habilitar o IPC.

| Área | Controle atual | Evidência e limite |
| --- | --- | --- |
| Remoto e refspec | Backend resolve o upstream e constrói a refspec; opções explícitas desabilitam tags e prune. | Fixture do serviço verifica branch, tags locais e remotas, índice, arquivo e ref antiga; não prova proteção contra todas as mudanças concorrentes. |
| Configuração local e includes | Chaves conhecidas de execução, autenticação e transporte são recusadas; leitura inicial usa `--no-includes` e recusa `include.path` e `includeIf` locais. | Fixtures cobrem includes locais benignos e condicional inativo; a lista de recusas não é completa e a leitura não é atômica com a execução. Outras consultas Git podem ler configuração durante a corrida; o IPC continua bloqueado. |
| Hooks, fsmonitor e alternate refs | Opções fixadas na chamada do fetch impedem a execução das configurações específicas testadas. | A regressão de configuração tardia cobre apenas `core.alternateRefsCommand`; outras opções e caminhos de execução ainda exigem revisão. |
| Configuração da conta | O fluxo preserva autenticação do sistema conforme ADR 022; testes de SSH e HTTPS usam configurações e credenciais sintéticas em rede local isolada. | A revisão de helpers, URLs e configuração global e suas mudanças concorrentes não foi concluída; testes locais não representam todas as contas. |
| Revogação e prazo | Registro de operações solicita cancelamento após revogar confiança; serviço tem prazo de 120 s. | Conexão local foi coletada em teste integrado dos registros; ainda falta a sequência completa pela janela/IPC. O prazo integral foi testado antes da última alteração. |

Antes de remover o bloqueio, registrar uma estratégia para que configurações não autorizadas não passem a valer durante a execução, incluindo as fontes locais e globais relevantes, demonstrar as propriedades em fixtures e rever impactos sobre autenticação legítima. Uma verificação adicional de configuração, isoladamente, não elimina a corrida já demonstrada.

### Pesquisa: cópia privada

Uma possibilidade em estudo é executar a etapa de rede numa cópia privada sanitizada do repositório, mantendo o original fora do acesso de escrita dessa etapa. O mecanismo de cópia existente para comparação, aprovado pela ADR 010 para outra finalidade, não copia includes, hooks ou alternates e possui limites explícitos. Uma prova local descrita na [evidência 012](../evidence/012-fedora-1-0.md) mostrou que uma cópia recebe refs de fixture; ela **não** testa isolamento de processo, rede SSH/HTTPS, autenticação da conta ou atualização do repositório original.

Antes de escolher esse caminho, é necessário demonstrar: (1) captura e validação do destino e das configurações de autenticação sem confiar em valores locais mutáveis; (2) isolamento do processo de rede que impeça gravações no repositório original e acesso indevido, preservando os fluxos legítimos aprovados na ADR 022; (3) importação limitada e verificada dos objetos para o original; (4) atualização transacional apenas das refs autorizadas, com verificação dos valores observados, confiança e tratamento explícito de falha parcial; (5) limites, limpeza, disco cheio e recuperação; (6) compatibilidade e custo dos formatos suportados. A verificação posterior da cópia detecta algumas mudanças, mas não torna atômica a autorização e a atualização no original.

Uma prova independente de importação local e transação de refs está registrada na evidência; ela observou que objetos importados persistem mesmo quando a transação de refs falha. A prova não conecta esse procedimento ao snapshot nem demonstra sua segurança. O executor de comparação existente foi desenhado para leitura sem rede e não deve ser usado para fetch com permissões ampliadas como se essa extensão já estivesse aprovada. Nenhum mecanismo de importação ou isolamento de rede foi decidido. A escolha de uma arquitetura para essa extensão exige ADR e aceite do proprietário antes da implementação dependente; até então o IPC permanece bloqueado.

Provas separadas de namespace e montagem privada funcionaram com arquivos temporários neste Fedora; uma confirmou a leitura da configuração montada por `git config --local` após modificação do original. A tentativa de montar diretamente um `memfd` selado falhou. Uma prova posterior usou tmpfs remontado somente para leitura e executou fetch `file` de fixture; ela não comprova proteção contra outros processos, nem que o subprocesso receba somente configuração autorizada. Qualquer alternativa baseada nesse mecanismo precisaria demonstrar disponibilidade, imutabilidade da configuração montada, isolamento das demais fontes de configuração, proteção de caminhos e compatibilidade com autenticação; se não for possível estabelecer os requisitos, deve falhar fechada.

Na prova de tmpfs, Git também foi executado com capacidades removidas e `no_new_privs`; uma tentativa de remontar pelo mesmo perfil foi recusada. Esse resultado limita-se ao perfil testado e não cobre outros processos, arquivos de configuração nem autenticação real.

Uma prova posterior repetiu seis cenários SSH/HTTPS de loopback com HOME e credenciais sintéticas e a configuração local montada, sem usar o serviço do produto. Os resultados constam na evidência 012; não comprovam seleção segura do remoto, isolamento de outros processos ou compatibilidade com todas as configurações globais de conta.

Outra rodada fixou o diretório Git por descritor, substituiu o caminho `.git` na fixture e repetiu os seis cenários de loopback usando o descritor. Os casos passaram, mas não abrangem captura segura inicial, todas as corridas de caminho, recursos, cancelamento ou integração Tauri. Essas provas não aprovam uma alteração de arquitetura nem eliminam a necessidade de análise e regressões adicionais.
