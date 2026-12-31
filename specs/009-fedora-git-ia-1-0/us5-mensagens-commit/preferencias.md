# Plano complementar · modelos e preferências de sugestão de commits

**Data:** 31/12/2026 · **Estado:** planejado, não implementado.
**Prioridade:** P2, melhoria posterior solicitada pelo proprietário sem urgência.
**Branch Git:** `003-melhorias-piloto`; feature 009, sem criar/trocar branch.
[Plano US5](plan.md) · [spec](../spec.md) · [fila canônica](../tasks.md).

## Objetivo e decisões do proprietário

Substituir a digitação de modelo por seleção e oferecer controles claros para as
sugestões. A primeira solicitação incluía referência a títulos/conteúdo de commits
anteriores; o proprietário respondeu **“Esquece essa parte, não faz sentido”** ao
esclarecimento. Essas duas opções foram retiradas. O diff staged atual continua
sendo a base; não coletar histórico, diffs antigos ou conteúdo unstaged para isso.

Este incremento não interrompe T094–T096, não reabre G1/T093, não muda o aceite US1
nem habilita modelos/ferramentas reais. Pode ser desenvolvido offline quando for
priorizado, após G2, sem exigir chamada real. A sequência G3/G4 conserva seus portões;
o momento de incorporar o incremento à entrega é decisão de priorização, não uma
mudança silenciosa nos critérios de aceite já existentes.

## Controles planejados

| Controle | Comportamento planejado | Padrão para novas preferências |
| --- | --- | --- |
| Modelo | Select por ferramenta, incluindo “Padrão da ferramenta”; sem campo livre. Catálogo interno versionado e mantido com a qualificação do provedor. | Padrão da ferramenta |
| Remover coautoria de IA | Checkbox; retira da sugestão os trailers reconhecidos de coautoria de IA, sem mudar autor Git, coautores humanos ou histórico. | Marcado |
| Idioma do commit | Select Português (Brasil) / Inglês; escolhas mutuamente exclusivas. | Português |
| Adicionar identificação | Checkbox; ao marcar, escolher Branch atual ou Tarefa. Branch vem do backend; tarefa é informada pelo usuário, nunca inventada pelo modelo. | Desmarcado |
| Incluir descrição no corpo | Checkbox, reaproveitando includeDescription. | Marcado |
| Usar emojis | Checkbox, reaproveitando includeEmoji. | Desmarcado |
| Usar Conventional Commits | Checkbox para título no formato tipo/escopo; tipo deve refletir o diff, sem ticket inventado. | Desmarcado |
| Limite do título | Controle numérico limitado conforme regra existente; conta prefixos, identificação e emoji. | 72 caracteres |

Checkboxes são usados para opções booleanas; modelo, idioma e origem da identificação
usam selects. Ao escolher tarefa aparece campo de identificador. Toda essa seção tem
rótulos, ajuda curta, teclado/foco e apresentação adequada em janela estreita.
“Restaurar padrões” afeta o formulário e só persiste após Salvar. Cancelar não grava.

## Contexto técnico e compatibilidade

Mesmo Vue 3/TypeScript, Tauri 2/Rust e IPC tipado. Reutilizar AiSettings.vue,
AiInitialSetup.vue, ai_tools.rs, ai_mock.rs e armazenamento privado existente. Não
adicionar dependência, serviço, descoberta remota de modelos, execução de CLI para
popular select ou controle de credenciais. Referências canônicas de campos:
[data-model.md](data-model.md), seção “Personalização planejada”.

Hoje o modelo é string validada e o arquivo privado é v1; regras por projeto já
incluem idioma, formato, descrição, emoji e limite. O desenho deve preservar registros
v1, escolha none, dados legados e escritores existentes da primeira abertura. Não
converter modelo desconhecido silenciosamente nem perder campos de outra janela.
Uma entrada antiga ausente do catálogo aparece como “Modelo salvo indisponível”;
permanece legível até o usuário escolher outra opção. Um novo envio exige seleção
válida no catálogo atual. A lista não garante disponibilidade na assinatura, login,
preço, quota ou validação da CLI. Nenhum ID comercial novo é inventado neste plano:
entradas concretas devem ser verificadas durante manutenção/qualificação.

Persistência: ampliar o registro privado existente com versão/migração explícita,
sem gravar preferências da conta no repositório. Migração não deve ocorrer apenas
por abrir a tela. Fechar a compatibilidade com escritores antigos em T108 antes de
alterar o esquema; reutilizar a solução US4 se disponível. Se depender de uma garantia
US4 ainda não resolvida, bloquear somente a gravação afetada e manter a pendência
explícita, sem inventar CAS/revisão global ou declarar US4 concluída.

Precedência de estilo: defaults → conta → chaves permitidas de projeto confiável,
conforme docs/CONFIGURATION.md. Mostrar no assistente os valores efetivos e sua
origem quando houver regra de projeto. Provedor/modelo, remoção de coautoria de IA e
opção de identificação são controles da conta; projeto/prompt não podem impor outro
modelo, inserir referência nem desfazer a remoção pedida. Políticas globais de
segurança sempre prevalecem. Prompt do projeto é dado e não sobrepõe essas decisões.

## Preparação, autorização e saída

Resolver valores efetivos no Rust; incluir opções e referência exata na prévia, com
catálogo/revisão e vínculo interno ao permit. Conferir antes/depois da CLI e antes
da entrega: seleção, regras, preferências efetivas e, se usada, branch/ref corrente.
Alteração relevante invalida a preparação sem apagar rascunho. Não alegar detecção
A→B→A de preferências sem a revisão US4 correspondente demonstrada.

A opção de branch só envia o nome após prévia/consentimento; em HEAD destacado,
explicar ausência e pedir tarefa ou desativação. Não chamar tracker externo nem
inferir tarefa a partir do código. Identificação é aplicada uma única vez; reservar
espaço no título para prefixos existentes, referência, emoji e tipo/escopo. Se não
couber, exigir ajuste; não truncar o identificador silenciosamente.

Remoção de coautoria ocorre na resposta gerada antes da entrega/transferência. Parser
de trailers deve reconhecer somente identidades de IA explicitamente catalogadas;
preservar coautores humanos, Signed-off-by e prosa que apenas mencione IA. Não usar
regra genérica que apague todo Co-authored-by. A opção não prova origem humana do
texto e não elimina toda forma de atribuição livre desconhecida; revisão manual
continua necessária. Não reescrever commits, configurações Git ou rascunho manual.

## Fases e entregas

1. **Fundamento T108:** fechar adendo da ADR 021, DTOs, precedência, migração e limites.
2. **US4 T109–T112:** testes antes da implementação; catálogo/validação no backend e
   selects nas duas telas. Incremento mínimo independente: escolher modelo sem
   digitação, preservando configuração anterior e bloqueio de geração.
3. **US5 T113–T118:** testes antes da implementação, preferências persistentes,
   composição/limpeza, vínculo ao permit e seção visual. Nenhum histórico adicional.
4. **Validação T119 e documentação T120:** matriz offline pelos dois provedores
   falsos, desktop/IPC real na fixture aprovada, edição manual, migração, teclado,
   resposta tardia, cancelamento, regras de projeto e ausência de envio automático.

T109 e T110 são independentes; T113 e T114 também. Mesmo arquivo compartilhado exige
sequência. Marcador P não autoriza agentes, execução paralela de CLIs ou rede.
A fila não duplica checkboxes neste documento; todas as tarefas ficam em tasks.md.

## Revisão constitucional e aceite independente

Escopo incremental e arquitetura preservados; conteúdo e referência só saem após
prévia, com filtragem e limites existentes. Não há leitura ampliada de histórico,
commit automático, tracker, instalação ou acesso a credenciais. UI não fornece
caminhos/comandos/política. Relevância de armazenamento/permit é registrada no adendo
planejado da ADR 021 antes da implementação dependente, sem nova aprovação exigida
para concluir este planejamento.

Aceite: fixture Fedora permite escolher modelo pelo teclado, salvar/reabrir sem
perdas, alternar controles, visualizar valores efetivos e referência exata, gerar
pelos dois adaptadores falsos e transferir texto revisado ao formulário. Casos
negativos recusam enum/ID/campo indevido, modelo legado desconhecido para envio,
referência inválida, mudança durante geração e remoção indevida de coautor humano.
Rascunho manual e uso local funcionam com ferramenta ausente/bloqueada. Testes e
limitações constam no quickstart; nenhum resultado é afirmado por este plano.
