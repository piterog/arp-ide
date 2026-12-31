# Plano de execução · US5 / T026 · mensagens de commit com IA

**Data:** 30/12/2026 · **Branch Git real:** `003-melhorias-piloto`.
**Feature:** 009-fedora-git-ia-1-0 · [Spec US5](../spec.md) · [fila canônica](../tasks.md).
**Estado:** planejamento solicitado pelo proprietário; não é aprovação de mecanismo,
versão/provedor, chamada real ou liberação da geração. A direção das ADRs 021/035 já
foi aprovada; o mecanismo concreto e seus limites ainda precisam de prova e aceite.

## Estado corrente · 31/12/2026

G1/T081 aprovado pelo proprietário e T082 fechado. Mecanismo fs-verity, política
interna vazia, custódia/permit, DTOs e UI integrados com regressões sintéticas privadas.
As descrições de pesquisa/propostas abaixo preservam a sequência original; não são
bloqueios G1 atuais. Orçamento vigente e refinamentos estão na ADR 035.

T085 ainda exige o comando completo pela janela Tauri; helpers/schema não o substituem.
T092 permanece aberta por essa validação, mesmo com consulta/draft integrados ao mesmo
arquivo. Para resolver essa dependência de teste, o [desenho T093](fixture-desktop.md)
é apresentado para aceite antes de expor/implementar a fixture T094. Esse aceite
não conclui T085/T092 nem demonstra G2. Registros reais e G3/G4/G5 continuam pendentes.

## Resumo e recorte

Concluir T026 preservando a T025 já demonstrada com mocks: prévia exata, consentimento
por envio, diff/regras revalidados, resposta editável, cancelamento e Git sempre sob
controle do usuário. Hoje `status()` retorna validated=false e `AiTool::resolve_program`
recusa toda geração. O trabalho começa pela identidade do executável, não por remover
essa recusa ou aceitar uma string de versão.

O plano tem duas entregas dependentes: (A) pesquisa/prova local de identidade, custo,
contrato e decisão na ADR 035; (B) integração desse mecanismo e validação por provedor,
com mocks antes de qualquer chamada real e aprovação explícita antes de habilitar cada
registro de produção. Se A não comprovar a garantia necessária, B permanece bloqueada.

Não depende de US2/US3, chat ou toda a primeira abertura US4. Usa preferências existentes
AiSettings(provider, model) e mantém a comparação da escolha antes do envio. Não implementa
PreferenceSnapshot.revision, coordenação da gravação US4 ou garantia de detectar A→B→A.
Se um defeito nessa fronteira impedir a US5, registrar dependência mínima com teste e
tratar a tarefa correspondente; não declarar US4 concluída.

## Contexto técnico

**Atualização após orientação do proprietário:** investigar uma alternativa de menor
custo em RAM antes de G1; a proposta memfd não foi aceita implicitamente. T107 prepara
a prova fs-verity em imagem ext4 descartável. O harness já foi executado sem pedir
senha e parou no Polkit antes de montar; integração continua condicionada à prova e G1.

**Resultado posterior:** o proprietário executou a rodada ampliada e o relatório no
workspace confirmou 20 casos/nove medições com limpeza; T107 concluída como prova
sintética. Proposta corrente G1: fs-verity em cache privado, sem backing memfd integral,
orçamento revisado na ADR 035. T081 aguarda aceite explícito antes de T082; a rodada
ext4 não demonstrou pipeline/Btrfs/runtime de produção ou qualificação de provedores.

- **Stack:** Fedora/Linux primeiro, Rust/Tauri 2, Vue 3/TypeScript, IPC tipado existente.
  Reutilizar libc, rustix, sha2, OperationRegistry, WorkspaceRegistry e serviços atuais;
  nenhuma dependência nova é selecionada por este plano.
- **Estrutura:** ai_tools.rs para resolução/execução; ai_mock.rs para contexto/sugestão;
  ipc/mod.rs, shared/contracts/poc.ts, CommitPanel.vue e AiSettings.vue para integração.
- **Armazenamento:** preferências v1 existentes; contexto/permissões de envio em memória.
  Política de versões/artefatos aprovada pertence ao aplicativo, não a arquivo do projeto
  nem a entrada arbitrária da WebView. Qualquer artefato privado do mecanismo deve ter
  teto, dono, vida e limpeza definidos antes de implementação.
- **Limites atuais a preservar:** versão 5 s, geração 120 s; stdout e stderr têm cada
  um teto de 256 KiB (não é teto agregado); contexto diff 256 KiB, prompt 8 KiB e
  settings 16 KiB; até quatro prévias por workspace; grupo e diretório privado existentes.
  O modelo/dados e os contratos detalham as demais restrições já observadas.
- **Orçamento do novo mecanismo:** não aprovado. A fase A mede tamanhos/custos e publica
  tetos numéricos de bytes, memória, disco, duração de preparo, handles e retenção na
  ADR antes de integrá-los. Sem orçamento preenchido/aprovado, nenhuma cópia/caching
  de binário real grande é habilitada como solução de produção.
- **Testes:** Rust unit/integration e fixtures Python locais, Vitest e desktop Tauri/WebDriver.
  Chamadas reais só com roteiro concreto, contexto sintético e autorização específica;
  não instalar/atualizar CLI, mexer em credenciais ou montar filesystem do usuário.
- **Escala:** dois provedores fechados (claude/codex), modelos e flags validados no Rust.
  Uso local/manual continua disponível quando um ou ambos estiverem bloqueados.

## Revisão constitucional antes do desenho

| Princípio | Condição do plano |
| --- | --- |
| Escopo e componentes maduros | Somente US5/T026, monólito atual; sem backend/serviço novo, chat ou shell genérico. |
| Segurança e autorização | Dono/workspace/confiança, política de artefato, identidade preservada, dados como conteúdo não confiável; segredo não sai por inferência de aprovação. |
| Controle do usuário | Prévia e consentimento a cada envio; nenhuma execução de ferramenta/comando pelo modelo, edição, commit ou Push automáticos. |
| Confiabilidade | Testes de falha/identidade antes da integração; falha fechada e status honesto; prova sintética não é aceite de CLI real. |
| Recursos | Prazos existentes preservados; orçamento do mecanismo medido/aprovado antes de uso. Não inferir RSS de tamanho do arquivo. |
| Rastreabilidade | Plano não remove o bloqueio; mecanismo e ativação por provedor têm decisões separadas; regressões/limites/evidência e aceite final documentados. |

Não há exceção constitucional proposta. Os portões abaixo são requisitos de execução,
não violações liberadas. A fase A é executável em pesquisa e fixtures; integração e
ativação são condicionais. Este planejamento não afirma que a primitiva já foi escolhida.

## Fase 0 · pesquisa e decisão (entrega A)

1. Capturar estado da T025/T026, testes ignorados, fontes e limites; separar prova
   histórica de fato atual. Inventário de CLIs nesta primeira etapa usa metadados;
   executar --version/--help reais continua uma operação de ferramenta, não leitura passiva.
2. Fechar ameaça: troca de caminho/pais/symlinks, escrita in-place, mesmo número de versão
   em conteúdo diferente, atualizações legítimas, permissões, origem dos bytes, recursos
   e runtime. Não alegar resistência a um root/conta comprometidos sem prova/modelo explícito.
3. Comparar abertura por descritor, reflink+memfd selado e alternativas documentadas.
   Descritor ou chmod de arquivo do próprio usuário, isoladamente, não demonstram
   imutabilidade. fs-verity é apenas candidata; qualquer prova que ative recursos/montagem
   exige ambiente descartável, roteiro e autorização aplicável, nunca filesystem real.
4. Provar offline com executáveis sintéticos, ataques simulados e falhas determinísticas;
   medir recursos com tamanhos representativos sem rodar Codex/Claude reais ou usar login.
   Registrar casos que falham e suporte ausente, sem fallback que reduza a garantia.
5. **G1:** submeter mecanismo, origem/política de artefatos, alcance de runtime, orçamento,
   restrições de instalação e plano de limpeza na ADR 035. Sem aceite, interromper a
   implementação dependente; se nenhuma alternativa servir, manter geração bloqueada e
   apresentar decisão necessária. Não usar o planejamento para aprovar uma primitiva.

A [pesquisa](research.md) resolve a estratégia de execução e registra as alternativas
como hipóteses, não resultados novos. Os experimentos/decisão G1 são trabalho futuro
planejado explicitamente; a fase B não é apresentada como desenho físico já concluído.

## Fase 1 · modelo e contratos lógicos

[Modelo](data-model.md), [contrato](contracts/interface.md) e [validação](quickstart.md)
fixam invariantes de identidade, política e autorização para teste/revisão. São propostas
com campos conceituais, não esquemas IPC já disponíveis. Após G1, fechar nomes/representação
concretos na mesma fatia backend/IPC/UI, preservando as restrições do modelo.

A prévia textual deve continuar disponível sem ferramenta validada. A extensão proposta
prepara uma autorização opaca de geração quando houver identidade/política válidas;
ela liga contexto, dono, confiança, provedor/modelo e revisão de validação aos dados
mostrados antes do consentimento. Status encontrado/validado não autoriza envio sozinho.
O frontend nunca escolhe caminho, descritor, comando, flags ou artefato aceito.

## Fase 2 · implementação e mocks (entrega B, após G1)

1. Escrever regressões de troca/substituição, parser de versão, política, orçamento,
   cancelamento e erro de limpeza; então integrar handle de execução e política.
2. --version e geração usam a identidade preservada aprovada, com falha segura se não
   houver política válida; uma versão igual com bytes/proveniência diferentes não é
   automaticamente aceita. Não confiar em versão do status antigo ou reabrir pathname
   no instante de executar. Recursos externos à identidade precisam de política explícita.
3. Implementar autorização contextual e entregar respostas apenas ao dono/confiança
   atuais; preservar redação e verificação de índice/regras antes/depois da ferramenta.
4. Testar lifecycle real pelo IPC com ferramentas falsas, incluindo revogação/fechamento,
   preferência divergente e resposta tardia, sem commit/Push. Mocks usam apenas configuração
   interna do build de teste e o mesmo validador; nenhum bypass de produção/env/frontend.
5. Atualizar UI/contratos em conjunto: estados ausente/bloqueado/apto, revisão da prévia,
   modelo/destino/versão, mensagem útil e cancelamento, edição manual preservada.

## Fase 3 · qualificação e liberação por provedor

- **G2:** fixture de teste e pipeline offline demonstrados; definir como exercitar desktop
  pelo mesmo portão em build de teste, sem que fixture/lista arbitrária seja aceita pelo
  release. Se a separação não for demonstrável, não reativar o caso ignorado por bypass.
- **G3 por provedor:** preparar roteiro da versão/artefato exatos, flags, conteúdo sintético
  completo, destino/modelo, conta, chamadas previstas, limites/custo quando conhecido e
  limpeza. Pedir autorização de execução apenas após esse roteiro estar concreto.
- Executar no harness controlado a versão candidata pelo mesmo mecanismo e política de
  avaliação interna; a aplicação de produção continua bloqueada para ela. Confirmar
  compatibilidade, recursos, saída e controles de ferramentas/hooks/plugins e registrar
  limites. Sem garantia demonstrada suficiente, não liberar o provedor.
- **G4 por provedor:** obter aceite do registro de validação (artefato/origem, versão,
  perfil de argumentos, alcance, evidência, orçamento) antes de promover à política de
  produção. Uma aprovação não vale para outro provedor, versão ou artefato atualizado.
- Regressão final no release para versões aceitas e bloqueadas; nenhum novo envio real
  fora do roteiro autorizado. **G5:** proprietário aceita US5/T026 com limites explícitos.

## Critério independente e ordem

Em repositório descartável, preparar diff misto e segredos sintéticos, rever exatamente
conteúdo/destino/modelo/versão, confirmar geração, editar e transferir a mensagem ao
formulário sem executar commit. Mudança de bytes da CLI, política, seleção, índice/regras,
confiança ou janela deve recusar a autorização afetada; cancelamento deve coletar filhos
e impedir uso tardio. Prévia e rascunho manual continuam utilizáveis com geração bloqueada.

Incremento inicial mínimo: prova local de identidade/orçamento e decisão G1, mantendo
bloqueio. Depois integrar mocks e somente então qualificar provedores individualmente.
Não declarar US5 completa com apenas um provedor sem decisão explícita de escopo.

As tarefas ficam exclusivamente na [fila 009](../tasks.md), seção Subfila US5;
não duplicar checkboxes em outro arquivo. P permite trabalho em arquivos independentes
com dependências satisfeitas, não autoriza iniciar agentes ou rodar chamadas em paralelo.

## Estrutura e revisão pós-desenho

```text
specs/009-fedora-git-ia-1-0/us5-mensagens-commit/
  plan.md  research.md  data-model.md  quickstart.md  contracts/interface.md
src-tauri/src/services/{ai_tools.rs,ai_mock.rs}
src-tauri/src/ipc/mod.rs
src/shared/contracts/poc.ts
src/modules/{ai/CommitPanel.vue,settings/AiSettings.vue}
src-tauri/tests/{ai_mock.rs,ipc.rs}
tests/{unit/commit.spec.ts,unit/ai-settings.spec.ts,desktop/ai-stale.spec.ts}
scripts/poc/{ai-executable-pin-probe.py,ai-reflink-exec-probe.py}
```

Revisão pós-desenho: compatível com constituição para planejamento e pesquisa; sem
exceções concedidas, mecanismo ou orçamento aprovados. Não há instalação nem execução
real nesta entrega. Dependências abertas convertidas em tarefas com portões G1–G5,
e não ocultadas como implementação pronta. Branch existente preservada; o seletor do
setup do Spec Kit usa 009 e não implica troca/criação de branch Git.


## Incremento posterior · preferências de sugestão · P2 · 31/12/2026

Pedido do proprietário após revisar os prints: select para modelos, remover coautoria
de IA, idioma e identificação branch/tarefa. Incluídos controles já coerentes com as
regras existentes: descrição, emoji, Conventional Commits e limite do título.
Opções de títulos/conteúdo de commits anteriores foram retiradas por orientação
posterior do proprietário; não fazem parte da fila nem ampliam o contexto.

[Plano complementar](preferencias.md) detalha recorte, defaults, precedência,
compatibilidade, validação e ordem T108–T120 na [fila canônica](../tasks.md).
Pesquisa/modelo/contrato/quickstart deste diretório receberam o desenho correspondente.
Planejamento sem urgência; nenhuma implementação iniciada ou alteração da sequência
atual T094–T096. G1 e separação T093 aprovados continuam preservados; geração real
permanece condicionada a G3/G4. Não confundir catálogo de modelos com política que
qualifica o artefato de uma CLI.


## Fechamento offline G2 · 31/12/2026

T094–T096 implementadas/verificadas, encerrando também T085/T092. Build debug de
fixture dedicado, policy/bytes sintéticos embutidos e bloqueio de release; rota antiga
por pathname agora somente cfg(test). ai_start completo validado em duas janelas e
ambos os provedores falsos: dois testes desktop, 32 verificações; release normal
bloqueado/manual passou separadamente. Evidências em docs/evidence/012-fedora-1-0.md.

Próxima fatia: T097–T099. Rascunhos de qualificação de Claude/Codex e metadados locais
foram preparados, mas origem/runtime/dry-run e G3 específico ainda pendentes. Não
executar CLI real ou promover registro de produção. T108–T120 continuam P2 sem
implementação; disponibilidade de G2 não é uma mudança automática de prioridade.
