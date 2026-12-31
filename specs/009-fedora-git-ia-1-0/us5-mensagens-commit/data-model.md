# Modelo lógico proposto · US5 / T026

Complementa [modelo 009](../data-model.md). Campos abaixo são invariantes planejados;
não afirmar que já existem no Rust/IPC. G1 fecha a representação física e os tetos
numéricos de preparo/retenção; sem essa decisão, a integração permanece bloqueada.

## ToolPolicy

| Campo canônico | Restrição e significado |
| --- | --- |
| ToolPolicy.records | Registros aprovados pelo proprietário de provedor, versão exata, identidade/origem de artefato, alcance de runtime, perfil de argumentos e referência de evidência. Lista vazia implica nenhuma geração real permitida; mesmo texto de versão não aceita artefato diferente. Fonte interna confiável, nunca projeto/frontend. |
| ToolPolicy.revision | Identificador interno que muda quando qualquer regra aplicável muda; invalida validações e permissões dependentes. Não é uma assinatura de autenticidade por si só. |
| ToolPolicy.resourceBudget | Registro obrigatório de tetos aprovados para captura/preparo, memória, disco, handles e retenção. Valores e representação final fechados no G1 após medições. Ausência ou ultrapassagem impede uso; não adotar tamanho do arquivo como estimativa de RSS. |

## ValidatedTool

| Campo canônico | Restrição e significado |
| --- | --- |
| ValidatedTool.provider | Somente claude ou codex; none não é uma ferramenta executável. |
| ValidatedTool.version | Versão estritamente interpretada pelo parser do provedor, obtida da identidade preservada e vinculada a um registro ToolPolicy.records; formato inválido/ausente/desconhecido recusa geração. |
| ValidatedTool.executionHandle | Recurso exclusivamente Rust que preserva a identidade aprovada entre consulta e execução, incluindo o alcance de runtime escolhido no G1. Sem reabrir pathname mutável para gerar. Descartável/cancelável e limitado pelo orçamento; não serializar descritor/caminho/bytes ao frontend. |
| ValidatedTool.policyRevision | Igual à revisão da política atual antes de usar; divergência torna validação obsoleta e exige nova preparação. |

Não é suficiente o dono/permissão/string --version de um pathname. A política precisa
estabelecer a origem do artefato e a ameaça coberta; não se promete impedir alterações
em dependências/runtime que não tenham sido cobertas e aceitas no G1.

## GenerationPermit

Proposta de registro interno associado à prévia, criado somente se a geração estiver
apta. Prévia textual/manual sem permit continua possível com ferramenta bloqueada.

| Campo canônico | Restrição e significado |
| --- | --- |
| GenerationPermit.token | Token opaco não forjável pelo frontend, consumido por tentativa de envio e não utilizável para autorizar outro contexto. Pode estar ausente na prévia; isso impede envio, não edição manual. |
| GenerationPermit.ownerBinding | Janela, workspace e geração de confiança emitidos pelo backend; todos devem continuar válidos. Revogação/fechamento invalidam recursos e resultados dependentes. |
| GenerationPermit.contextBinding | ContextId, digest do diff filtrado, política/regras e prévia exata mostrada. Revalidar antes de iniciar a ferramenta e antes de entregar sugestão; divergência invalida o permit sem apagar rascunho. |
| GenerationPermit.toolBinding | Identidade ValidatedTool e revisão ToolPolicy correspondentes à versão/metadados exibidos. Não substituir por outra ferramenta candidata depois do consentimento. |
| GenerationPermit.selection | Provedor e modelo efetivos apresentados; modelo preserva validação atual de até 64 bytes, vazio permitido, ou primeiro caractere alfanumérico e demais [A-Za-z0-9._:-]. Comparar com preferências atuais antes do envio. Não promete detectar A→B→A de preferências, objeto separado da US4. |
| GenerationPermit.lifetime | Vida finita e quantidade limitada, fechadas em G1 com orçamento de retenção. Descarte de prévia, cancelamento, revogação, fechamento e mudança de política liberam os recursos ainda retidos pelo registro. O consumo invalida o token e transfere o recurso à operação na mesma transição lógica; a operação o conserva até encerramento/coleta ou falha explícita de cleanup. Não iniciar polling/serviço permanente para manter permits. |

Transições: prévia manual → preparação apta → consentimento/consumo → gerando → pronta
ou falha/cancelada/obsoleta. Consumo não fecha o handle que a geração ainda usará nem permite reabri-lo por caminho.
A custódia passa registro → operação → descarte após coleta.
A liberação de recursos deve ser idempotente, inclusive
na falha de status, inicialização ou entrega; falha de coleta permanece erro explícito.

## ToolStatus

| Campo canônico | Restrição e significado |
| --- | --- |
| ToolStatus.available | Executável encontrado pelos nomes fixos, sem equivaler a login ou segurança. |
| ToolStatus.version | Texto de apresentação opcional, limitado e sem controles conforme comportamento atual; exibição não substitui ValidatedTool.version estrita. |
| ToolStatus.validated | true somente com política/identidade compatíveis e válidas para uso; hoje é sempre false. Não é consentimento para envio nem permissão reutilizável. |
| ToolStatus.blockedReason | Proposta de motivo redigido/limitado para ausência, identidade/versão/política não aceitas, suporte ou orçamento; não revela segredos, caminhos sensíveis ou instrução de bypass. Esquema exato fechado após G1 junto ao contrato IPC. |

## Contexto e resultado já existentes

ContextPreview.id/diffDigest/files/text/prompt/promptTrusted/state, Suggestion e
Operation continuam nos contratos atuais. Este plano não renomeia esses campos;
propõe anexar metadados de geração e um permit opcional, conforme [contrato](contracts/interface.md).
Não implementar PreferenceSnapshot da US4 por consequência dessa extensão.

Limites existentes: diff 256 KiB, settings 16 KiB, prompt 8 KiB, até quatro prévias por
workspace; consulta 5 s e geração 120 s; stdout/stderr 256 KiB cada; resumo 200 caracteres
e corpo 8192 bytes no parser da CLI. Preservar também os limites de serialização e
redação existentes, sem aumentar para acomodar resposta inválida. Novos tetos de
preparo precisam ser aprovados em ToolPolicy.resourceBudget antes da implementação.


## Histórico da proposta numérica T080 · memfd não aceito

Resultados sintéticos e orçamento candidato estão na seção “Proposta concreta para
G1” da [ADR 035](../../../docs/decisions/035-versoes-ferramentas-ia.md): imagem/backing
agregado até 384 MiB, uma imagem por processo, buffers até 4 MiB, snapshot temporário
até 384 MiB lógicos, três FDs de captura e um preservado, preparo até 5 s e retenção
ociosa até 60 s. Consulta 5 s e geração 120 s preservam seus limites existentes.

ToolPolicy.resourceBudget continua sem valores aprovados em produção. A proposta
cobre captura/preservação, não afirma teto de memória total da CLI ou quota física
exclusiva do filesystem. A fonte de verdade para a decisão e os detalhes é a ADR;
T081 precisa registrar aceite ou ressalvas antes de fechar a representação em T082.

## Proposta corrente após T107 · fs-verity em disco · pendente de G1

O mecanismo físico candidato agora é arquivo privado protegido por fs-verity,
preservado por descritor. A [proposta G1 revisada da ADR 035](../../../docs/decisions/035-versoes-ferramentas-ia.md)
é a fonte de verdade: até 384 MiB de dados agregados, um artefato por processo, até
4 MiB de buffers sem imagem memfd integral, admissão de até 400 MiB contabilizados
em st_blocks onde disponível, três FDs na aquisição e um preservado, preparo de 5 s,
retenção ociosa de 60 s, consulta de 5 s e geração de 120 s. Sem promessa de quota
física global ou teto da memória total de cache/CLI. Coleta e cancelamento exigem provas.

ToolPolicy.resourceBudget ainda não aprovado. O registro precisa vincular algoritmo,
parâmetros verity, tamanho e digest a origem/artefato/runtime qualificados antes de
qualquer --version de produção; lista de registros continua vazia até G4. A identidade
preservada será comparada à política, não deduzida do conteúdo copiado ou da versão.
Isso propõe a direção de T082, sem fechá-la ou alterar o contrato IPC nesta entrega.

## Fechamento T082 · após G1 aprovado

O proprietário aprovou mecanismo/orçamento/alcance em 30/12/2026. Representação
concreta do review, token obrigatório e motivos tipados está em
[contracts/interface.md](contracts/interface.md), seção T082. Os campos lógicos acima
serão preservados: UUID opaco para permit, Instant para prazo, arquivo RO fs-verity
não serializável com custódia única, revisão de política interna e registros vazios
até G4. A versão/parâmetros/digest aceitos pertencem ao registro, não à entrada IPC.
O modelo não é uma implementação concluída nem uma aprovação de versões instaladas.

## Representação integrada · 31/12/2026

`ToolPolicy`/`CaptureBudget`/`ToolRecord` estão em `ai_tools/validation.rs`, com revisão,
origem, runtime/perfil, referência de evidência, fingerprint e tetos imutáveis no app.
`PreparedTool` mantém custódia ociosa e timer cancelável de uma execução; o consumo
entrega `ValidatedTool` ativo até coleta. O arquivo anônimo fs-verity não tem pathname
de origem armazenado nem nome de cache removível por uma corrida de diretórios.

`Entry` liga dono/workspace/geração de confiança e digests a `GenerationPermit`;
`ConsumedGeneration` sela essa transferência e exige confirmação de seleção antes de
uma única geração. Modelo/provedor/revisão e metadados vêm do recurso validado, não
do projeto. Expiração liberta o arquivo mesmo sem nova chamada do frontend. Timer
é interrompido/juntado no descarte/consumo, sem acumular threads.

Os DTOs concretos T082 estão integrados em Rust/TypeScript. O release normal continua
sem registros reais e não inclui injeções unitárias. Testes do comando completo e
desktop ainda dependem da separação T093; sem declarar G2 ou qualificação G3/G4.


## Personalização planejada · P2 · T108–T120 · 31/12/2026

Entidades abaixo são propostas do [plano complementar](preferencias.md), ainda não
implementadas. Não mudam o contrato atual por existir este documento. Sem campos de
histórico: as opções de commits anteriores foram retiradas pelo proprietário.

| Campo canônico | Restrição planejada |
| --- | --- |
| ModelCatalog.provider | claude ou codex; catálogo do backend por ferramenta. none não oferece modelos de execução. |
| ModelCatalog.revision | String opaca interna não vazia que muda ao mudar IDs/opções; ligada à seleção preparada. Não é revisão global de preferências US4. |
| ModelCatalog.entries | Até 64 ModelEntry, IDs únicos; inclui exatamente uma entrada id vazio com rótulo “Padrão da ferramenta”. Fonte interna versionada, não projeto/WebView/ambiente. |
| ModelEntry.id | Vazio ou até 64 bytes ASCII, primeiro alfanumérico, restantes [A-Za-z0-9._:-], como validação atual. ID do provedor; não flag/comando. |
| ModelEntry.label | 1..80 caracteres, sem controles; apresentação não promete quota, preço, login ou suporte do artefato. |
| AiSettings.model | No incremento, nova seleção/salvamento e nova geração exigem associação ao catálogo atual do provider; valor legado ausente é preservado na leitura e exibido indisponível até escolha explícita. Aplicação dessa regra está planejada, não ativa hoje. |
| CommitSuggestionPreferences.removeAiCoauthor | Boolean, default true; conta, sem override por projeto; só trailers de identidades de IA reconhecidas no resultado gerado, preservando autoria humana. |
| CommitSuggestionPreferences.language | pt-BR ou en, default pt-BR; estilo pode receber override permitido de projeto confiável e origem deve ficar visível. |
| CommitSuggestionPreferences.includeDescription | Boolean, default true; corresponde à regra existente de corpo. |
| CommitSuggestionPreferences.includeEmoji | Boolean, default false; corresponde à regra existente, contado no limite do título. |
| CommitSuggestionPreferences.conventionalCommits | Boolean, default false; opção explícita de tipo/escopo, conciliada com regra format existente sem apagar template legado. Incompatibilidade é exibida e exige decisão no formulário. |
| CommitSuggestionPreferences.maxSubjectLength | Inteiro 16..120, default 72, em caracteres do título final; reservar prefixo/emoji/referência/tipo antes de resumir. Não truncar referência para caber. |
| CommitSuggestionPreferences.referenceSource | none, branch ou task; default none. Checkbox desmarcado equivale a none; os outros dois valores são exclusivos e controlados pela conta. |
| CommitSuggestionPreferences.taskId | Vazio quando source não é task; quando task, 1..64 bytes ASCII [A-Za-z0-9][A-Za-z0-9._:-]*. Sem URL, comando ou consulta externa. |
| EffectiveCommitPreferences.values | Valores tipados resultantes de defaults → conta → chaves de estilo permitidas de projeto confiável; regras globais/coautoria/modelo/referência não recebem override do projeto. |
| EffectiveCommitPreferences.provenance | Para cada valor efetivo, default, account ou project; sem caminho de armazenamento privado. |
| CommitReference.value | Ausente quando none; taskId validado ou nome da branch atual capturado no Rust, UTF-8 até 255 bytes sem controles. Branch indisponível/HEAD destacado com opção branch bloqueia preparação e orienta trocar a escolha. |
| GenerationPermit.presentationBinding | Vínculo interno adicional a valores efetivos, catálogo/revisão, fonte/valor de referência e, se branch usada, identidade de HEAD/ref. Revalidado antes/depois da CLI e na entrega; divergência exige nova prévia, sem apagar rascunho. Sem afirmar detecção de ABA de preferências. |

Guardar somente preferências tipadas no registro privado versionado; migração de v1,
compatibilidade com escritores e resultado incerto devem ser fechados em T108. Limite
de configuração privada permanece 16 KiB. Não persistir contexto/branch capturada,
respostas, tokens de permit ou credenciais como novas preferências. Defaults novos
não sobrescrevem escolhas legadas: ausência usa regra aplicável, erro permanece erro.
