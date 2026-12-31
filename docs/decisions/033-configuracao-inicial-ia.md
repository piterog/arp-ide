# ADR 033 — Proposta de configuração inicial de IA

**Estado:** direção aprovada pelo proprietário em 23/12/2026; não implementada. Complementa a [ADR 021](021-ia-ferramentas-da-conta.md) para configuração e não autoriza chat, instalação de ferramentas, alteração de credenciais ou envio de conteúdo. O fluxo permanece sujeito aos portões desta ADR.

## Problema

As preferências existentes escolhem Codex, Claude Code ou nenhuma ferramenta e podem ser alteradas após abrir um workspace. As chamadas atuais exigem identidade de workspace para validar armazenamento privado externo ao projeto. A 1.0 também pede configuração na primeira abertura ou instalação, com opção de adiar, sem bloquear uso local.

## Fluxo proposto

1. Na janela principal, após inicialização, uma tela acessível oferece **Configurar**, **Nenhuma ferramenta** e **Depois**; não exige abrir projeto nem autenticar para usar o editor. Não iniciar ferramenta de geração, instalar pacotes, mudar credenciais ou enviar contexto por abrir a tela. A opção **Depois** encerra a tela e permite oferecê-la novamente no próximo início; escolher explicitamente nenhuma ou salvar uma ferramenta conclui a etapa, mantendo as preferências acessíveis depois.
2. Para Codex ou Claude Code, reutilizar identificação fechada e modelo opcional já validados na ADR 021. Exibir presença do executável e versão quando verificadas; presença não significa login. Orientar instalação e autenticação pelo terminal, sem afirmar que login foi testado. Erros posteriores de autenticação devem ter orientação específica quando reconhecidos.
3. Guardar somente escolha, modelo e estado da etapa em armazenamento privado da conta, com versão de esquema, tamanho limitado e escrita atômica. Nunca gravar tokens, sessões, conteúdo do projeto ou resposta de IA. Uma configuração v1 já existente deve ser preservada e considerada uma escolha anterior, inclusive `none`; ausência de arquivo é diferente de arquivo inválido ou leitura negada. Falha ao ler/gravar deve ser visível e não concluir a etapa silenciosamente.
4. Definir comandos IPC tipados mínimos para consultar estado e salvar ou adiar sem workspace, restritos à janela principal autorizada. Outros contextos e dados não entram no contrato; nenhuma janela pode fornecer caminho de armazenamento, nome de executável ou comando. O fluxo posterior de preferências continua disponível e usa a mesma validação e registro, evitando duas fontes de verdade.
5. Manter as restrições de propriedade, permissões, symlinks e arquivos especiais do armazenamento privado atual. **Questão obrigatória antes da implementação:** sem workspace aberto não é possível comparar a pasta de dados com a raiz de um projeto futuro. Definir uma política para XDG_DATA_HOME alterado e para seleção posterior de projeto que contenha a pasta de dados, sem expor preferências no projeto nem impedir o uso local indevidamente. Não desabilitar a checagem existente por conveniência; se o requisito não puder ser atendido, manter a parte que depende dele indisponível e explicar a limitação.
6. Serializar ou vincular a gravação ao estado observado para evitar que janelas concorrentes sobrescrevam uma escolha mais recente; falha ou interrupção não deve transformar dados corrompidos em padrão válido. A política exata de concorrência, migração e recuperação precisa ser testada antes do aceite.

## Regressões e aceite

- Primeira abertura sem provider, configurar cada ferramenta simulada, adiar e reabrir, escolher nenhuma, fechar sem gravar e alterar preferências mais tarde; comparar persistência após reinício e migração de registro existente.
- Mockar detecção ausente ou com falha, erro de login reportado por ferramenta, modelo inválido, falha de armazenamento, conteúdo inválido e permissões inadequadas. Não realizar chamadas reais; os adaptadores simulados registram que nenhuma geração ou transmissão ocorreu.
- Testar janela não autorizada, duas janelas concorrentes, armazenamento sob projeto, links e troca de diretórios, e fechamento durante escrita. Confirmar que erro de armazenamento é explícito e não expõe credenciais nem conteúdo de projeto.
- Validar foco, teclado, leitor de tela, janelas estreitas e abertura local sem ferramenta; registrar os resultados no Fedora. Documentar comandos, limites, migração e pendências.

## Alternativas e decisão pendente

### Proposta para concorrência entre escolhas

#### Análise de ameaça e resultado · em elaboração

O objetivo mínimo é evitar sobrescrita silenciosa entre instâncias ArP participantes
que compartilham o mesmo registro, inclusive em namespaces de rede distintos. O desenho
deve especificar o que ocorre quando uma versão anterior, que não participa do
protocolo, permanece em execução: não se pode supor sua cooperação. Alteração de
arquivos por processos externos da mesma conta pode ignorar o protocolo; propriedade e
modo Unix não isolam processos da própria conta. A garantia aplicável a esses processos
e a detecção de troca de diretório permanecem questões a decidir e demonstrar.

Uma leitura retorna ausência, registro válido ou erro distinto; só registro válido ou
ausência reconhecida podem formar uma revisão. Corrupção, permissão, erro de I/O e
falha de identificação não podem criar revisão de ausência. Uma gravação deve retornar
conflito se a revisão não corresponder, recusa explícita quando não puder obter ou
validar a coordenação e resultado incerto se não for possível determinar o efeito de
uma falha após iniciar a substituição. A interface não deve fechar como se tivesse
salvo quando receber erro ou resultado incerto; deve exigir atualização antes de nova
tentativa. O prazo concreto e as condições sob as quais sucesso pode ser confirmado
dependem do mecanismo, permanecem em aberto e exigem testes.

O projeto precisa manter modo restrito e navegação local disponíveis se o armazenamento
de IA for recusado; acesso à configuração não pode criar arquivos no projeto. A prova
de XDG e projetos futuros é independente e não se resolve apenas com coordenação.

Uma opção para avaliação é associar ao estado lido uma revisão opaca do registro e
exigir essa revisão ao salvar. A comparação e a substituição teriam de ocorrer
sob a mesma exclusão mútua entre processos, compartilhada pela configuração inicial
e pelas preferências posteriores; proteger apenas a janela ou comparar antes de
adquirir o bloqueio não evita a sobrescrita. Uma gravação com revisão divergente
retornaria erro estruturado e pediria atualização da tela, sem substituir a escolha
mais recente. A ausência inicial também precisa de uma revisão própria e mudanças
que retornem ao mesmo conteúdo não devem passar despercebidas. Falhas de leitura,
registro inválido ou impossibilidade de obter o bloqueio não devem ser convertidas
em ausência.

O proprietário aprovou essa direção; o mecanismo ainda não foi implementado. Antes de adotá-la,
definir identidade e ciclo de vida da revisão, recuperação após interrupção, limite
de espera e comportamento de processos externos. Testar duas instâncias reais,
inclusive leituras simultâneas da ausência, mudanças entre leitura e gravação,
escritas interrompidas e registros inválidos. A política também não resolve a
sobreposição entre diretório de dados e um projeto aberto posteriormente: esse
portão permanece independente e o acesso sem workspace continua indisponível.

A inspeção do armazenamento atual identificou que `read_record` e `write_record`
são chamadas separadas, e que a escrita substitui o arquivo sem comparar uma revisão
observada. O contrato IPC atual de gravação também não recebe revisão. Assim, uma
comparação apenas no frontend não atende à decisão: é necessário alterar o contrato
e coordenar todos os escritores participantes, mantendo as verificações de diretório
privado existentes. Essas observações são estáticas; não constituem teste de corrida.

Uma prova posterior identificou um limite concreto: ao renomear o diretório privado
bloqueado e criar outro no mesmo caminho, um segundo bloqueio no diretório novo também
foi adquirido. Portanto, `flock` no diretório, isoladamente, não garante exclusão entre
gravadores que resolveram instâncias diferentes. A solução deve enfrentar substituição
de caminho e demonstrar suas garantias; a prova não autoriza integrar esse bloqueio.
Gravações por descritores fixados foram observadas em diretórios distintos após a
troca, mas o sucesso em um diretório renomeado pode não refletir o caminho atual.
Uma política de erro deve cobrir também esse caso e a restauração do diretório antigo.

Outra prova avaliou um socket Unix abstrato como trava independente do caminho.
Processos no mesmo namespace de rede disputaram o nome, mas um processo em outro
namespace de rede conseguiu usar o mesmo nome simultaneamente. Como namespaces
distintos podem compartilhar o armazenamento, esse mecanismo isolado também não
garante exclusão para todos os gravadores. A prova não testou autenticação do dono,
negação de serviço, inicialização ou integração ao ArP. Nenhum mecanismo substituto
foi aprovado ou integrado com base nela.

Oferecer a configuração somente depois de abrir um projeto reutilizaria a identidade atual, mas pode não satisfazer a primeira abertura solicitada. Instalar ferramentas ou validar login automaticamente aumentaria privilégios e pode acessar contas; não é proposto. Nova API genérica de arquivos ou comandos não é aceitável.

Os testes existentes cobrem preferências após abrir workspace, inclusive cancelar, escolher nenhuma e falha de leitura; não cobrem abertura inicial. O proprietário aprovou a direção em 23/12/2026, condicionando a funcionalidade ao cumprimento dos portões; armazenamento sem workspace e tratamento de sobreposição ainda exigem solução.

## Implementação parcial

O serviço agora distingue internamente ausência de registro de escolhas v1 existentes, inclusive `none`, com testes de recusa para registro inválido e janela incorreta. A leitura permanece vinculada ao workspace; não existe novo comando IPC. Um componente isolado oferece as três opções propostas e orienta que presença não comprova login; seus eventos não fazem gravação ou geração. O componente ainda não está ligado ao aplicativo, e não há fluxo inicial disponível. Armazenamento sem workspace, política de sobreposição com projeto futuro, proteção contra gravação obsoleta, migração integral e validação desktop permanecem pendentes.
