# Modelo de domínio proposto · 009

- **Workspace:** identidade autorizada e geração de confiança, ambas vinculadas à janela; revogação invalida trabalho dependente.
- **GitView:** identidade de repositório, HEAD, índice e disco observados; informação incompleta ou antiga deve ser marcada e não autoriza mutação.
- **Selection:** alvo e linhas/trechos identificados pelo backend, ligados a uma GitView; qualquer alteração relevante invalida a seleção.
- **Confirmation:** operação, alvos e estado observado; confirmação explícita e de uso único, invalidada por mudança de estado ou confiança.
- **Stash:** identificador emitido pelo backend, dados de apresentação e estado revalidado; não aceitar referência arbitrária da interface.
- **Provider:** ferramenta dentre Codex, Claude Code ou nenhuma, modelo opcional e estado de disponibilidade; sem credenciais na configuração do projeto.
- **PreferenceSnapshot:** `settings` é uma escolha `Provider` ou ausência inicial; `revision` é opaca e fornecida pelo backend, distinta para cada alteração efetiva, inclusive retorno A→B→A. Sua representação, ausência e migração v1 permanecem em definição; uma falha de leitura não equivale a ausência.
- **Conversation:** janela/workspace e mensagens em memória por padrão; a prévia identifica as mensagens efetivamente incluídas.
- **ContextPreview:** destino, ferramenta/modelo, pergunta e conteúdo exato selecionado, política de exclusão, identidade do workspace e versão observada; mudança relevante invalida autorização.
- **Operation:** dono, estado, cancelamento, prazo e limites definidos por contrato específico; falhas e sucesso parcial são explícitos.

Os nomes definem propriedades sem impor um esquema IPC final; contratos, limites numéricos e formatos serão fechados em ADRs e testes antes da implementação.

## Seleção parcial: representação interna provisória

O núcleo em memória associa um plano a janela, workspace, geração de confiança e uma visão contendo identidades da raiz e do diretório Git, identidade e caminho do arquivo, modo Git, commit e referência de HEAD, digests do índice e arquivo, política e escopo. Cada alteração e cada prévia preparada tem ID opaco; uma confirmação consome uma única prévia. O serviço captura revisões reais para candidatos internos em fixtures e as recaptura antes da prévia; a política de atributos permanece não verificada, a revalidação completa antes de escrever e a ligação ao IPC não foram implementadas. Os limites provisórios e as recusas constam na ADR 030.


## Visão observada de stage/unstage · ADR 046

`ObservedView` guarda token opaco, janela, workspace, geração de confiança, expiração,
fingerprint e conjunto de caminhos da visão. Uma nova captura substitui a anterior.
O token é consumido pela tentativa de mutação e limpo no fechamento do workspace;
status sem captura válida retorna diagnóstico sem token. O fingerprint cobre raiz,
HEAD simbólico/OID, índice semântico e conteúdo/modo/identidade das entradas de status.
Limites concretos e corridas não eliminadas constam na ADR 046 aprovada.


## Detalhamento proposto US5/T026

O [modelo lógico US5](us5-mensagens-commit/data-model.md) especifica ToolPolicy,
ValidatedTool, GenerationPermit e distinção de status, com origem, identidade e
consentimento vinculados. São entidades propostas para fechamento após a decisão G1,
não campos já existentes no IPC. Não implementa PreferenceSnapshot da US4; o desenho
físico e o orçamento de novos recursos precisam da prova/aceite previstos no plano.


## Personalização posterior de sugestões · P2

[Campos canônicos](us5-mensagens-commit/data-model.md)
de ModelCatalog, ModelEntry, AiSettings.model, CommitSuggestionPreferences,
EffectiveCommitPreferences, CommitReference e GenerationPermit.presentationBinding.
Esse desenho ainda não está implementado. Não acrescenta entidades de histórico.
