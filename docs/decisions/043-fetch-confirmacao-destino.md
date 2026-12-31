# ADR 043 — Proposta de confirmação do destino do fetch

**Atualização:** para Fetch, a confirmação de destino e os controles condicionais
desta proposta foram substituídos pela [ADR 045](045-fetch-git-sistema.md), conforme
direção posterior do proprietário. O texto abaixo preserva a pesquisa histórica.

**Estado:** direção aprovada pelo proprietário em 26/12/2026: apresentar e confirmar o destino em cada operação, com as restrições iniciais descritas abaixo. Prazo de validade, fontes globais e detalhes técnicos continuam pendentes; a aprovação não demonstra os controles nem fecha os portões da [ADR 029](029-fetch-configuracao-fixada.md). Complementa as [ADRs 022](022-git-remoto-do-projeto.md) e [028](028-fetch-upstream.md). `FetchUpstream` permanece bloqueado no IPC.

## Problema

O serviço atual consulta o upstream e a URL, mas executa `git fetch` pelo nome do remoto. Git pode reler uma configuração local modificada depois da consulta. Fixar os bytes de um arquivo também não confirma a intenção do usuário: a [evidência 012](../evidence/012-fedora-1-0.md) mostrou uma URL parcial, sintaticamente aceita, durante uma escrita. Um destino exibido na interface pode ainda diferir do endpoint efetivo por regras de reescrita, alias SSH ou redirecionamento HTTPS. Mostrar ou passar uma URL com credenciais pode expor segredos.

## Política proposta para revisão

1. **Preparar sem conectar.** Em workspace confiável, o backend captura por meios seguros a identidade da raiz e do diretório Git, branch, upstream, configuração local e destino. Rejeita formatos, includes, fontes, campos duplicados ou mutações cuja interpretação não esteja fechada. A captura precisa alimentar a configuração mínima privada que o Git usará; uma comparação de hash seguida de leitura do repositório original não fixa a operação. Falha de captura, reflink, montagem ou contenção recusa a preparação, sem caminho alternativo inseguro.
2. **Exibir uma prévia verificável.** A interface apresenta ação, branch, upstream, transporte e **URL solicitada** em forma compreensível, derivada somente do backend. Isso não afirma conhecer o IP ou servidor final antes da conexão. Recusar URLs HTTPS com userinfo, query ou fragment: esses campos podem conter segredos ou alterar o recurso, e redigi-los enquanto se prossegue impediria revisar exatamente o que será solicitado. Recusar também qualquer outro destino que não possa ser mostrado por inteiro sem expor segredo. Em SSH, `git@host` pode conter um nome de usuário necessário ao roteamento, sem senha; validar e mostrar esse usuário como parte do destino, sem presumir que todo usuário SSH seja segredo. Senha ou token embutido continua proibido. A interface não fornece URL, refspec, caminho nem argumentos de Git.
3. **Confirmar cada operação.** A confirmação envia apenas um identificador opaco de prévia, que aponta no backend para um objeto de captura imutável; hash ou nova leitura do original não substituem esse objeto. Vinculá-lo à janela, workspace, geração de confiança, identidade do repositório, branch, upstream, URL solicitada exibida e bytes da configuração capturada. Propõem-se 30 segundos de validade, uma única confirmação e no máximo uma prévia pendente por workspace; esses números exigem medição e decisão. Consumir o identificador atomicamente antes de iniciar impede repetição ou execução concorrente da mesma autorização. Fechar a tela, cancelar, revogar confiança, mudar qualquer vínculo, expirar ou falhar na revalidação invalida a prévia e exige nova preparação e confirmação. O identificador não é URL nem autorização transferível entre janelas.
4. **Usar exatamente o material confirmado.** Após a confirmação, o auxiliar da ADR 029 deve entregar ao Git somente a configuração privada derivada da captura confirmada, associada ao diretório Git fixado, e a refspec construída pelo backend. Nenhum novo `remote get-url` ou valor local mutável pode decidir o destino. A URL não deve entrar em `argv`, ambiente, logs, mensagens de erro ou nome de arquivo; o mecanismo concreto para fornecê-la ao Git ainda precisa ser demonstrado. A configuração temporária também não pode conter credenciais. O namespace de montagem não fornece sigilo contra processos da mesma conta, como mostrou a evidência 012.
5. **Recusar intenção ou endpoint incertos.** Uma URL parcial válida não é distinguível de uma URL final somente por sintaxe, releitura ou espera arbitrária. A confirmação autoriza exatamente a URL solicitada mostrada, mesmo que ela seja um prefixo plausível; não detecta uma escrita parcial nem prova que o arquivo parou de mudar. A implementação precisa definir uma captura estável, revalidar os vínculos antes de iniciar, detectar ou bloquear mudança relevante e especificar o limite de concorrência depois disso. Qualquer mudança detectada invalida a prévia; se não for possível garantir que Git consumirá o objeto imutável confirmado, não iniciar. Falha após o início deve informar possível alteração de objetos ou metadados, sem alegar rollback.
6. **Separar autenticação de roteamento.** Preservar agente SSH e helpers de credenciais da conta conforme ADR 022, sem copiar segredos para a configuração privada. Definir uma lista explícita das fontes globais e includes da conta aceitos e demonstrar que nenhum deles reescreve o destino confirmado ou executa comando não autorizado. Alias, proxy, `ProxyCommand` ou include SSH que possam alterar rota ou destino sem resolução validada causam recusa; preservar as formas de autenticação permitidas quando não alterarem o destino. Regras `url.*.insteadOf` e qualquer outro roteamento indireto sem destino observável também causam recusa. Em HTTPS, impedir redirecionamento e provar essa restrição; se o transporte não permitir impedi-lo, manter HTTPS bloqueado. Uma conexão ou certificado não comprova por si só que o servidor final corresponda à URL solicitada. Host SSH desconhecido e credenciais inválidas continuam erros explícitos. A compatibilidade com toda configuração pessoal de SSH, certificados e helpers não está presumida.
7. **Manter ciclo de vida limitado.** O prazo total de 120 s, serialização por repositório, limites de saída, revogação e cancelamento da ADR 028 continuam requisitos. O desenho do auxiliar deve acrescentar limites de setup, memória, disco, processos e limpeza. Cancelamento ou falha de cleanup deve ser visível; nenhuma resposta de sucesso pode ocultar resultado incerto. A confirmação não substitui contenção de filesystem, descritores, processos e refs da ADR 029.

## Caminho de implementação condicionado

- Em `src-tauri/src/services/git.rs`, separar preparação, confirmação e execução sem ativar o executor atual pelo nome do remoto. Captura, representação validada, token e configuração privada precisam pertencer ao backend, com erros estruturados e limites. `git_snapshot.rs` e `git_isolation.rs` não devem receber rede por extensão implícita da ADR 010.
- Em `src-tauri/src/ipc/mod.rs` e `src/shared/contracts/poc.ts`, definir comandos tipados de prévia, confirmação e cancelamento somente após os portões técnicos e aprovação. Preservar o bloqueio atual de `FetchUpstream` até a validação integrada.
- Em `src/modules/git/GitPanel.vue` e `GitStatusBar.vue`, apresentar prévia, confirmação, expiração e falhas acessíveis; não liberar o botão por existir apenas uma prova de plataforma.
- Acrescentar regressões em `src-tauri/tests/git.rs`, `tests/unit/git.spec.ts` e testes desktop, com fixtures locais descartáveis e sem credenciais reais ou rede externa. Atualizar contrato 009, módulo Git, evidência e changelog conforme comportamento efetivamente entregue.

## Critérios de prova e aceite antes de liberar o IPC

Uma prova de fixture passou o nome do remoto ao Git, com a URL sintética na
configuração privada montada, inclusive nos seis casos SSH/HTTPS de loopback após
reflink e substituição de `.git`. É um passo de pesquisa, não o objeto de prévia
ou a implementação de produto; os limites estão na [evidência 012](../evidence/012-fedora-1-0.md).

Uma sondagem SSH mostrou execução de `Match exec` ao consultar configuração com
`ssh -G`; essa consulta não deve ser tratada como análise passiva de arquivo não
confiável. Em outra fixture, agente e `ssh -F /dev/null` funcionaram sem executar a
configuração sintética de HOME. Ignorar a configuração, por si só, não satisfaz a
política de recusa de rotas incertas; a compatibilidade e a política seguem pendentes.

- Demonstrar que o objeto imutável capturado e confirmado fornece os únicos bytes que determinam URL e refspec usados pelo processo, inclusive após troca de `.git`, edição da configuração, includes, múltiplas URLs, URL parcial válida, reescritas e mudanças de branch/upstream. Recusar sistemas de arquivos sem captura segura, sem fallback silencioso.
- Demonstrar consumo atômico e recusa de prévia expirada, usada, cancelada, de outra janela/workspace ou geração, e de alterações durante preparação, fila e execução; testar revogação pelo IPC e desktop.
- Exercitar `file`, SSH e HTTPS de demonstração com destino confirmado, host desconhecido, autenticação válida e inválida, alias, proxy, helper, certificados e redirecionamentos conforme a política decidida. Verificar recusa de HTTPS com userinfo/query/fragment e de rota SSH não resolvida, bloqueio de redirecionamento HTTPS e preservação do usuário SSH validado. Comprovar ausência de credenciais em UI, logs, erros, `argv`, ambiente e arquivos temporários.
- Exercitar falha de montagem, falta de espaço, namespace indisponível, volume grande, timeout, término forçado e limpeza; verificar processos e montagens residuais. Medir custo de preparação e operação no Fedora de referência.
- Demonstrar contenção do processo e dos seus filhos, proteção da configuração montada, limites de concorrência em config, refs, objetos e alternates e tratamento de transação de refs falha. Registrar garantias não alcançadas antes de pedir aceite.

## Alternativas e limites

Uma candidata conservadora para pesquisa SSH é recusar a operação quando uma fonte
de configuração da conta ou do sistema não puder ser classificada com segurança, sem
pedir ao SSH para interpretar seus bytes. A versão mais restritiva recusaria qualquer
arquivo de configuração presente, inclusive benigno. Isso pode excluir muitos
ambientes e exige inventariar fontes, permissões, links e arquivos especiais e capturar
caminhos com segurança. Uma checagem de ausência seguida de leitura pelo SSH não basta:
uma fixture criou o arquivo nessa janela e demonstrou execução de `Match exec`.

O experimento com `-F /dev/null` evitou a leitura na fixture, mas ignorar configuração
silenciosamente não satisfaz esta ADR. Para propor seu uso, ainda é necessário vincular
a decisão e a intenção confirmada ao estado capturado, definir concorrência, aliases,
porta, usuário, DNS e known_hosts, examinar outras fontes de roteamento e tratar a
substituição do socket do agente. Esta candidata não autoriza habilitar Fetch.

**Decisão de compatibilidade pendente para SSH.** A sondagem no Fedora de referência
identificou `/etc/ssh/ssh_config` como arquivo presente, com include de
`/etc/ssh/ssh_config.d/*.conf`; `50-redhat.conf` inclui a configuração da política
criptográfica da distribuição. Recusar qualquer configuração de sistema tornaria a
candidata inutilizável nesse ambiente. A prova de `-F /dev/null` não demonstrou que a
política criptográfica da distribuição seja mantida; não se deve adotá-la como produto
ignorando essa diferença. Uma escolha de direção possível é restringir inicialmente a
configuração pessoal e pesquisar captura/validação da política do Fedora; outra é
investigar também um subconjunto pessoal explícito. Em ambos os casos, os mecanismos de
captura, recusa, concorrência, agente e known_hosts continuam sujeitos às provas da ADR.

Executar `git fetch` com uma URL capturada em argumento reduziria uma releitura, mas poderia expor segredos em `argv` e não fixaria outras fontes de configuração. Revalidar configuração antes da chamada não elimina a corrida demonstrada. Uma aprovação persistente por remoto não resolveria mudança posterior do destino; por isso se propõe confirmação por operação. Restringir a primeira versão a URLs e configurações sem roteamento indireto reduz compatibilidade, mas permite recusa explícita enquanto a política de autenticação da conta é comprovada.

A confirmação expressa a autorização para o destino apresentado ao usuário; isoladamente, não fixa configuração, impede escrita concorrente, comprova endpoint de rede nem protege segredos. A direção de confirmação por operação e as restrições iniciais foram aprovadas; as fontes globais, o prazo e os detalhes de apresentação e implementação continuam por definir e validar. A arquitetura e o aceite continuam condicionados à ADR 029 e às provas acima.
