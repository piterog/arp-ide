# Contrato de execução proposto · US5 / T026

Conferido com ai_start, AiRequest, ContextPreview, AiToolsStatus e CommitPanel atuais.
Este documento não implementa endpoints nem declara o esquema abaixo aprovado. A
representação concreta será fechada após G1 na ADR 035 e integrada numa mesma fatia.
Campos e restrições canônicos: [data-model.md](../data-model.md).

## Contrato existente que permanece

- Prévia e geração usam ai_start e canal AiEvent com operationId. Preview é local;
  Generate hoje recebe contextId/provider/model. O resolvedor de produção recusa gerar.
- ContextPreview contém diff/prompt filtrados e estado; Suggestion identifica contexto
  e digest e contém título/corpo/resumo/uso. Status expõe available/version/validated.
- A UI prepara a prévia, pede consentimento, permite edição e transfere texto ao
  formulário Git. Ela não pode iniciar commit/Push nem enviar contexto em background.
- Provider/model da preferência são relidos antes do envio. O estado atual não recebe
  PreferenceSnapshot.revision e não demonstra detecção de A→B→A.

## Extensão lógica para revisão G1

| Fluxo | Proposta e aceitação observável |
| --- | --- |
| Status | Mantém distinção encontrado/versão exibida/validado. Explica bloqueio sem executar geração ou instalar algo. Consulta de versão precisa de prazo e cancelamento; readiness nunca autoriza envio. Motivo pode ser agregado aos campos atuais, segundo esquema aprovado. |
| Preparar prévia | Mantém prévia local mesmo sem ferramenta validada. Quando apto, anexa token opcional de GenerationPermit e metadados redigidos de provedor/modelo/destino/versão/revisão mostrados antes de consentir; handle e identidade interna não são enviados. |
| Confirmar geração | UI devolve o token opaco associado ao contexto e confirma os campos efetivos mostrados. Backend valida dono, workspace, confiança, contexto, seleção, ferramenta e revisão da política, consome a tentativa, transfere a custódia do recurso para Operation e inicia apenas a identidade preservada. Campos finais/compatibilidade precisam de decisão; não aceitar cliente legado sem autorização suficiente por fallback. |
| Validação de CLI | Consulta e execução vinculadas ao handle aprovado. Artefato diferente com versão igual ou política alterada exige recusa/nova qualificação; ausência de suporte/orçamento não libera execução por pathname. |
| Entregar sugestão | Revalida confiança e contexto/índice/regras e a autorização aplicável antes de entregar. Evento de outra operação/contexto/janela, resposta tardia ou obsoleta não torna sugestão utilizável; rascunho manual continua. |
| Cancelar/descartar | OperationRegistry, descarte de prévia, revogação e fechamento encerram/coletam grupo e liberam recursos conforme orçamento. Falha de coleta não é declarada sucesso. Nenhuma nova operação de rede para testar cancelamento. |

O token é autorizado somente pelo clique que consente no conteúdo e metadados da
prévia; status consultado anteriormente não substitui esse vínculo. A solução de
identidade não pode abrir janela entre autorizar, trocar fonte e iniciar outro código.
A qualificação deve cobrir o runtime ou delimitar explicitamente a garantia e recusar
instalações fora dela. Nenhum pathname, flags, política aceita ou programa arbitrário
entra pelo frontend ou configuração do projeto.

## Erros e estados

Usar AppError já existente e mensagens redigidas; ErrorCode atual não tem TIMEOUT.
Prazo da CLI hoje é ToolFailed com mensagem específica. Não copiar códigos do contrato
Git nem acrescentar código público sem contrato e testes correspondentes.

| Condição | Tratamento proposto compatível com os códigos atuais |
| --- | --- |
| Provedor none/modelo inválido | INVALID_INPUT; sem início de geração. |
| Executável ausente | TOOL_MISSING; orientação local, sem instalar/fazer login automaticamente. |
| Versão/identidade/política não qualificadas, suporte incompatível ou falha da CLI | TOOL_FAILED com motivo útil; envio bloqueado. |
| Token/contexto/seleção/política divergentes | CONFLICT, exigindo nova prévia/autorização. |
| Janela/workspace incorretos ou confiança revogada | UNAUTHORIZED/UNTRUSTED ou cancelamento conforme o ponto do fluxo; nunca sucesso utilizável depois da revogação. |
| Cancelamento/prazo/saída ou recurso excedidos | CANCELLED, TOOL_FAILED com diagnóstico de prazo ou LIMIT_EXCEEDED conforme contrato existente; sem manter filhos/recurso como se concluído. |
| Falha de coleta | CLEANUP_FAILED quando aplicável ao registro; preservar falha, não prometer cancelamento completo. |

Não registrar prompt/diff completo, credenciais, chaves ou dumps de ambiente na evidência.
Conteúdo sintético da prova real deve estar previamente explicitado; resultados são dados
não confiáveis, inclusive mensagens de servidor/ferramenta e instruções dentro do diff.

## Testabilidade sem bypass

Matriz offline precisa testar mesmas verificações de identidade/versão/policy/permit
para ambos os provedores com artefatos sintéticos. Injeção de fixture somente em build
ou harness de teste não distribuído, com registros sintéticos próprios; não pode haver
flag de ambiente, parâmetro IPC, arquivo de projeto ou allowlist editável que habilite
ferramenta arbitrária no release. O caso desktop ignorado pode ser reativado após o aceite da separação de fixture
em T093, como parte dos testes que demonstram G2 em T094–T096; não antes dessa decisão.

A avaliação autorizada de um candidato real usa o mesmo código de vinculação e coleta
em harness específico, sem marcar o registro como aprovado em produção. Após evidência
e aceite G4, a política do release pode receber somente o registro aprovado. Esse
caminho rompe a dependência circular “habilitar para testar”, sem criar bypass no app.

## Critérios de falha fechada

Zero prompt enviado sem permit/consentimento válido; zero início de geração se não
houver registro e identidade aprovados; zero sucesso utilizável após estado obsoleto;
coleta/limpeza ou falha explícita. Qualquer garantia não demonstrada mantém a combinação
bloqueada. Registro de validação documenta ambiente e limites, sem alegar segurança
universal ou herdar automaticamente o aceite de outra versão/provedor.

## Representação fechada na T082 após aceite G1

G1 aprovado pelo proprietário em 30/12/2026. Esquema de implementação abaixo, ainda
não implica endpoints disponíveis ou política de provedores aprovada:

```typescript
type ToolBlockedReason = 'missing' | 'notValidated' | 'notPrepared' |
  'unsupported' | 'resourceLimit' | 'busy' | 'preparationFailed'
interface GenerationReview {
  readonly permitId: string // UUID opaco; não autoriza sozinho
  readonly provider: 'claude' | 'codex'
  readonly model: string
  readonly destination: 'Anthropic' | 'OpenAI' // constante do backend
  readonly version: string
  readonly policyRevision: string
  readonly expiresInMs: number // informativo; autoridade usa Instant no Rust
}
// Acrescentar a ContextPreview: generation: GenerationReview | null;
// blockedReason: ToolBlockedReason | null.
// Acrescentar a ToolStatus: blockedReason: ToolBlockedReason | null.
type Generate = { type: 'generate'; contextId: string; permitId: string;
  provider: 'claude' | 'codex'; model: string }
```

`permitId` é obrigatório no Generate e desconhecidos são recusados. Cliente legado
sem token não ganha fallback. Preview continua `{type:'preview'}`; preferências vêm
do backend, nunca do projeto. Texto manual permanece disponível quando a preparação
retorna sem generation. Motivo tipado é separado de AppError/mensagem útil.

Status é leitura local de descoberta/política: não executa candidato sem identidade
aprovada e não captura artefato para cada consulta. `validated=false/notPrepared` pode
coexistir com ferramenta encontrada. Aptidão para o clique depende do review atual,
não de um status anterior. Destino/modelo/versão mostrados vêm do review preparado.

Registro interno do permit armazena UUID, dono/workspace/geração de confiança,
contextId/digests de contexto e regras, seleção, revisão de política, Instant de
expiração e ValidatedTool não serializável. Só há um artefato global; prévias manuais
mantêm limite quatro/workspace. Depois de verificar dono, consumir a tentativa antes
de conferir seleção/contexto atual; outro dono não pode consumir o recurso. Token
consumido/ausente/expirado ou divergência exige nova preparação (CONFLICT).
O handle é movido ao consumo e permanece na operação até coleta, inclusive em erro.

ValidatedTool preserva arquivo RO fs-verity e registro de política, não caminho de
origem. ToolPolicy é interna, versionada e vazia no release até G4. Confirmar algoritmo,
bloco/salt/tamanho/digest e origem/runtime antes de --version; parser fechado por
provedor confirma versão exata. Fonte concorrente só produz candidato elegível se
identidade final corresponder ao registro aprovado. Cache privado fora do workspace,
aquisição limitada em worker interno, falha fechada se sem suporte, sem fallback.

Revalidar contexto, confiança, revisão e seleção antes e depois de executar; não
aceitar resposta depois de descarte/fechamento/revogação. Não implementar revisão de
preferência US4 nem prometer detecção A→B→A. Não serializar hash, FD, caminho ou bytes
internos. Limites numéricos e falha de coleta seguem a proposta G1 aceita da ADR 035.


## Extensão planejada · modelos e preferências · P2/T108–T120

Contrato de produto em [preferencias.md](../preferencias.md), campos canônicos em
[data-model.md](../data-model.md), seção Personalização planejada. Sem endpoints
novos já disponíveis nem alteração do release por esta descrição.

- Preferências consultam catálogo tipado por provider junto da leitura de estado;
  catálogo interno, sem executar CLI, descobrir login ou buscar rede. Seleção de
  modelo é select, incluindo padrão; modelo legado ausente aparece indisponível e
  exige escolha explícita para novo salvamento/envio. Nenhum campo livre alternativo.
- Leitura/gravação existente recebe DTO tipado de CommitSuggestionPreferences, com
  validação Rust, versão/migração/compatibilidade definidas antes em T108. Nenhum
  caminho, comando, identidade de ferramenta ou política vindo da WebView.
- Primeira abertura e preferências usam a mesma seleção de modelo. Controles de
  personalização ficam em seção “Sugestões de commit” das preferências; não inserir
  esse formulário inteiro na primeira abertura.
- Ao preparar, Rust resolve EffectiveCommitPreferences e CommitReference. Prévia
  apresenta valores efetivos, origem por projeto quando aplicável e referência
  exata que será enviada. Geração continua levando token/modelo/provider, sem aceitar
  corpo arbitrário de opções/referência para substituir o que foi preparado.
- GenerationPermit.presentationBinding integra essas verificações. Alteração de
  preferência efetiva/catálogo/regras/referência ou branch usada invalida prévia e
  resultado tardio. Nenhum retorno ao pathname antigo ou afrouxamento da ADR 035.
- Resposta aplica estilo/limite e remoção de trailers reconhecidos no backend;
  coautores humanos preservados. Texto manual não é reescrito por mudar checkbox.
  Usar no commit apenas transfere texto; nada faz commit/Push automaticamente.
- Ações de salvar/cancelar/restaurar, foco/teclado e mensagens de incompatibilidade
  devem ser testadas. Salvar preferências não prepara/gera/envia conteúdo. Rascunho
  manual permanece disponível mesmo com catálogo/ferramenta indisponível.

Defaults, limites e enums não se duplicam aqui: fonte canônica no modelo. Mudanças
relevantes usam AppError existente; erro de armazenamento não vira “padrão salvo”.
