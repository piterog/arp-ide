# ADR 022 · Pull e push com o remoto do projeto

**Aprovada pelo proprietário em 18/12/2026.**

## Contexto

Pelo [módulo Git](../modules/GIT.md), Pull e Push aceitam só um remoto bare local escolhido
pelo seletor, com transporte `file`, sem autenticação e com a configuração global isolada.
O ponto 12 da [spec 004](../../specs/004-ia-e-git-rapido/spec.md) pede Pull e Push no
rodapé para uso diário, o que exige o remoto real da branch atual. A
[ADR 010](010-git-isolation.md) continua valendo para as leituras e comparações.

## Decisão proposta

Pull e Push usam só o remoto e a branch de upstream da branch atual, sem force e sem refspec
vinda da WebView. Sem upstream, o rodapé explica e não faz nada. Pull mantém a política
atual de merge e encaminha conflitos ao painel Git.

Liberar só os transportes `ssh`, `https` e `file` por `GIT_ALLOW_PROTOCOL`. A autenticação
vem do sistema: o agente SSH herdado e o helper de credenciais da configuração global ou de
sistema do usuário. Recusar a operação quando a configuração do repositório definir
`core.sshCommand`, `credential.*`, `url.*.insteadOf`, `url.*.pushInsteadOf`,
`remote.*.uploadpack`, `remote.*.receivepack` ou `http.*`. Usar `GIT_TERMINAL_PROMPT=0`.
Senha ou frase de acesso só pelo agente ou pelo askpass do sistema, nunca pela WebView.
Host desconhecido falha com orientação para conectar uma vez pelo terminal.

Manter fila por repositório, prazo de 120 s, cancelamento do grupo de processos e limite de
saída. Redigir URLs com usuário ou token nos diagnósticos. Os hooks seguem a política atual
do serviço Git para projetos confiáveis. O remoto bare local da PoC continua disponível nos
testes.

## Alternativas e consequências

Manter só o remoto local deixaria a barra sem uso diário. Mandar o usuário ao terminal não
atende ao pedido. Uma biblioteca Git embutida traria nova dependência e reimplementaria a
autenticação.

O ArP passa a acessar a rede nas operações de sincronização. As credenciais continuam com
o agente SSH, o helper ou o cofre do sistema. A configuração global do usuário é confiável
nessas operações; a do repositório, não. Mensagens do servidor remoto são dados não
confiáveis e aparecem redigidas.

## Evidências e aceite

Remotos descartáveis por `file`, SSH em `localhost` e HTTPS local de teste, se disponíveis
sem instalar pacotes. Recusa das chaves de configuração listadas, falta de upstream, host
desconhecido, rejeição sem force, conflito, cancelamento e ausência de processos residuais.
Registrar os resultados e os cenários indisponíveis na evidência da rodada.
