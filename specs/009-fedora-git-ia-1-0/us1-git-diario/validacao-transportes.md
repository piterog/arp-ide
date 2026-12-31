# Roteiro revisável · transportes Git da US1

**Estado:** alvo `piterog/test_arpi` escolhido pelo proprietário; em 2026-12-29 foi criada e publicada a branch `main` com fixture sintética por solicitação explícita do proprietário. Credenciais não foram alteradas. [Matriz de evidências](../../../docs/evidence/027-us1-git-inventario.md) · [tarefas T057–T060](../tasks.md).

## Cobertura identificada

| Fluxo e transporte | Evidência disponível | Lacuna |
| --- | --- | --- |
| Fetch, SSH sintético | Sete casos de loopback na seção ADR 045 da [evidência 012](../../../docs/evidence/012-fedora-1-0.md), incluindo chave válida e inválida e host desconhecido; serviço. | Não exercita conta ou host real; o histórico não identifica integralmente a árvore candidata. |
| Fetch, HTTPS sintético | T057: três cenários HTTPS repetidos no serviço, com credencial ausente, válida e recusada; evidência 012. | Não valida conta ou serviço real; conexão parada desktop não comprova autenticação. |
| Pull e Push, `file` local | Suíte de serviço e desktop da [evidência 027](../../../docs/evidence/027-us1-git-inventario.md), com remoto bare descartável. | Não comprova transporte, autenticação ou tratamento de falhas SSH/HTTPS. |
| Pull e Push, SSH/HTTPS | T058: 18 cenários sintéticos do serviço aprovados, incluindo sucesso, conflito, rejeição, host, autenticação e TLS; ver evidência 012 e roteiro sync-loopback. Há também relato manual SSH do proprietário, sem observação independente. | Não valida conta ou serviço externo, nem desktop por estes transportes. T060 passou no caminho positivo SSH real pela interface; não valida HTTPS real ou todas as configurações da conta. |

O roteiro de Fetch existente não cobre Push: o SSH está restrito a `git-upload-pack`, e o servidor HTTPS responde apenas a GET. As ADRs [022](../../../docs/decisions/022-git-remoto-do-projeto.md) e [045](../../../docs/decisions/045-fetch-git-sistema.md) definem políticas diferentes; não extrapolar os resultados de uma operação para outra.

## Fixture sintética de Pull/Push · contrato da T058

**Implementação:** [roteiro e limites](../../../scripts/poc/sync-loopback/README.md), separado da fixture de Fetch. A solicitação do proprietário para fechar esta parte autoriza os cenários locais sintéticos descritos abaixo; não autoriza operações externas ou credenciais reais. A execução passou 18 cenários em 30/12/2026; resultados e limites registrados na evidência 012.

**Objetivo:** testar `PullUpstream` e `PushUpstream` do serviço, em SSH e HTTPS, com remotos, credenciais e dados criados exclusivamente para a prova. Executar integração desktop adicional apenas quando a fixture de serviço estiver demonstrada.

1. Criar diretório temporário privado com bare de demonstração, dois clones, HOME/XDG e configuração Git isolados. O remoto precisa conter somente commits e conteúdo fictícios. Fixar o processo de teste a um namespace de rede privado com somente loopback; recusar execução se essa condição não for comprovada.
2. Para SSH, gerar chave de host, chaves de cliente e `known_hosts` próprios. A fixture de escrita deve aceitar apenas upload/receive-pack para o repositório descartável, após validação estrita do comando e alvo; não habilitar shell, encaminhamento nem outros repositórios. O agente, caso usado, deve ser temporário, não o da conta. Testar host não reconhecido, chave recusada e chave autorizada.
3. Para HTTPS, iniciar servidor Git de demonstração com TLS e CA temporária verificada, autenticação fictícia e suporte explícito a leitura e escrita. O servidor HTTP GET do Fetch atual não cumpre esse requisito. O helper de credenciais deve ser temporário e apontar só para a fixture; testar credencial ausente, inválida e válida sem registrar segredos.
4. Para cada operação e protocolo, usar `GitRequest::PullUpstream` e `GitRequest::PushUpstream` através do serviço ArP, não apenas CLI Git. Inicializar upstream de fixture, verificar que a política da ADR 022 é aplicada e exercitar sucesso, rejeição e falhas de autenticação. Usar fixture independente por cenário; não misturar resultados.
5. Conferir refs remotas, HEAD local, índice e arquivos antes/depois. Para Pull, testar avanço e conflito textual; para Push, aceitar avanço e rejeitar divergência sem force, preservando o commit local. Em falhas e cancelamento, registrar possível alteração e conferir encerramento dos processos, sem presumir rollback.
6. Testar host SSH desconhecido e certificado TLS inválido sem desativar verificação; demonstrar mensagens úteis e ausência de dados sensíveis. Garantir prazos, limpeza dos servidores, agentes e temporários e resultado explícito se alguma verificação ou limpeza falhar.
7. Preparar testes ignorados por padrão em `src-tauri/tests/git.rs` e um roteiro de execução próprio em `scripts/poc/` que revalide o namespace, o endereço de loopback, a identidade da fixture e os parâmetros antes de iniciar. Revisar o mecanismo e obter a autorização aplicável para iniciá-lo; o roteiro está em `scripts/poc/sync-loopback/run.py`. A autorização desta rodada decorre da solicitação específica do proprietário para concluir a T058, não da autorização histórica do Fetch.

## Validação externa em ambiente de demonstração · T059 preparada

O cenário proposto usa **um repositório remoto privado e descartável**, separado de projetos reais, e dois clones locais descartáveis contendo exclusivamente arquivos gerados para o teste. O acesso usa a configuração SSH ou HTTPS da conta somente depois de o proprietário identificar o alvo e autorizar explicitamente cada operação de rede e envio. A criação ou exclusão do remoto, alterações de credenciais e qualquer teste destrutivo não estão autorizados por este roteiro. Não solicitar senha, chave privada ou token na conversa.

A T059 foi concluída em 30/12/2026: conta e ref remota conferidas, dupla nova de clones
preparada e conteúdo exato dos dois envios registrado no
[roteiro SSH real](validacao-ssh-real.md). A T060 passou posteriormente com dois commits/Push, dois Fetch e dois Pull pela interface;
resultados e limites na seção T060 da evidência 012. O roteiro conserva o estado inicial
e não deve ser repetido sobre os clones já avançados.
A tabela e o relato abaixo preservam a preparação histórica de 29/12; os parâmetros
atuais e os novos caminhos estão no roteiro SSH real.

### Parâmetros históricos da preparação inicial

| Parâmetro | Valor aprovado |
| --- | --- |
| Serviço e identidade do repositório de teste | `github.com/piterog/test_arpi`, indicado pelo proprietário; não inferir configurações de visibilidade. |
| Protocolo, conta e autenticação a usar | SSH com configuração existente; consulta somente de leitura passou sem prompts. Identidade da conta não foi inventariada. |
| Caminhos absolutos dos clones de demonstração e verificação de que contêm somente fixture | `/tmp/arp-teste-github-lbzqja6e`: repositório recém-criado contendo `teste-arp.txt` sintético; segundo clone ainda não preparado. `/tmp` é temporário. |
| Branch upstream e conteúdo sintético publicado | `main` rastreia `origin/main`, commit `e5534553d7c531c01c32fc7f25d5296745a46712`. `teste-arp.txt` contém exatamente `Teste de sincronização do ArP.` e `Conteúdo sintético, sem dados de projeto.`, em linhas separadas. |
| Ações de rede e conteúdo exato a enviar | Primeira branch publicada por solicitação explícita. Revisar e autorizar cada alteração sintética e ação de envio adicional. |
| Limites, limpeza local e responsável pelo repositório remoto | Usar apenas o alvo escolhido; não remover remoto automaticamente. Segunda fixture, limpeza e responsável devem ser confirmados antes de novas etapas. |

### Consulta inicial e preparação local

Consulta HTTPS sem credenciais pediu autenticação e falhou; isso não determina a visibilidade do repositório. A consulta `git ls-remote` por SSH, sem prompts e com verificação de host, terminou com sucesso e nenhuma ref retornada inicialmente em 2026-12-29. Após solicitação explícita do proprietário, foi criado o commit sintético `e5534553d7c531c01c32fc7f25d5296745a46712` com identidade de demonstração e feito `git push -u origin main` por SSH, sem force. Nova consulta confirmou `HEAD` e `refs/heads/main` com o mesmo commit; o repositório local ficou limpo e rastreando `origin/main`.

Essa publicação inicial usou a CLI Git, não o ArP. Em seguida, o proprietário relatou que o roteiro manual no ArP funcionou conforme descrito, incluindo a mensagem de Push em andamento e a de sucesso. A observação não foi verificada independentemente e faltam dados de versão e revisão. A constituição proíbe a IA de fazer commit ou push automaticamente.

### Sequência proposta, após preencher os parâmetros e obter autorização

1. Conferir visualmente a identidade do alvo e os clones; não usar o projeto ArP, Interflora ou outro repositório profissional. Registrar revisão do aplicativo, SO, versões das ferramentas e estado inicial sem publicar URLs com credenciais, usuários, tokens, dados internos ou conteúdo não sintético.
2. Preparar, localmente, uma alteração textual sintética pequena e verificável e mostrar ao proprietário exatamente o conteúdo e a branch de destino. O proprietário inicia explicitamente o Push no ArP após autorizar o envio; conferir o resultado e a ref remota autorizada. Não usar force.
3. Em clone de demonstração independente, o proprietário prepara e autoriza uma segunda alteração sintética no mesmo alvo; atualizar o primeiro clone pelo Fetch e Pull do ArP e comparar refs, HEAD e conteúdo esperado. Não sobrescrever mudanças não selecionadas. Operações que enviem conteúdo exigem autorização própria.
4. Se o ambiente de demonstração permitir sem alterar a configuração ou credenciais da conta, avaliar também host não reconhecido ou identidade inválida em ambiente separado; caso contrário, manter esses casos para a fixture sintética e registrar a não execução. Não editar `known_hosts`, arquivos SSH, cofres ou credenciais para forçar a falha.
5. Registrar resultados observáveis, avisos, falhas e processo residual no [inventário](../../../docs/evidence/027-us1-git-inventario.md), redigindo dados sensíveis. Não afirmar que uma conexão bem-sucedida com um serviço comprova outros serviços ou protocolos. Limpar apenas fixtures locais cuja identidade tenha sido confirmada; o proprietário decide o destino do remoto.

**Ponto de parada:** se o alvo, o conteúdo, a identidade, o resultado da operação ou as condições de limpeza forem incertos, interromper e registrar o estado. A aprovação será pedida com a prévia concreta assim que o ambiente for identificado e preparado, antes da operação externa.
