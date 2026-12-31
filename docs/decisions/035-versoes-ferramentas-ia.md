# ADR 035 — Proposta de bloqueio de versões de ferramentas de IA não validadas

**Estado:** direção aprovada pelo proprietário em 23/12/2026; bloqueio provisório implementado. Complementa a [ADR 021](021-ia-ferramentas-da-conta.md). A identidade do executável e a lista de versões aceitas ainda exigem validação.

## Problema observado

As provas reais de commit registradas em 18/12/2026 usaram Codex CLI 0.174.0 e Claude Code 2.1.352. Consulta offline de `--version` e `--help`, em rede isolada e HOME temporário, encontrou nesta máquina Codex CLI 0.179.0 e Claude Code 2.1.357. A consulta não enviou prompts nem testou comportamento de geração. A ajuda ainda lista algumas opções usadas pela aplicação, o que não prova que ferramentas, hooks, plugins e execução continuem bloqueados.

Antes do bloqueio, o código mostrava versão quando a consulta funcionava, mas `AiTool::resolve` não recusava versões não examinadas. Uma atualização pode alterar capacidades ou semântica das flags sem que o ArP perceba. A [evidência 004](../evidence/004-ia-e-git-rapido.md) mostra apenas um conjunto limitado de verificações para as versões anteriores, não uma garantia universal.

## Estado provisório

Não há executável com identidade fixada e validada: o resolvedor recusa toda geração, inclusive nas versões candidatas antigas. O status distingue executável encontrado de validado; não há lista de aceitos nem bypass de produção. Prévia, preferências e edição manual continuam disponíveis. A consulta de versão continua sendo executada ao consultar status e não autoriza geração. A regressão desktop que exige uma geração simulada ficou desativada até haver fixture validada sem contornar o portão. O bloqueio não conclui os testes necessários para liberar uma versão.

## Proposta para decisão

1. Antes de habilitar geração, identificar a versão do executável efetivamente selecionado usando uma consulta limitada e cancelável. Aceitar apenas combinações explícitas de provedor e versão com evidência registrada; versão desconhecida, formato inválido ou falha de detecção geram erro estruturado e orientam revisão, sem enviar contexto. Inicialmente a lista candidata é Claude Code 2.1.352 e Codex CLI 0.174.0, sujeita à revisão das evidências existentes e ao aceite do proprietário.
2. Mostrar nas preferências e na prévia a diferença entre executável ausente, versão não verificada e versão aceita. A edição local e o uso do Git sem IA permanecem disponíveis. Não instalar, atualizar, substituir executáveis ou alterar credenciais automaticamente.
3. Vincular a verificação ao executável usado e analisar a troca concorrente do arquivo/symlink entre a consulta e o início da ferramenta. Se não for possível garantir a identidade de forma adequada, falhar fechado; não afirmar segurança somente por comparar a string da versão. Preservar controles de propriedade/permissão, timeout, saída limitada e coleta dos filhos.
4. Para acrescentar versão, revisar argumentos e ferramentas expostas, executar regressões com mocks e, somente com autorização específica, uma chamada real com conteúdo sintético em ambiente controlado. Registrar versão exata, comandos, resultado e limites; aprovação de uma versão não se estende automaticamente a outras. Provas existentes de uma única execução não comprovam ausência universal de ações.

## Consequência concreta

Se adotada sem novas validações, a geração real de commit ficaria indisponível com as duas versões atualmente detectadas nesta máquina. Prévia e editor local continuariam disponíveis. Uma alternativa é manter o comportamento atual e apenas avisar, mas isso não cumpre o portão de versão pretendido na ADR 021; manter um aviso não demonstra contenção.

## Testes e aceite

- Simular executáveis para versões aceitas, divergentes, malformadas e comando `--version` que falha ou excede prazo; nenhuma geração deve iniciar quando a verificação falha. Testar troca de executável após a verificação e links/permissões inseguros.
- Verificar interface acessível, destino/modelo, mensagens e persistência de preferência, além de cancelamento e limites; não executar chamadas reais sem autorização específica.
- Documentar política, incompatibilidades e revisão de atualizações no módulo de IA, contrato IPC, evidência e changelog. A direção foi aprovada pelo proprietário; a definição precisa do mecanismo que fixa a identidade do executável e as versões aceitas depende de análise e validação.

Uma prova local com executável sintético usou reflink anônimo e `memfd` selado para consultar versão e executar os mesmos bytes após alterar o arquivo original. Ela passou no Btrfs do workspace e falhou por falta de suporte ao reflink no tmpfs de `/tmp`. Não demonstra compatibilidade dos binários reais, bibliotecas, recursos, autenticação ou limites de cópia; detalhes na [evidência 012](../evidence/012-fedora-1-0.md).

Na inspeção somente de metadados desta máquina, os executáveis resolvidos de Codex e Claude tinham, respectivamente, 313.966.136 e 326.443.696 bytes. Copiá-los para memória a cada uso pode ser incompatível com o objetivo de leveza; isso não é uma medição de RSS ou de desempenho. O protótipo sintético não justifica adotar cópia integral sem orçamento, medições e alternativas.

Uma segunda prova executou um script sintético diretamente de reflink anônimo reaberto somente para leitura, sem copiá-lo ao `memfd`. Após a consulta, o proprietário do inode pôde alterar suas permissões e reabri-lo para escrita; o descritor de leitura sozinho não garante imutabilidade. A prova não usa binários reais, não demonstra acesso por outros processos nem estabelece uma solução de segurança.

Outra hipótese de pesquisa é fixar um clone próprio com `fs-verity` e usá-lo por descritor, evitando uma cópia integral em `memfd`. A [documentação do kernel](https://www.kernel.org/doc/html/next/filesystems/fsverity.html) descreve arquivos protegidos como somente leitura, ativação que exige fechar todos os descritores de escrita e suporte Btrfs desde Linux 5.15. O recurso não autentica por si só a procedência do clone, não impede substituição de caminho e pode exigir leitura integral e metadados em disco; manter descritor, validar origem, compatibilidade das CLIs, permissões, custo e limpeza continuam necessários. Não foi ativado no filesystem do usuário, não houve prova nem medição, e não há alteração do bloqueio.

A [implementação inicial de fs-verity no Btrfs](https://git.zx2c4.com/linux-dev/commit/?id=146054090b0859b28fc39015c7704ccc3c3a347f) registra também uma marca de compatibilidade no filesystem ao ativar o recurso em arquivo; kernels antigos podem não conseguir montá-lo para escrita. Portanto, não ativar no filesystem existente por uma prova ou de forma automática sem análise e autorização apropriadas; avaliar somente em filesystem descartável isolado.

## Modelo de ameaça da entrega A · T077 · 30/12/2026

**Estado:** definição para orientar experimentos e proposta G1; não é aceite de
primitiva, versão ou liberação. A direção aprovada anteriormente e a recusa atual
continuam válidas. A prova precisa distinguir identidade de bytes, origem, runtime
e contenção da CLI; uma garantia não substitui as demais.

### Ativos e atores

Preservar (a) bytes/artefato e perfil aprovados, (b) contexto e consentimento exatos,
(c) dono/workspace/confiança/política vinculados, (d) dados/credenciais e (e) recursos
e coleta. O frontend e o conteúdo do projeto não escolhem programa, flags ou registros
aceitos. Um processo concorrente pode substituir caminho, symlink ou arquivo de uma
instalação da conta, inclusive gravar in-place ou imprimir a mesma versão em outro
conteúdo. Uma atualização legítima também pode provocar essas mudanças e deve exigir
qualificação aplicável, sem fallback para o artefato novo.

A proteção não pressupõe só um PATH estável ou permissão 0500: o dono do inode pode
mudar permissões. O escopo pretendido cobre a fonte mutável antes/depois da captura e
os pontos de consulta/exec; não promete resistir a root/kernel comprometidos, alteração
da memória/política interna do próprio ArP ou domínio completo da conta. Acesso privado
por /proc não é barreira de sigilo contra todos os processos da mesma conta. Nenhum
segredo vai para a imagem do executável ou o relatório do experimento.

### Matriz de requisitos e observação

| ID | Ameaça/condição | Critério exigido antes de produção |
| --- | --- | --- |
| A1 | Troca do pathname, pai, rename, unlink ou symlink depois da consulta | Execução usa os bytes já validados, ou recusa explícita; não reabre a origem mutável. |
| A2 | Escrita in-place antes/durante/depois da captura | Captura coerente e conteúdo final preservado/verificado contra registro aprovado; falha ou identidade divergente recusa geração. |
| A3 | Artefato diferente com o mesmo --version | Versão não autentica origem: registro de produção inclui identidade/proveniência do artefato e perfil, sem aceitar por texto sozinho. |
| A4 | Links/permissões/diretórios inseguros na aquisição | Abertura e identidade dos componentes conforme política aprovada; troca concorrente não permite capturar origem arbitrária. Recusar instalações fora da política, inclusive links não resolvidos com garantia suficiente. |
| A5 | Mutação do handle preservado | Após validar, escrita, truncamento/crescimento e alteração do conjunto de selos/permissões relevantes não podem trocar os bytes executados, ou o mecanismo deve recusar. Descritor O_RDONLY sozinho não satisfaz esse item. |
| A6 | Runtime/intérprete/bibliotecas/recursos externos mutáveis | Delimitar o alcance. Root/runtime do SO confiável é hipótese explícita; bundle, intérprete ou recurso da conta que permita trocar código precisa integrar a identidade/política ou causar recusa. Scripts sintéticos não qualificam native CLI real. |
| A7 | Suporte ausente, falha de alocação/cópia, saída ou orçamento excedidos | Sem captura/versão/geração parcial aceita; falha segura e nenhum caminho alternativo de menor garantia. |
| A8 | Cancelamento/revogação/fechamento ou erro entre etapas | Interromper preparo/coletar filho e liberar recursos, ou registrar falha de cleanup. Consumo de permit transfere custódia ao Operation, não fecha handle prematuramente. |
| A9 | Custo e vida de cópia/cache/handles | Medir memória mapeada e bytes de backing separadamente, duração e quantidade; propor tetos numéricos para G1. Tamanho não é RSS e imagem em memfd não fica gratuita por não estar mapeada. |
| A10 | CLI/modelo/regras/política não correspondem ao consentimento | Revalidar vínculo da prévia e estado antes do envio/entrega. Questões de gravação concorrente US4 não são declaradas resolvidas pela identidade da CLI. |

### O que o protótipo pode e não pode demonstrar

A entrega A executa somente código sintético em diretórios privados, com runtime do
SO como hipótese. Permite observar A1/A2/A5/A7/A8 e custo de A9 e ensaiar recusas de
A3/A4. O protótipo não é resolvedor de produção, não autentica uma distribuição,
não implementa GenerationPermit e não demonstra A6/A10 para Codex/Claude reais.
A política de aquisição de links é especialmente relevante: ambos os nomes atualmente
encontrados são symlinks, segundo o baseline de metadados. Resolver esse caso precisa
de prova própria na integração/qualificação, nunca de um bypass de O_NOFOLLOW.

Nenhum registro real pode ficar validated=true apenas porque o script sintético passou.
G1 deve aceitar um mecanismo com alcance e orçamento explícitos; G3/G4 ainda precisam
qualificar artefato/runtime, flags e comportamento de cada provedor antes da promoção.
Se um requisito indispensável não tiver mecanismo suficiente, registrar a lacuna e
manter a combinação bloqueada.

## Proposta concreta para G1 · T079–T081 · 30/12/2026

**Decisão do proprietário: pendente. Nenhuma geração foi liberada.**
Resultados e hashes em [evidência da entrega A](../evidence/012-fedora-1-0.md) e
[summary.json](../evidence/assets/us5-identity/summary.json).

### Mecanismo proposto para a integração, ainda não aprovado

Usar captura coerente por reflink anônimo em filesystem compatível, copiar de modo
limitado para memfd, aplicar e conferir selos antes de verificar a identidade aprovada,
e manter o mesmo recurso para consulta e execução. A fonte/pais e a resolução segura
dos symlinks de instalação precisam de política/testes completos em T083/T087; o
protótipo recusa symlink como entrada e não é esse resolvedor. Após consumo do permit,
a operação assume a custódia do recurso até encerramento/coleta; não reabre o caminho.

A imagem capturada é candidata, não origem autenticada. Seu conteúdo/identidade deve
corresponder ao registro qualificado e aprovado, além da versão/perfil. A troca do
arquivo por outro que imprime a mesma versão não atende a política. Runtime root/SO
confiável é hipótese explícita; código, intérprete, bundle ou recurso da conta fora
da imagem exige cobertura/qualificação do registro ou recusa. O uso real por memfd
pode quebrar descoberta de recursos/autoatualização da CLI: isso deve ser comprovado
em G3/G4, não consertado com fallback para o pathname original.

Não adotar somente descritor de leitura ou chmod: o controle negativo reabriu o inode
e executou bytes alterados pelo mesmo descritor. fs-verity continua alternativa de
pesquisa não experimentada, sem ativação no filesystem real. Se o proprietário rejeitar
o custo/alcance da captura em memória, manter o bloqueio e definir a próxima prova;
não presumir aprovação dessa alternativa nem afrouxar a identidade.

### Resultado da prova sintética e suas restrições

Passaram 18 cenários locais, incluindo troca de caminho/pai e unlink após captura,
mutação in-place, escrita concorrente (30 snapshots), selos, formato/permissão inseguros,
limites, falha parcial injetada, cancelamento do preparo e coleta de filho cancelado
ou expirado. Em tmpfs a captura recusou EOPNOTSUPP sem fallback. A prova de mesma versão
é comparação de identidades em fixture, não implementação da política de produção.

As medições usaram três tamanhos sintéticos, três repetições por modo mapeado/não
mapeado. Para 320 MiB, a imagem de backing memfd possui 320 MiB mesmo quando PSS do
processo não inclui suas páginas. No modo que mapeia/toca a imagem, PSS inclui esse
custo. Fontes sintéticas, runtime e coleta não qualificam Codex/Claude nem demonstram
cancelamento instantâneo dentro de toda syscall bloqueante; isso continua requisito
da implementação/coleta a demonstrar nas fases seguintes.

### Orçamento candidato (somente proposta T080)

| Recurso do mecanismo | Proposta a submeter ao proprietário |
| --- | --- |
| Imagem individual | Até 384 MiB de bytes capturados; exceder recusa antes de criar/copiar backing. |
| Backing memfd agregado | Até 384 MiB por processo ArP, independentemente de aparecer em RSS/PSS. |
| Quantidade | Uma imagem preservada por processo. Não capturar dois provedores em paralelo nem manter cópias por prévia. Quando ocupada por outra operação, recusar/explicar limite sem cancelar o dono. Compartilhamento futuro exige política/prova própria. |
| Buffer de cópia/verificação | Até 4 MiB de buffers do mecanismo, além da imagem e runtime; implementar limite explícito, sem inferir da medição Python. |
| Disco temporário | Até 384 MiB lógicos no snapshot anônimo e metadados correspondentes; st_blocks não é quota física exclusiva. Não foi demonstrado limite rígido de alocação física global. Falha de espaço recusa e limpa. |
| Descritores da imagem | Até três durante captura (origem, clone, memfd), um preservado depois; pipes/runtime são contados separadamente. |
| Preparo | Orçamento de até 5 s para captura/cópia/verificação, cancelável; não há garantia implementada desse prazo no protótipo. A implementação precisa reportar falha de coleta se não puder confirmar encerramento. |
| Consulta de versão | Preservar 5 s e acrescentar cancelamento externo; não reutilizar status obtido de outro arquivo. |
| Retenção ociosa | Até 60 s; descarte/expiração libera imagem e exige nova preparação, preservando rascunho manual. |
| Geração | Preservar orçamento total existente de 120 s e coleta. Não somar preparo indefinidamente dentro desse prazo; preparar o recurso antes do consentimento e recusar recurso expirado em vez de recapturar silenciosamente. |

Esses números não são critérios já aceitos nem valores implementados no aplicativo.
O teto de 384 MiB permite avaliar os tamanhos observados apenas por metadados nesta
máquina, mas é um custo substancial para uma IDE leve, adicional à memória do ArP e da
CLI. PSS baixo no modo sem mapear não justifica classificá-lo como barato. A proposta
limita a uma imagem e não mantém cache sem limite; o usuário pode rejeitar esse custo.
Não houve medida do consumo total das CLIs reais nem conclusão sobre metas PERFORMANCE.

### Decisão solicitada em T081

Aceitar ou rejeitar a captura selada e esse orçamento/alcance como direção concreta
para a implementação e provas seguintes, mantendo todos os registros reais bloqueados
até qualificação/aceite específicos G3/G4. G1 não aceita as versões instaladas, não
confirma compatibilidade de symlinks/bundles e não autoriza chamadas reais, instalação,
fs-verity, alteração de credenciais ou envio de conteúdo. Em caso de ressalva de custo
ou alcance, registrar a alteração pedida e não iniciar T082 por inferência.

## Orientação posterior: investigar menor custo em RAM · T107

Após esclarecer o backing integral de memfd, o proprietário respondeu “ok faça o que
voce recomenda e depois continue o desenvolvimento”, referindo-se à recomendação de
investigar alternativa mais leve. A proposta acima permanece histórica e não aceita;
nenhuma geração é liberada por essa orientação.

Preparada prova fs-verity em imagem ext4 descartável, mantendo descritor para versão
e geração. A candidata evita o backing integral memfd, mas não implica memória zero:
page cache, preparação e runtime precisam de medições próprias. Proteção de leitura
não autentica sozinha origem, versão, recursos externos ou política aprovada.
[Referência do kernel](https://docs.kernel.org/filesystems/fsverity.html).

Tentativa não interativa criou/formatou somente a imagem nova, e Polkit bloqueou
loop-setup. Nenhum caso de integridade executado e nenhuma montagem realizada; imagem
removida sem falha de limpeza. O [roteiro](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/quickstart.md)
permite ao proprietário autorizar localmente esse experimento no próprio terminal.
Não instalar componentes nem alterar recursos do volume real para contornar a recusa.
T107 permanece aberta; após prova adversarial e medições, revisar orçamento e submeter
G1. T082 continua dependente desse aceite, conforme plano, sem substituir por hipótese.

### Prova básica posteriormente confirmada pelo proprietário

O proprietário devolveu oito casos passed e limpeza concluída para `ac89a721…`;
[relatório](../evidence/assets/us5-identity/fsverity-owner-passed.json). É evidência
sintética em ext4 descartável, não aceite G1 nem qualificação de Codex/Claude.
Preparada rodada ampliada única com adversários, coleta de filhos e nove medições até
320 MiB, ainda pendente de execução local. Não transferir resultados básicos para
casos novos nem inferir baixo consumo total de PSS do processo. Cache, runtime,
aquisição da fonte e cancelamento dentro do ioctl exigem alcance explícito antes de
qualquer integração dependente. O roteiro registra limites e comando de execução.

## Proposta G1 revisada após T107 · fs-verity em disco · pendente de aceite

Esta é a proposta corrente, substituindo a candidata memfd para decisão. O aceite
geral da ADR não aceita automaticamente este mecanismo/orçamento. T081 continua aberta.

### Evidência e alcance

O proprietário executou a revisão `5b51410a…` em ext4 descartável: 20 casos e nove
medições passaram, com limpeza. O agente leu o arquivo no workspace, conferiu seu
hash contra o probe, repetições, digests estáveis, FDs liberados e fontes do baseline.
[Relatório](../evidence/assets/us5-identity/fsverity-extended-owner.json) ·
[resumo e verificações](../evidence/assets/us5-identity/fsverity-extended-summary.json).

Para 320 MiB, ENABLE+MEASURE levou 219,026–281,448 ms; PSS do supervisor após habilitar
ficou em 13,226–13,237 MiB, com mmap/touch em 332,925–333,229 MiB e após liberar em
12,990–13,237 MiB. Não é benchmark do ArP/CLI real nem do total de cache do kernel/loop.
Não comparar esse tempo isolado com captura+cópia+hash da série memfd como se fossem
a mesma operação. A vantagem proposta é eliminar o backing memfd integral obrigatório,
não garantir memória total constante ou cumprir automaticamente PERFORMANCE.

### Mecanismo a aprovar para implementação e provas seguintes

1. Resolver a fonte por política interna de instalação, com descritores e checagem
   de pais/links/permissões; frontend continua sem escolher caminho ou flags.
2. Copiar com buffer limitado para arquivo novo em diretório privado do ArP, fora
   do workspace, mantendo limite de bytes também diante de crescimento da fonte.
   Fechar todo descritor de escrita e preservar o de leitura do arquivo adquirido.
3. Habilitar fs-verity e conferir identidade no mesmo descritor. Escritor aberto,
   filesystem incompatível, limite, erro de disco ou identidade divergente recusam uso.
   A cópia não promete ser snapshot coerente de uma fonte que muda: somente os bytes
   finais protegidos que corresponderem exatamente ao registro aprovado são elegíveis.
   T083/T087 devem demonstrar essa fronteira com fonte concorrente e falha parcial.
4. Comparar algoritmo, parâmetros verity, tamanho e digest com registro interno de
   origem/artefato qualificado **antes de executar --version**; depois conferir versão
   estrita e perfil. A política de produção permanece vazia até G4. Hash de arquivo
   convencional e digest fs-verity não são intercambiáveis.
5. Consultar versão e gerar usando o mesmo handle protegido, sem reabrir o pathname
   original e sem recapturar silenciosamente após consentimento. Permit/operador
   assumem custódia conforme plano; invalidar revisão/contexto/seleção recusa uso.
6. Preparação com operações bloqueantes deve rodar fora da thread IPC/UI e ter dono,
   prazo, cancelamento e coleta. Testar supervisor/worker interno e falhas em T083/T087;
   ele não é daemon, serviço privilegiado ou comando arbitrário da WebView.
7. Descartar handles e artefato próprio após coleta/expiração/erro. Proteger a limpeza
   contra troca de entrada/pai, conferir identidade e nunca remover arquivo alheio.
   Falha de limpeza é erro visível; não criar novas cópias ilimitadamente ao tentar de novo.

Não selecionar reflink como requisito: a prova atual usa ext4, que não demonstrou esse
recurso. Reflink seria otimização futura dependente de prova, não fallback necessário.
O protótipo produz diretamente fixtures privadas; ainda não implementa o resolvedor,
pipeline de aquisição, registro aprovado, permit ou supervisor de produção.

### Instalação, origem e runtime

Produção usaria somente filesystem já compatível, com fs-verity aplicado aos arquivos
privados de cache criados pelo ArP. O aceite G1 solicitado inclui essa escrita privada
e seus testes sintéticos delimitados, não habilitar features do volume, montar/formatar
filesystem, criar loop, instalar pacotes, mudar credenciais ou proteger o binário
original da conta. Sem suporte, geração fica bloqueada e edição manual continua.
O experimento ext4 não prova suporte/compatibilidade da implementação no Btrfs local;
isso deve ser exercitado com fixture privada antes de qualificar qualquer CLI.

Runtime root/SO é hipótese explícita. Loader, bibliotecas, intérpretes, bundles ou
recursos mutáveis da conta fora do artefato exigem qualificação/cobertura própria ou
recusa do provedor. Nada foi aprovado sobre Codex/Claude reais; caminhos instalados
e strings de versão não autenticam origem. G3 exige autorização do roteiro concreto;
G4 aceita cada registro de identidade/origem/runtime/flags antes de sua promoção.

### Orçamento candidato revisado

| Recurso | Proposta para aceite e implementação, ainda não aplicada |
| --- | --- |
| Arquivo individual e agregado | Até 384 MiB de dados, uma aquisição/artefato ativo por processo ArP. Sem cópias por prévia, fila ou cache permanente de várias versões. Recurso ocupado recusa nova aquisição sem cancelar outro dono. |
| Memória do mecanismo | Até 4 MiB agregados de buffers de cópia/verificação, sem backing memfd integral. Não é teto de RSS/PSS total, cache de páginas, metadados do kernel ou memória da CLI. Não mapear/tocar integralmente como estratégia de produção. |
| Disco contabilizável | Dados até 384 MiB; teto de admissão de 400 MiB de st_blocks quando disponível, com margem para metadados reportados. Não é quota física global: journal, CoW, árvores/metadados não atribuídos e cache ficam fora dessa métrica. Verificar limite e falhar/limpar; sem prova de quota rígida universal. |
| FDs de aquisição | Até três (origem, destino de escrita, destino de leitura), um preservado após proteger. Pipes/processos têm limites próprios. |
| Preparo | Prazo de 5 s para copiar/proteger/validar, com cancelamento. Os tempos medidos isolam ENABLE+MEASURE; não comprovam esse prazo do pipeline. Supervisor/coleta são requisitos a demonstrar antes de uso real. |
| Coleta | Preservar encerramento gracioso até 2 s e coleta adicional até 3 s. Se não confirmar, reportar falha e manter recurso ocupado, sem fingir que o filho encerrou. Não prometer interrupção instantânea de ioctl/kernel bloqueado. |
| Consulta, retenção e geração | Consulta até 5 s, retenção ociosa até 60 s, geração no orçamento existente de 120 s. Expiração exige preparar/revisar novamente; não somar preparo indefinidamente após consentimento. |

Na prova de 320 MiB, st_blocks reportou 338.194.432–338.198.528 bytes (~322,53 MiB),
sem inferir quota física exclusiva. Os tetos acima são critérios propostos, não limites
que o probe já implementa integralmente nem consumo das ferramentas reais.

### Decisão necessária em T081

Aprovar fs-verity no cache privado e esse orçamento/alcance para iniciar T082 e as
regressões/implementação dependentes, mantendo a geração real bloqueada até G3/G4.
Aceite não dispensa prova das lacunas identificadas, não aprova instalações/versões
existentes nem chamadas reais e não declara US5 concluída. Se não houver aceite,
registrar ressalva e manter o bloqueio; T107 está concluída como pesquisa/prova sintética.

Nota de revisão: duas montagens antigas de fixtures 64 MiB foram encontradas e
desmontadas após conferir o relatório de 512 MiB. Probe corrigido para verificar
liberação por findmnt/sysfs e não tratar detach/autoclear como limpeza comprovada.
Seis regressões locais passaram. Revisão da prova arquivada com hash `5b51410a…`;
rotina nova de limpeza ainda não rodada montada. Esse achado reforça o critério de
erro explícito/coleta, sem aprovar G1 ou requalificar provedores por inferência.

## Aceite G1 · 30/12/2026

O proprietário respondeu **“aprovado”** à proposta revisada de fs-verity em cache
privado, orçamento e alcance acima. T081 concluída; autorizado iniciar T082 e a
integração/testes dependentes. Inclui fixtures em arquivos privados do ArP em filesystem
já compatível, sem montar/formatar volumes ou modificar features globais.
Memfd permanece alternativa histórica não selecionada. G3/G4/G5 continuam pendentes:
nenhum provedor/versão real foi aprovado, nenhuma chamada real foi autorizada e os
registros de produção permanecem vazios. Limitações e provas faltantes não foram dispensadas.

## Integração G1 · refinamentos de implementação · 31/12/2026

Aquisição implementada com arquivo **anônimo em disco** `O_TMPFILE|O_EXCL`, dentro
do diretório privado: não é memfd. A proteção continua fs-verity e os tetos aceitos
não mudam. Sem nome que possa ser trocado na limpeza, fechar o último descritor
libera o inode; não há fallback para arquivo nomeado ou filesystem incompatível.
A prova privada Btrfs confirmou suporte. Resolução de pais conserva só o diretório
atual e fecha auxiliares antes de abrir o próximo, respeitando o orçamento de FDs.

Um worker interno do próprio ArP recebe apenas descritores herdados; copia/habilita
verity e é coletado por grupo sob prazo/cancelamento. `PR_SET_PDEATHSIG` protege sua
vida contra morte do pai. Isso não prova interrupção instantânea de syscall bloqueada.
Falha de coleta envenena a admissão e impede novas capturas em vez de alegar liberação.
Após versão, custódia ociosa tem timer cancelável de uma execução; consumo/descartes
acordam e juntam esse timer, sem acumular threads nem fechar arquivo ativo aos 60 s.

Permit liga contexto, dono/workspace/geração de confiança, modelo/provedor, revisão
e identidade interna. Consumo ocorre antes de validar seleção; arquivo passa à
operação até coleta. Descarte/revogação/fechamento compartilham o mesmo AtomicBool
de cancelamento do OperationRegistry, incluindo leituras Git e CLI. Entrega revalida
o vínculo antes de publicar resultado. Status deixa de executar CLI não qualificada.

Política contém origem, runtime/perfil, evidência, algoritmo/bloco/tamanho/digest e
versão exata. Registros continuam vazios em qualquer aplicação normal. As injeções
unitárias são `cfg(test)` e não são mecanismo de habilitação no debug/release.
O ambiente de execução fixa PATH do SO e remove LD_PRELOAD/LD_LIBRARY_PATH/LD_AUDIT,
NODE_OPTIONS e BUN_OPTIONS; demais recursos/ambiente precisam de qualificação G3/G4,
sem declarar contenção universal do runtime por esses controles.

## Separação desktop T093 · pendente de aceite

O [desenho concreto da fixture](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/fixture-desktop.md)
propõe build debug dedicado, feature fora do padrão com bloqueio de release, ELF e
registros sintéticos embutidos, perfil privado Btrfs e seleção estrita pelo harness.
Sem override de política/caminho por ambiente, projeto ou IPC; código/saídas de teste
não acessam rede ou credenciais. Política/validação/custódia continuam as mesmas.
Aceite desta separação é exigido em T093 antes de expor a fixture desktop (T094).
G1 aprovado não é esse aceite; G2 ainda não foi demonstrado pelo comando completo.


## Aceite da separação T093 · 31/12/2026

O proprietário respondeu “Aprovo” ao desenho concreto da fixture desktop dedicada.
T093 concluída; T094/T095 autorizadas no escopo sintético e separado descrito.
Antes de continuar a implementação, pediu explicação e prints do aplicativo atual.
G2 não demonstrado e G3/G4/G5 seguem pendentes; geração real permanece bloqueada.


## Fixture desktop integrada · 31/12/2026

Separação T093 implementada no recorte aprovado: feature explícita, debug-only,
identificador/assets/badge e target/binário próprios; bytes e política sintéticos
embutidos no build. Sem caminho/registro por ambiente ou WebView em runtime e sem
fallback para CLI instalada. Política de produção continua vazia; API antiga de
execução por caminho foi restrita a cfg(test), preservando suas regressões internas.

Matriz offline pelo ai_start real passou 32 verificações para ambos os provedores
falsos, mais edição/revisão pela UI. Fechamento nativo é exercitado por pedido do
gerenciador de janelas, após identificação única do XID/PID da fixture; fechar página
pelo WebDriver não equivale ao CloseRequested. Esse limite do executor foi registrado,
sem ampliar permissões do IPC ou alegar coleta pela tentativa que falhou.

[Desenho/evidência da implementação](../../specs/009-fedora-git-ia-1-0/us5-mensagens-commit/fixture-desktop.md).
G2 é prova offline, não qualificação de versão/origem/runtime real nem aceite G3/G4/G5.
