# ADR 045 — Fetch em projeto confiável com Git do sistema

**Estado:** direção solicitada pelo proprietário: aproximar a experiência de Fetch
do PhpStorm e VS Code, usando Git e SSH do sistema. Fluxo implementado e testado no
escopo de fixtures descrito na [evidência 012](../evidence/012-fedora-1-0.md).

## Decisão

Ao conceder confiança ao projeto, o usuário autoriza o Fetch iniciado pela interface a
usar as configurações Git do repositório e da conta e a configuração SSH do sistema e
da conta. Essas configurações podem alterar o destino, usar proxies e executar
comandos definidos nelas. A concessão é mais ampla do que a direção das ADRs 029 e
043; para Fetch, esta decisão substitui a exigência de tratar configuração local como
não confiável, de fixá-la por montagem privada e de confirmar o destino em toda
operação. A confirmação de confiança do workspace continua necessária. A confiança não
transforma configuração mutável em um snapshot e não garante qual endpoint será usado.

O Fetch continua iniciado manualmente, com seleção do upstream pelo backend; sem URL,
caminho, refspec ou comando arbitrário da interface. Preservam-se autorização da janela,
revogação, fila por repositório, prazo, cancelamento e limites existentes. A primeira
fatia mantém o escopo de refs da ADR 028 e a restrição de transportes existentes. Essas
restrições não impedem comandos escolhidos pela configuração de um projeto confiável.
Não há fetch automático. O SSH e a política do sistema permanecem responsáveis por
identidade de host e autenticação, sem copiar credenciais para o ArP. Falha após o início
deve indicar possível alteração do repositório.

O processo usa `/usr/bin/git`, remove variáveis `GIT_*` herdadas, limita transportes a
SSH, HTTPS e arquivo e fixa opções para esta operação, incluindo desativação de hooks,
fsmonitor e comando de refs alternativas. Portanto não reproduz todas as configurações
possíveis do Git ou do ambiente de terminal. Alguns destinos são recusados para evitar
exposição de credenciais; consultar o módulo Git para os limites observados.

Pull e Push continuam sob a ADR 022; esta alteração não modifica sua política. Não se
alega que PhpStorm ou VS Code usem exatamente as mesmas opções ou ofereçam estas
garantias. As provas das ADRs anteriores permanecem registradas como pesquisa, não como
garantias da nova direção.

## Riscos e validação

Um repositório confiável, ou processo capaz de alterar seus metadados, pode influenciar
o destino e executar comandos durante o Fetch. Essa é uma mudança deliberada de modelo
de confiança e deve aparecer na interface de confiança do projeto. Confiança deve ser
revogável; a revogação solicita cancelamento, mas não reverte efeitos já ocorridos.
Testar com repositórios e servidores sintéticos, incluindo configuração local com include,
SSH, host desconhecido, credenciais de fixture, cancelamento e indisponibilidade sem
confiança. Validar a interface e o IPC antes de declarar a função disponível.
