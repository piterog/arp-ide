# Pesquisa de planejamento · US5 / T026

**Data:** 30/12/2026. Leitura de código/ADRs/evidências e documentação primária;
sem nova prova, chamada de IA, --version de CLI real, alteração de credenciais ou instalação.
Duas pesquisas delegadas, somente leitura, foram confrontadas com os trechos locais.

## Decisões de organização

**Decisão:** detalhar T026 na spec 009 e conservar T025 e o aceite US1.
**Motivo:** US5 é a nova prioridade explícita; sua dependência imediata é a identidade
exigida pela ADR 035. **Alternativas:** esperar toda US4 ou criar outra spec com objetivos
duplicados; nenhuma é necessária para usar as preferências atuais.

**Decisão:** entregar primeiro prova e orçamento; só depois mecanismo e qualificação.
**Motivo:** nenhuma primitiva de identidade está aceita para as CLIs reais; planejamento
não é autorização de integração. **Alternativas:** liberar por string --version ou aviso,
contrariando o portão; copiar centenas de MB sem custo/prova; ambas rejeitadas como atalho.

**Decisão:** política de produção por registro aprovado de provedor/versão/artefato e
perfil de execução, com autorização contextual opaca e sem lista controlada pelo projeto.
**Motivo:** status validado não pode virar permissão de envio reutilizável nem aprovar
binário diferente com a mesma versão. **Alternativas:** aceitar qualquer executável que
imprima a versão candidata ou receber caminho/flags da interface; rejeitadas.
Esta é proposta lógica para a ADR 035, sem escolher armazenamento/primitiva definitivos.

## Fatos locais conferidos

- ai_tools.rs: status sempre validated=false; resolve_program recusa toda geração;
  locate usa metadados seguindo links e devolve PathBuf; a consulta atual reabre caminho.
  A consulta tem 5 s, mas usa cancelamento local sempre falso; a execução tem 120 s,
  grupo e limite de 256 KiB por stream. Não há política aceita de identidades/versões.
- AiTool contém provider/program/model e draft inicia pelo caminho. Versão é hoje
  texto de primeira linha limitado a 80 caracteres, não parser/prova por provedor.
- ContextPreview implementado não contém versão/identidade da CLI. Generate leva
  contextId/provider/model; o IPC relê e compara a escolha. O modelo conceitual 009
  não deve ser confundido com campos já implementados.
- T025 cobre consentimento, segredos, índice/regras, redação e revogação/cancelamento
  com mocks do serviço. A prova de revogação durante geração não chama o fluxo IPC completo.
- ai-stale.spec.ts mantém um caso incondicionalmente ignorado por falta de fixture
  validada; a chamada real Rust é ignorada e hoje alcança o resolvedor bloqueado.
- Preferências atuais existem; revisão opaca/coordenação US4 e detecção A→B→A não.

Fontes locais: [ai_tools.rs](../../../src-tauri/src/services/ai_tools.rs),
[ai_mock.rs](../../../src-tauri/src/services/ai_mock.rs),
[IPC](../../../src-tauri/src/ipc/mod.rs), [testes](../../../src-tauri/tests/ai_mock.rs),
[ADR 035](../../../docs/decisions/035-versoes-ferramentas-ia.md),
[evidência 012](../../../docs/evidence/012-fedora-1-0.md).

## Alternativas e perguntas convertidas em trabalho da entrega A

| Candidata | O que já existe | O que falta provar/decidir |
| --- | --- | --- |
| Descritor, metadados e permissões | Pesquisa/código atual e probe de reflink somente leitura. | Mudança de caminho não equivale a impedir escrita no inode; chmod por dono não fixa bytes. Como recusar escrita/substituição e quais ameaças cabem no contrato. |
| Reflink anônimo + memfd selado | Probe sintético passou no Btrfs e reflink falhou no tmpfs; evidência histórica. | Captura coerente/origem segura, mesmos bytes, formato real/runtime, flags de execução, custo, limites e coleta. Script pequeno não qualifica CLI real grande. |
| Clone privado com fs-verity + descritor | Hipótese documental, não ativada ou medida no ambiente. | Prova em filesystem descartável, sem mudar compatibilidade do filesystem real; origem, caminhos, runtime, custo e condições de suporte/recusa. Depende de autorização específica se escolhida para experimento. |
| Outra primitiva madura que satisfaça o contrato | Nenhuma selecionada por este plano. | Comparação objetiva com as anteriores, prova e decisão do proprietário; sem nova dependência por conveniência. |

A [documentação fexecve](https://man7.org/linux/man-pages/man3/fexecve.3.html) distingue
execução por descritor de proteção contra alteração do conteúdo e documenta restrições
com scripts/CLOEXEC. [memfd_create](https://man7.org/linux/man-pages/man2/memfd_create.2.html)
descreve armazenamento em memória e suporte a selos; isso não prova custo ou compatibilidade
das CLIs. A [documentação fs-verity](https://docs.kernel.org/filesystems/fsverity.html)
descreve verificação de arquivos e separa integridade de autenticação da origem.
Consulta documental não demonstra nenhuma alternativa como produto.

Ameaça, orçamento numérico, política de runtime, prova de origem e primitiva concreta
serão fechados na entrega A, com G1 antes de produção. Se não houver solução suficiente,
registrar falha e manter bloqueio. Não há questão de produto indispensável ao início da
pesquisa aguardando resposta; as questões técnicas não resolvidas têm tarefas explícitas.

## Provedores e validade da evidência

As versões 0.174.0/2.1.352 são candidatas históricas, não lista aceita. A inspeção de
23/12 encontrou outras versões; não se atribuem esses números às instalações de hoje.
Inventariar versão/artefato reais somente na execução apropriada e não inferir contenção
pela presença de flags em --help. Atualização que troca artefato/política invalida a prova
aplicável; medir/demonstrar flags, recursos carregados e limites por provedor.

A qualificação real usa avaliação controlada pelo mesmo mecanismo, sem habilitar a
produção para testar sua segurança. Escopo, conteúdo e autorização são próprios; não
usar autorização de Push/GitHub da US1 como autorização para enviar diff a provedores.

## Execução iniciada · T076–T078 · 30/12/2026

Baseline em [baseline.json](../../../docs/evidence/assets/us5-identity/baseline.json),
com hashes de 12 arquivos de produção/testes/probes, branch e estado local. Metadados
somente: os nomes codex/claude encontrados são symlinks para arquivos regulares da
conta, aproximadamente 303/311 MiB. O texto de diretórios de instalação não foi usado
como prova de versão; installedVersion permanece “not queried”. Nenhuma CLI real foi
executada. Workspace é Btrfs; /tmp é tmpfs neste ambiente.

A ameaça A1–A10 está na atualização T077 da ADR 035. A matriz abaixo define a bateria
local T079 e as perguntas de T080; não seleciona solução de produção.

| Alternativa/experimento | Hipótese e aceitação | Resultado necessário para decidir |
| --- | --- | --- |
| Captura reflink anônima → memfd com selos conferidos | Inode de origem aberto sem seguir link; snapshot coerente capturado; selar antes de consultar/gerar. | Mesmos bytes após trocas de caminho/pai/in-place, recusas de mutação e limites; custo medido sem tocar binários reais. |
| Reflink O_RDONLY sem selo | Controle negativo: conteúdo da fonte já capturado, mas dono pode tornar inode gravável. | Demonstrar que não é imutável; sucesso desse ataque é uma limitação registrada, não aceite da alternativa. |
| Symlink, permissão insegura, fonte não regular e mesmo texto de versão | Aquisição sintética recusada ou identidade divergente detectada por registro de fixture. | Nenhuma execução de conteúdo não aprovado, mesmo que imprima a versão esperada. |
| Origem alterada continuamente | Fazer snapshots de tamanhos fixos durante escritas sintéticas concorrentes. | Cada snapshot deve corresponder a um estado íntegro permitido; passagem não prova todos os escalonamentos nem substitui a garantia do mecanismo do SO. |
| Suporte ausente e falha parcial | Reflink em tmpfs, falha injetada de cópia, limite e cancelamento em preparo/filho. | Recusa e cleanup observados, sem fallback para pathname ou cópia não protegida. |
| Backing de 64 KiB, 16 MiB e 320 MiB | Dados sintéticos limitados; capacidade experimental até 384 MiB. | Medir duração, bytes/FDs e RSS/PSS; em medida separada mapear/tocar imagem para tornar explícito o custo do backing memfd. Não confundir esse modo com geração normal. |
| fs-verity ou outra alternativa persistente | Pesquisa documental já existente; nenhuma ativação nesta rodada. | Exige roteiro/ambiente descartável e autorização de experimento próprios. Não bloquear a prova das outras alternativas nem habilitar feature no filesystem real. |

A aquisição do protótipo tem escopo limitado a fontes sintéticas conhecidas. Não há
política completa de symlink/instalação, proveniência ou bundle real concluída. Os
resultados serão usados para propor G1 ou registrar sua inviabilidade, não para liberar
--version/geração das CLIs da conta.


## Resultado da execução T079–T080

18 cenários sintéticos, controle negativo O_RDONLY e recusa de reflink em tmpfs
passaram; 18 medições finais (mais uma série inicial arquivada) foram concluídas com
PSS/RSS, bytes de backing/alocação e cleanup. Ver
[evidência 012](../../../docs/evidence/012-fedora-1-0.md) e
[resumo estruturado](../../../docs/evidence/assets/us5-identity/summary.json).

Captura selada preservou os bytes no escopo sintético; o controle negativo executou
bytes alterados, confirmando que somente O_RDONLY não basta. Backing de 320 MiB não
fica gratuito quando PSS sem mapa é baixo; PSS com mapa/touch ficou perto de 333 MiB.
O custo foi submetido como proposta G1 na ADR 035, não selecionado automaticamente.
Não houve qualificação de symlinks de instalação, runtime ou provedores reais.

## Continuação solicitada: alternativa com menor custo de RAM · T107

O proprietário autorizou seguir a recomendação de investigar alternativa ao backing
memfd grande. Isso autoriza pesquisa/provas sintéticas, não aceita o mecanismo anterior.
A candidata é arquivo privado em disco com fs-verity e o mesmo descritor preservado.
O kernel verifica páginas na leitura; não exige uma segunda imagem integral em memfd.
Ainda há page cache, metadados, custo inicial e memória da CLI: menor consumo total
continua hipótese a medir. Digest verity é distinto de SHA-256 simples; a política de
origem/artefato aprovado e o alcance do runtime continuam necessários.
[Documentação do kernel](https://docs.kernel.org/filesystems/fsverity.html).

Uma imagem ext4 nova de 64 MiB, formatada com verity, permite testar sem alterar
recursos do volume real. `scripts/poc/ai-fsverity-probe.py` prepara essa imagem,
verifica o backing de loop e o mount antes de habilitar verity somente na fixture;
prepara oito verificações com executável C nativo sintético e limpeza. O modo padrão
nunca solicita autenticação. Não usar FUSE como substituto da verificação pelo kernel.

Resultado observado: mkfs da imagem própria concluiu, mas UDisks/Polkit negou
loop-setup (`NotAuthorizedCanObtain`). Portanto, zero casos de integridade executados,
sem montagem nem benchmark. Imagem removida; nenhum código de produção modificado.
User/mount namespace funciona, mas isso não concede CAP_SYS_ADMIN sobre dispositivos
loop do host. Não há QEMU/guestfish disponível; nenhum pacote foi instalado.
[Resultado estruturado](../../../docs/evidence/assets/us5-identity/fsverity-disposable.json).

O roteiro interativo está no quickstart. Após liberação local do Fedora, executar a
suíte, ampliar adversários/cancelamento/limites e medir tamanhos representativos antes
de escolher orçamento/G1. Preparar o harness não conclui T107, T081 ou T026.

### Primeiro retorno interativo e correção de geometria

O proprietário relatou EINVAL com o hash `6e00e199…` e limpeza concluída;
[JSON recebido](../../../docs/evidence/assets/us5-identity/fsverity-owner-failed.json).
Reprodução offline: mkfs da imagem de 64 MiB sem `-b` gera blocos de 1024 bytes,
incompatíveis com os 4096 pedidos ao ENABLE. A API exige block_size no máximo igual
ao menor entre página e bloco do filesystem, conforme a referência do kernel acima.
O relatório antigo não tinha etapa e perdia casos parciais; a syscall específica não
foi observada. Corrigida a inconsistência comprovada com `-b 4096`, constante única e
checagem pós-mount; relatório agora preserva etapa, errno e progresso.

Duas regressões offline passaram: geometria real formatada versus argumento ENABLE;
ABI/números dos ioctls versus headers Linux instalados. Tentativa corrigida sem
interação permaneceu bloqueada no Polkit, portanto sucesso da proteção ainda não foi
demonstrado. T107/G1 continuam abertos; não há novo orçamento ou liberação de produção.

### Prova básica recebida e extensão preparada

O proprietário devolveu oito casos passed em 2,416 s, stage complete, cleaned=true e
cleanupErrors vazio para `ac89a721…`; [relatório recebido](../../../docs/evidence/assets/us5-identity/fsverity-owner-passed.json).
Esse tempo total inclui preparação/autorização/compilação/limpeza, não é latência
isolada de verity. Confirma casos básicos, sem qualificar runtime ou provedores.

Preparado `--extended`: 20 casos e nove medições pareadas até 320 MiB em imagem própria
de 512 MiB. Os novos testes montados/medições ainda não executaram. Quatro regressões
locais passaram: geometria, ABI, sete recusas sem atingir ENABLE/vazar descritores e
coleta de fixture nativa por cancelamento/timeout (sem atribuir verity a essa regressão).

As medições propostas contam RSS/PSS do supervisor, ENABLE+MEASURE, alocação do inode
e fases mmap/touch/unmap/liberação. Não medem todo o cache do kernel/loop nem heap de
CLI real; cache não controlado, sem comparação causal com a série memfd anterior.
Cancelamento dentro do ioctl e corrupção não demonstrados. Não declarar orçamento G1
com dados ainda não coletados; roteiro salva relatório em arquivo para leitura direta.

### Resultado ampliado conferido · T107 concluída no recorte sintético

O proprietário informou término; o agente leu diretamente
[`fsverity-extended-owner.json`](../../../docs/evidence/assets/us5-identity/fsverity-extended-owner.json).
Passaram 20 casos distintos e nove medições, stage complete, cleaned=true e nenhum
erro de limpeza. Hash `5b51410a…` corresponde ao probe atual. Três repetições por tamanho,
digest estável por tamanho, FDs de volta ao baseline e fontes de produção preservadas.
Resumo reproduzido dos dados em
[`fsverity-extended-summary.json`](../../../docs/evidence/assets/us5-identity/fsverity-extended-summary.json).

| Fixture | ENABLE+MEASURE (ms) | PSS após habilitar (MiB) | PSS mmap/touch (MiB) | PSS após liberar (MiB) |
| --- | --- | --- | --- | --- |
| 64 KiB | 0,146–0,169 | 11,175–11,257 | 11,241–11,323 | 11,179–11,261 |
| 16 MiB | 10,864–14,216 | 13,206–13,226 | 29,210–29,226 | 13,214–13,226 |
| 320 MiB | 219,026–281,448 | 13,226–13,237 | 332,925–333,229 | 12,990–13,237 |

Para 320 MiB, st_blocks foi 338.194.432–338.198.528 bytes, FDs 4→5→6→5→4,
Pss_Shmem zero. PSS é do supervisor, não do total kernel/loop ou de CLI real.
Os 4,506 s totais não são latência de uma preparação. A série anterior memfd inclui
captura/cópia/hash diferentes; não é comparação causal de velocidade. Não há medição
de cache frio controlado ou garantia de memória global constante.

Conclusão: arquivo protegido por fs-verity é candidata demonstrada contra os adversários
ensaiados, sem backing memfd integral. Recomendada para implementação condicionada ao
G1 revisado da ADR 035. Cópia limitada da fonte será confrontada com identidade final
aprovada; não requer reflink ou snapshot coerente de fonte mutável. T083/T087 devem
provar esse pipeline completo, falhas parciais, limites, Btrfs privado e supervisão.
Runtime, origem e compatibilidade das CLIs continuam em G3/G4, sem execução autorizada
por esta conclusão. T081 aguarda aceite; não iniciar T082 por inferência.

Na inspeção complementar, duas fixtures antigas de 64 MiB estavam montadas com backing
apagado. Foram identificadas e desmontadas, com liberação confirmada em sysfs. Probe
corrigido contra detach/autoclear pendente e reuso de dispositivo; seis regressões
passaram. A revisão de prova `5b51410a…` está arquivada; nova rotina de limpeza ainda
não repetida montada. Ausência de caminho não comprova liberação de recursos.


## Atualização de integração · 31/12/2026

G1 aprovado após a proposta revisada: não continua aguardando T081. Implementação
captura em inode anônimo de disco O_TMPFILE|O_EXCL e habilita fs-verity por worker
supervisionado; política compara identidade antes de --version. Os testes privados
exercitam Btrfs, caminho trocado, versão igual/bytes diferentes, falhas, cancelamento,
permissões, limites e liberação. Tmpfs incompatível é recusado sem fallback.
Dados e resultados finais na [evidência 012](../../../docs/evidence/012-fedora-1-0.md).
Prova não qualifica origem/runtime de ferramenta real, corrupção ou interrupção
instantânea de ioctl bloqueado. Próximo portão é a separação da fixture desktop T093;
G2 e testes do comando completo não são inferidos das provas unitárias.


## Personalização posterior · decisões de desenho · 31/12/2026

**Decisão:** substituir texto livre por select de catálogo interno por ferramenta,
com padrão explícito e estado legado indisponível preservado. **Motivo:** evitar
entrada manual e troca silenciosa. **Alternativas descartadas:** buscar catálogo
pela rede/CLI ao abrir preferências (efeitos não autorizados) e inventar nomes ou
supor disponibilidade por assinatura. Catálogo comercial será verificado na tarefa
de implementação/qualificação, sem criar fato temporal neste planejamento.

**Decisão:** oferecer checkboxes de estilo/coautoria, selects para idioma e referência,
reutilizar as regras existentes e mostrar valores efetivos/origem. **Motivo:** decisões
exclusivas não são booleans independentes; projeto confiável já tem precedência de
estilo. **Alternativas descartadas:** segundo motor de regras, preferências de conta
no projeto e instrução de prompt como única aplicação de remoção/identificador.

**Decisão do proprietário:** retiradas as duas opções de basear em títulos/conteúdo de
commits anteriores. Não há coleta de histórico adicional nem questão de diffs antigos
pendente. Staged atual permanece a base. **Alternativa descartada:** ampliar histórico
sem necessidade e aumentar dados enviados.

**Decisão:** ligação dos valores efetivos/referência ao permit; limpeza somente de
trailers conhecidos de IA no resultado. **Motivo:** impedir entrega sob opções
obsoletas e preservar autoria humana. **Alternativas descartadas:** remover todo
Co-authored-by, modificar Git config ou confiar que a IA obedecerá sozinha.

**Compatibilidade:** ai_tools.rs mantém Preferences v1 e AiSettings(provider/model);
ai_mock.rs já tem idioma, includeDescription, includeEmoji e maxSubjectLength
16..120 em CommitRules; modelo tem 64 bytes e caractere inicial alfanumérico.
Persistência/coordenação US4 permanecem pendências próprias, tratadas em T108 sem
assumir revisão global demonstrada. Plano detalhado em [preferencias.md](preferencias.md).
