# ADR 029 — Proposta de configuração fixada para fetch Fedora

**Atualização:** para Fetch, a direção de configuração fixada foi substituída pela
[ADR 045](045-fetch-git-sistema.md), por escolha posterior do proprietário. O texto
abaixo preserva a pesquisa e seus resultados, não os requisitos atuais para Fetch.

**Estado:** direção aprovada pelo proprietário em 23/12/2026; arquitetura ainda não implementada nem validada. Complementa as ADRs [022](022-git-remoto-do-projeto.md) e [028](028-fetch-upstream.md), sem alterar suas decisões. O fetch permanece bloqueado no IPC. A aprovação da direção não constitui demonstração de segurança nem encerra os pontos técnicos.

## Problema

A configuração Git local pode mudar depois de ser verificada e antes de o subprocesso usá-la. Uma regressão demonstrou execução de comando nessa janela; uma proteção pontual cobre a opção específica, mas não todas as fontes ou alterações concorrentes. A [evidência 012](../evidence/012-fedora-1-0.md) registra os testes, inclusive as falhas de pesquisa. A configuração global da conta é confiável na ADR 022; a configuração do repositório não recebe essa confiança.

## Direção proposta

Para Fedora/Linux, investigar um auxiliar de fetch com ciclo de vida controlado e falha fechada. A direção foi aprovada pelo proprietário; a implementação dependente exige o fechamento dos pontos técnicos abaixo, e essa aprovação não equivale a aceitar o recurso.

1. Fixar por descritor, com resolução segura e sem seguir links ou montagens não autorizadas, a raiz e o diretório `.git` suportado. Capturar branch, upstream, URL e revisão da configuração por meios que não executem comandos nem interpretem includes não autorizados. Definir um subconjunto de sintaxe e formatos; se qualquer campo necessário, include, worktree, formato de refs ou caminho não puder ser validado, recusar com explicação. O frontend continua sem fornecer URL, refspec ou argumentos.
2. Construir uma configuração mínima privada, sem copiar opções executáveis do repositório. Num namespace de montagem privado, apresentar essa configuração sobre o arquivo `config` do diretório Git fixado, usando um filesystem temporário somente de leitura. Garantir que diretório e montagem usados pelo subprocesso sejam os mesmos fixados, inclusive se o caminho `.git` for substituído. A prova de plataforma usou tmpfs e descritor, mas não demonstra, por si, proteção contra outros processos ou captura inicial segura.
3. Antes de executar Git, remover capacidades e definir `no_new_privs`; impedir remount e acesso não autorizado aos caminhos, descritores e executáveis por política de contenção específica. Git opera no diretório fixado com refspec construída pelo backend, desabilitando hooks, fsmonitor, tags, prune, submódulos e manutenção conforme ADR 028. O auxiliar deve poder encerrar o processo e seus filhos e falhar fechado se a contenção ou o namespace não estiver disponível.
4. Preservar autenticação autorizada de SSH/HTTPS, inclusive agente e helper da conta, sem aceitar comandos do repositório. **Decisão ainda necessária:** quais configurações globais e includes da conta serão aceitos e como fixá-los ou tratá-los como confiáveis durante a operação; compatibilidade com SSH config, helpers, askpass e certificados precisa de prova. Não registrar conteúdo de configuração, URLs com credenciais ou segredos em logs.
5. Revalidar vínculo de janela, confiança, geração, branch e upstream antes de iniciar. Preservar prazo de 120 s, serialização por repositório, limites de saída, cancelamento, erro estruturado e sinalização de possível alteração após início. Revisar limites de CPU, memória, disco, processos, duração de setup e limpeza; não presumir rollback de objetos ou metadados. Especificar o comportamento quando o estado muda depois da última leitura e quando a transação de refs falha.
6. Rejeitar explicitamente repositórios ou ambientes não suportados, em vez de executar o caminho antigo sem contenção. Limpar apenas recursos temporários próprios; falha de limpeza deve ser visível. O uso de namespace, `tmpfs`, `/proc` e políticas de segurança do Fedora deve ser validado no ambiente de referência e documentado.

## Questões que bloqueiam implementação e aceite

- Fechar a representação validada de configuração, a semântica de includes e o vínculo entre a URL capturada e a usada pelo Git; não confiar apenas em uma leitura anterior do arquivo.
- Definir e demonstrar uma política de filesystem, processos e descritores que permita Git, bibliotecas, certificados e autenticação da conta sem autorizar execução ou leitura indevidas a partir dos metadados do repositório. Landlock/seccomp da ADR 010 foram aprovados para comparação sem rede e não podem ser ampliados automaticamente.
- Verificar troca concorrente de diretórios, config, refs, objetos, alternates e arquivos especiais antes e durante o uso; documentar os limites de concorrência que não puderem ser eliminados. O diretório temporário somente de leitura precisa ser protegido contra alteração ou remontagem por processos não autorizados, não apenas pelo próprio Git.
- Demonstrar SSH e HTTPS com host desconhecido, credenciais válidas e inválidas e os adaptadores e caminhos de autenticação efetivamente suportados. As provas locais cobrem apenas HOME e helpers sintéticos; não presumir compatibilidade com toda configuração de conta.
- Testar limites, volume grande, falta de espaço, falha de montagem, indisponibilidade de user namespaces, cancelamento, timeout, revogação, término forçado, falhas de cleanup e ausência de processos de fixture remanescentes. Exercitar o comando completo pelo IPC e desktop antes de remover o bloqueio.
- Medir setup e operação nas fixtures e em repositórios de demonstração declarados. Registrar custos, requisitos de kernel e comportamentos não suportados antes do aceite.

## Alternativas

**Continuar com verificação de configuração seguida de Git no original:** rejeitada para liberação por causa da corrida demonstrada. Fixar opções individuais ajuda casos conhecidos, mas não prova cobertura completa.

**Buscar em cópia privada e importar objetos e refs:** duas provas locais mostraram busca na cópia e, separadamente, importação e transação de refs. A solução ainda precisa de isolamento de rede, importação segura e limitada, integridade, recuperação, compatibilidade e análise do custo de copiar objetos. Ela permanece alternativa se a direção acima não cumprir os portões.

**Usar uma biblioteca Git:** exigiria dependência e revisão equivalentes para autenticação, formatos, concorrência e isolamento; não é adotada por esta proposta.

## Evidências e decisão pendente

Provas locais passaram para configuração montada somente de leitura, recusa de remontagem pelo perfil sem capacidades, diretório fixado e seis cenários SSH/HTTPS sintéticos. Uma tentativa de montagem de `memfd` selado falhou. Os detalhes, comandos e limites constam na [evidência 012](../evidence/012-fedora-1-0.md). O proprietário aprovou expressamente a direção em 23/12/2026, condicionando a implementação ao fechamento dos pontos técnicos e mantendo o bloqueio de IPC até a validação.

Uma prova adicional consultou um arquivo de configuração de fixture com `git config --file --no-includes`, incluindo detecção de campos de include e valores duplicados. Ela não demonstra abertura segura nem define a política de aceitação; também não prova que consultas posteriores ao repositório usem a mesma configuração.

Em outra prova de fixture, um descritor preservou a referência ao arquivo após substituição do caminho e recusou link com `O_NOFOLLOW`, mas uma escrita no próprio inode permaneceu visível. Abrir o arquivo não cria um snapshot coerente; o método de captura e os limites dessa garantia precisam ser definidos e demonstrados.

Uma prova posterior de `FICLONE` para destino anônimo no mesmo filesystem passou no Btrfs de referência durante escritas concorrentes, mas retornou `EOPNOTSUPP` no tmpfs de `/tmp`. A [documentação Linux](https://man7.org/linux/man-pages/man2/ioctl_ficlonerange.2.html) descreve atomicidade da clonagem suportada em relação a escritas concorrentes. É uma opção de pesquisa para captura de um arquivo, não uma solução aprovada: compatibilidade, caminhos, limpeza, mudanças de outros metadados e comportamento sem suporte continuam em aberto.

Uma prova combinada posterior capturou URL sintética por reflink, montou configuração mínima em tmpfs e executou seis casos SSH/HTTPS de loopback usando o descritor Git fixado após substituição de caminho. Os casos passaram; a [evidência 012](../evidence/012-fedora-1-0.md) discrimina seus limites. Ainda faltam resolver captura segura da raiz e metadados, configuração global da conta, revogação, contenção abrangente, limites e cleanup antes da implementação dependente.

Uma hipótese de confidencialidade do tmpfs isolado falhou: processo pai da mesma conta leu arquivo pelo `/proc/<pid>/root` mesmo após `PR_SET_DUMPABLE=0`. Montagem somente para leitura recusou a escrita tentada nessa fixture, mas não provou sigilo nem imunidade contra todas as formas de modificação. A solução não pode presumir que essa montagem esconda URLs, credenciais ou outros dados; definir política específica e evitar segredos em argumentos, arquivos temporários e logs.

Uma hipótese de manter `HEAD.lock` durante a operação apresentou efeito parcial indesejado numa fixture de branches diferentes: `git switch` falhou, mas índice e arquivo mudaram enquanto HEAD permaneceu anterior. A direção aprovada não autoriza presumir que esse lock torne a concorrência segura; alternativas e semântica precisam ser demonstradas antes de uso.

Uma prova local alternativa verificou HEAD e duas refs na mesma transação `update-ref`, recusando o caso com HEAD alterado. A prova não elimina o risco de interação com uma troca concorrente durante os locks da transação, não demonstra integração com o fetch nem autoriza uso em produção.

Uma prova adicional simulou gravação parcial da URL no próprio arquivo: `git config` aceitou `https://exam` antes de o escritor completar `https://example.invalid/repo.git`. Mesmo um snapshot coerente de um único instante pode capturar um destino intermediário sintaticamente válido; uma leitura correta por si só não demonstra que a edição terminou. O resultado usa apenas arquivo sintético e não faz conexão de rede. O desenho precisa decidir como lidar com esse estado sem presumir que a configuração em um instante representa a intenção do usuário.

Uma prova adicional alimentou `git config --file - --no-includes --null --list` pela entrada padrão, em diretório vazio, e observou a URL e a diretiva de include sem abrir o arquivo incluído. Essa interface pode evitar a reabertura do caminho da configuração para interpretação de uma captura, mas não captura o arquivo, não valida a intenção da URL nem impede o fetch posterior de ler outras fontes; não foi integrada ao produto.
