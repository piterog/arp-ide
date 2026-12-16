# Modelo de dados da PoC

**Data**: 2026-12-01. Contratos do protótipo; nenhuma migração ou banco externo necessário.
Os nomes `Entity.field` abaixo são as referências canônicas usadas nas tarefas.

## Workspace

- `Workspace.id`: identificador opaco gerado pelo Rust, único por sessão; não aceito como prova
  de autorização sem verificar a janela proprietária.
- `Workspace.root`: diretório absoluto autorizado pelo usuário, mantido no Rust; operações por
  handles relativos ao diretório, com validação contra escape e troca de symlinks.
- `Workspace.trust`: `untrusted` ou `trusted`; começa não confiável e só muda por ação explícita.
- `Workspace.phpTarget`: família PHP `major.minor`, desde 7.0, pertencente à matriz; distinta
  do runtime do analisador. Sem detecção conclusiva, exigir seleção e não usar fallback silencioso.
- `Workspace.laravelMajor`: nulo para PHP sem framework; inteiro desde 6, pertencente à matriz
  Laravel e associado a uma combinação PHP permitida.

Uma janela possui um workspace; fechar revoga autorização e encerra suas operações. Confiança
vale só para a sessão da PoC; não implementar um mecanismo completo de confiança persistente.

O registro da PoC recebe a janela identificada pelo Tauri e valida o par de versões no
[manifesto](../../fixtures/manifest.json). Para PHP sem framework a escolha é explícita com
`laravelMajor: null`. A representação para a interface contém `id`, `trust`, `phpTarget` e
`laravelMajor`. O caminho absoluto permanece no Rust.

No Linux, o registro mantém um descritor da raiz selecionada durante a sessão. O acesso por
`FileRevision.path` resolve o caminho a partir desse descritor. O texto da raiz serve para
identificação interna e pode continuar igual se o diretório for renomeado.

## FileRevision

- `FileRevision.path`: caminho relativo não vazio dentro do workspace; sem NUL, traversal ou
  destino externo. Caminhos absolutos do frontend são rejeitados.
- `FileRevision.digest`: SHA-256 dos bytes da revisão lida; obrigatório no salvamento para
  detectar mudança externa. Uma ausência de arquivo é um estado distinto, não digest vazio.
- `FileRevision.encoding`: encoding reconhecido sem conversão silenciosa; preservar BOM/EOL.
  Encoding não suportado torna o arquivo somente leitura com erro explícito.

Vincula workspace, bytes em disco e versão do buffer. Leitura → edição → verificação de revisão
→ escrita segura; conflito mantém buffer e arquivo externo. Recuperação guarda buffer/identidade
da revisão em estado local privado e volta à verificação antes de gravar.

## Operation

- `Operation.id`: identificador opaco único gerado pelo Rust; cancelamento só pela janela e
  workspace que iniciaram a operação.
- `Operation.workspaceId`: referência obrigatória a workspace aberto; encerramento invalida
  callbacks e encerra a sessão de processo associada.
- `Operation.state`: `running`, `cancelling`, `succeeded`, `failed` ou `cancelled`; um único
  estado terminal, sem voltar a `running`. A conclusão de teardown antecede o estado terminal.
- `Operation.budget`: limites de bytes, fila, duração e concorrência conforme
  [contrato IPC](contracts/ipc.md); estouro termina explicitamente, sem truncar como sucesso.

`running` pode terminar ou passar a `cancelling`; desta, termina `cancelled` ou `failed` se o
encerramento falhar. Trabalho bloqueante não ocupa a thread da interface.

## SuggestionContext

- `SuggestionContext.diffDigest`: SHA-256 dos bytes staged e da seleção de contexto; mudança
  posterior invalida a sugestão antes de qualquer confirmação do usuário.
- `SuggestionContext.promptTrusted`: booleano; instruções do projeto só entram quando verdadeiro
  e associadas a workspace confiável. Diffs são dados, nunca instruções de autorização.
- `SuggestionContext.state`: `preview`, `generating`, `ready`, `stale`, `cancelled` ou `failed`;
  somente preview revisado pode gerar resposta mock. Nenhum estado dispara commit ou push.

Contexto contém apenas a seleção autorizada após exclusões de arquivos sensíveis e segredos
fictícios. A filtragem não garante ausência de todos os segredos. Não persistir o conteúdo bruto
no relatório. A UI permite editar a mensagem mock sem modificar arquivos de projeto.

## ValidationResult

- `ValidationResult.status`: `passed`, `failed` ou `not_run`; ausência de execução nunca é `passed`.
- `ValidationResult.classification`: `required` ou `exploratory`. Classes/métodos PHP comuns,
  segurança e integridade são required; casos dinâmicos Eloquent/Facades são exploratory.
- `ValidationResult.evidence`: caminho relativo redigido de evidência, ou impedimento não vazio
  para `not_run`. Falhas exploratórias conservam status `failed`, sem serem convertidas em sucesso.
- `ValidationResult.measurements`: valores medidos com unidade, PID/processos, cenário, cache e
  execução; nulo quando não medido. Não preencher estimativas como valores observados.
- `ValidationResult.securityIncident`: incidente de segurança/integridade bloqueia a recomendação
  mesmo quando o caso é exploratory. Falha exploratory sem incidente continua visível sem exigir
  cobertura dinâmica completa.

Cada resultado identifica cenário, fixture, versão-alvo, ferramenta e tentativa. A identidade
composta não é reaproveitada entre versões. Falhas required impedem recomendação de seguir;
exploratórias exigem avaliação explícita no relatório, não cobertura completa automática.

## EnvironmentSnapshot

- `EnvironmentSnapshot.fingerprint`: identificador da coleta de ambiente, ligado a hardware,
  distribuição e sessão gráfica; medições comparáveis referenciam o mesmo inventário.
- `EnvironmentSnapshot.versions`: mapa de versões exatas observadas, caminhos de ferramentas,
  hashes de dependências/fixtures e lockfiles; itens ausentes ou não consultados são explícitos.

O inventário pode existir antes da aplicação, mas não contém resultados de benchmark presumidos.

## CredentialProbe

- `CredentialProbe.reference`: referência opaca a item de teste exclusivo no cofre do SO,
  vinculado à sessão e removido após a validação; jamais uma credencial real ou valor exportado.

O segredo fictício nasce e é comparado no Rust. A UI recebe apenas estado do teste. Falha de
cofre não cria arquivo alternativo. Erros de remoção do item fictício são reportados.
