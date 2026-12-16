# ADR 007 — Limpeza do analisador após encerramento inesperado

**Estado: implementada e aprovada pelo proprietário em 2026-12-08.**

## Evidência

Em 2026-12-08, após tentativas desktop que falharam e tiveram a aplicação encerrada pelo
WebDriver, 11 processos Phpactor continuaram vivos. Seus diretórios de trabalho e comandos
foram verificados individualmente como pertencentes às demonstrações `/tmp/arp-poc-validation-*`;
foram encerrados por pidfd e conferidos. A causa precisa de cada falha de teste não foi
atribuída ao produto, mas a sobrevivência dos analisadores após o fim do pai foi observada.
Encerramentos normais explícitos dos workspaces foram aprovados em testes separados.

O novo executor de testes usa namespace PID descartável e confirmou, com erro deliberado de
seleção, que nenhum analisador daquela demonstração permaneceu após o teste. Essa contenção é
da infraestrutura de testes; não corrige o encerramento inesperado no aplicativo normal.

## Proposta

Desenvolver e validar um supervisor local mínimo para cada sessão do analisador no Linux,
usando apenas código interno e comunicação por descritor privado. O supervisor será iniciado
como líder do grupo de processos, manterá um canal de vida cuja outra ponta pertence ao ArP,
iniciará somente o runtime PHP e PHAR já validados e encerrará o grupo ao detectar EOF do
canal após a morte do ArP. O fechamento normal continua usando o protocolo e prazos existentes.
O grupo não poderá ser sinalizado após perda da identidade do líder; fechamento de descritores,
falhas ao iniciar e condições de corrida serão tratados como erros explícitos. O helper não
será exposto ao frontend nem aceitará shell genérico ou comandos definidos pelo projeto.

Antes de considerar a proposta concluída, preparar regressões com processos descartáveis para
encerramento normal, morte abrupta do pai, falhas de inicialização, filhos do analisador,
concorrência entre workspaces e ausência de sinais a grupos não relacionados. Medir e limitar
o custo do supervisor e documentar os resultados. Testar também o comportamento do terminal e
operações pontuais; qualquer extensão desta solução a eles será tratada explicitamente.

## Alternativas e limites

`PR_SET_PDEATHSIG` isoladamente não é suficiente como desenho: no Linux o sinal está associado
à thread que criou o filho, e o `language_start` atual usa `spawn_blocking`; uma thread pode
terminar antes da aplicação. Além disso, sinalizar somente o processo PHP não garante a coleta
dos seus descendentes. Uma unidade systemd/cgroup por sessão adicionaria dependência de um
gerenciador externo. A proposta exige revisão da implementação e testes de corrida; não
promete cobertura de falhas do próprio supervisor antes de essas condições serem verificadas.

O aceite da PoC continua sujeito às evidências de T047/T048 e à decisão T050.

## Implementação e validação

O binário ArP reentra em um modo interno restrito como supervisor, recebe o canal privado de
vida por descritor não herdável pelo analisador e inicia somente o runtime/PHAR validados. EOF
aciona a coleta limitada do grupo próprio do analisador. O encerramento normal fecha o canal e
mantém o protocolo LSP existente; a WebView não recebe comando para invocar o supervisor.
O supervisor aguarda por leitura com timeout de 100 ms, sem polling rápido.

Teste descartável com analisador e descendente confirmou a coleta após EOF. Em sessão desktop
real, o teste verificou a identidade do processo ArP e enviou SIGKILL somente a ele; tanto o
analisador falso quanto seu descendente desapareceram do procfs. O teste não usou namespace PID,
usou seletor de pasta simulado e D-Bus privado. A suíte de linguagem confirmou fechamento de
sessões ainda inicializando.

A inspeção posterior identificou saída prematura do líder e fechamento normal que poderia matar
o supervisor antes da limpeza. O supervisor mantém a identidade do líder até enviar os sinais
ao grupo; encerramento normal aguarda a coleta em vez de sinalizar o supervisor. Regressões
unitárias para EOF e para saída prévia do líder passaram. Os testes Cargo de integração informam
explicitamente o caminho do binário de teste apenas em builds de depuração; em produção a
supervisão usa o próprio executável, sem depender de seu nome. Falha do próprio supervisor e
processos que abandonam o grupo continuam fora da garantia. A regressão desktop foi repetida
com sucesso no release após essas correções; o teste de fechamento durante inicialização também
passou usando o binário real explicitamente informado pelo harness de integração.

Os caminhos de falha ao preparar pipes ou threads agora fecham o canal de vida e esperam o
supervisor terminar; falhas de coleta retornam `CleanupFailed`. Testes unitários simularam
stdin ausente com EOF e coleta confirmados e stdout ausente com falha explícita do supervisor.
Falhas reais de criação de threads e de `fcntl` não foram induzidas.
