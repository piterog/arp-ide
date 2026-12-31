# Roteiro de validação · US5 / T026

**Estado:** plano de execução, não testes realizados. Ver [plano](plan.md),
[modelo](data-model.md), [contrato](contracts/interface.md) e
[tarefas da subfila US5](../tasks.md). Fedora, fixtures descartáveis e mocks primeiro;
sem chamadas reais, instalações, alterações de credenciais ou montagens nesta entrega.

## 1 · Baseline e invariantes locais

Capturar branch/hash e alterações locais, versões do ambiente, arquivos e testes da T025,
ausência de política aceita e status bloqueado. Abrir fixture com diff staged/unstaged e
segredo sintético. Prévia e rascunho manual devem funcionar sem ferramenta validada;
Enviar permanece indisponível. Não rodar --version/--help de uma CLI real para chamar
isso de simples leitura de metadados.

Comandos já existentes a executar na implementação, com HOME/XDG temporários e cache
Cargo/Rustup preservado, sem agente/credenciais e preferencialmente rede isolada:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ai_mock -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib services::ai_tools::validation_gate_tests -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib ipc::tests -- --test-threads=1
npx --no-install vitest run tests/unit/commit.spec.ts tests/unit/ai-settings.spec.ts
```

Conferir que cada filtro selecionou testes; zero testes não é validação do portão.
Registrar o teste ignorado de preferência obsoleta como pendência US4, não como sucesso;
real_tool_call_with_synthetic_diff continua ignorado sem G3. A linha de cargo que inclui
ai_mock roda mocks por padrão, não libera candidatos reais. O caso de geração de
ai-stale.spec.ts hoje é ignorado incondicionalmente; não o declarar aprovado por skip.

## 2 · Prova de identidade e recursos (antes de G1)

- Criar executáveis sintéticos em diretórios privados. Reusar/ampliar os probes locais
  de identidade e reflink apenas após conferir seus efeitos e local de fixture.
- Tentar substituir caminho, pai, symlink e conteúdo após consultar versão; incluir
  artefato diferente com o mesmo texto de versão e gravação concorrente no inode.
  Conferir qual identidade executou ou a recusa; não basta comparar retorno --version.
- Exercitar fonte insegura, suporte ausente, falha de leitura/alocação/disco, limites,
  cancelamento durante preparo e limpeza após interrupção. Não enfraquecer fallback.
- Medir latência, bytes de disco/captura, PSS/RSS de árvore e quantidade/vida de handles,
  com tamanhos sintéticos representativos dos metadados históricos, sem tratar esses
  tamanhos como medições atuais das CLIs ou limites aprovados.
- Não executar fs-verity/montagens no filesystem real. Se essa candidata precisar de
  prova, primeiro apresentar roteiro de filesystem descartável e obter autorização
  aplicável. Não há esse experimento implementado ou autorizado por este plano.
- Publicar resultados positivos/negativos, orçamento numérico e limites na ADR 035.
  G1 é o aceite do mecanismo; se falhar, manter a geração bloqueada e registrar decisão.

## 3 · Integração/mocks (após G1)

1. Testar parser por provedor e política: aceita somente combinação aprovada de versão,
   identidade/origem/runtime e perfil, não string de status ou nome de arquivo.
2. Consultar versão e gerar pela identidade preservada; tentar todos os tipos de troca
   entre status, prévia, consentimento e exec. Nenhum prompt deve alcançar processo
   não autorizado; nenhuma seleção de caminho/flag arbitrários pelo IPC.
3. Preparar prévia com permit quando apta; tentar reuso, contexto/janela/workspace
   diferentes, revogação/reconcessão, modelo divergente e troca de política. Comparar
   seleção efetiva, sem afirmar revisão/A→B→A de preferências US4.
4. Alterar índice/regras antes e durante geração; manter a edição mas impedir usar
   sugestão obsoleta. Revalidar entrega pelo IPC e testar resposta tardia/errada.
5. Cancelar preparo/--version/geração por operação, revogar confiança e fechar workspace
   durante CLI falsa parada. Exigir coleta do grupo e liberação de recursos ou erro de
   cleanup explícito; outro workspace deve continuar utilizável.
6. Testar formato/UTF-8/tamanhos/redação de título/corpo/resumo, falha de login simulada,
   prazo e limites de cada stream. Medir que falha de validação não inicia geração.
7. Após o aceite da separação de fixture em T093, desktop como parte de G2: destino/modelo/versão e contexto exatos visíveis, consentimento,
   teclado, estado bloqueado versus apto, cancelamento e texto manual. Usar fixture que
   passe pelo mesmo portão; o release precisa recusar qualquer seam de teste.

## 4 · Qualificação real (G3 e G4, separada por provedor)

Antes da autorização, preencher um roteiro em evidence/012 contendo versão e identidade
candidatas, perfil de flags, origem/runtime, conta e alvo Anthropic/OpenAI, modelo,
contexto sintético completo já filtrado, número e propósito de chamadas, orçamento de
recurso/tempo, dados de evidência e limpeza. Não pedir token/senha na conversa. Sem essa
prévia concreta e autorização específica, não enviar nem reutilizar permissão de GitHub.

A chamada real usa o harness de avaliação e o mesmo vinculador/coletor, preservando o
bloqueio de produção para registros não aprovados. Registrar que testes/flags/probes
mostraram ferramentas/hooks/plugins/executores disponíveis ou ausentes no alcance
verificado. Sentinelas e recursos observáveis em fixtures ajudam a testar ações indevidas;
um teste que não observou escrita não prova impossibilidade universal. Se a contenção
requerida não for demonstrada, a combinação permanece indisponível.

Revisar recursos, compatibilidade da CLI fixa, conta/autenticação, resultado estruturado
e cancelamento conforme roteiro. Uso/custo só quando informado/medido; não inventar
valores da assinatura. G4 aceita o registro específico antes de promover a política;
não liberar automaticamente outras versões ou o segundo provedor.

O teste real Rust atual encontra o resolvedor bloqueado antes de qualquer override;
a tarefa de harness deve adaptá-lo sem criar bypass em produção. Não executar a linha
--ignored de uma versão antiga como se bastasse reativá-la.

## 5 · Fechamento

Após as mudanças, executar verificações pertinentes (não presumidas nesta entrega):

```sh
npm run test:unit
npm run typecheck
npm run lint
npm run format:check
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --offline --locked --all-targets -- -D warnings
CARGO_NET_OFFLINE=true npm run tauri -- build --no-bundle -- --locked
```

Selecionar regressões Git da US1 se a integração tocar contratos/ciclo de vida compartilhados;
sem novo Push de teste por padrão. Registrar testes ignorados, falhas, versões/hashes,
frames de status/erro e limites; remover apenas fixtures próprias conferidas e confirmar
coleta. Atualizar documentos e apresentar US5 ao proprietário para G5; só então encerrar
T026. US1 aceita, tarefas US4 e demais histórias não são reabertas/encerradas por inferência.


## Rodada da entrega A executada · 30/12/2026

T076–T080 foram executadas no escopo descrito na seção US5/entrega A da
[evidência 012](../../../docs/evidence/012-fedora-1-0.md), sem executar as CLIs reais.
O probe de imagem selada agora oferece `--suite --json` e worker limitado de medição;
o probe somente leitura oferece `--json` e demonstra execução dos bytes alterados.
Rodar com Python sem -O: as asserções fazem parte da verificação e o modo otimizado
é recusado. O supervisor de medição utilizado foi preservado como artefato de auditoria
com caminho desta máquina, não como comando portável para rodar sem conferir ROOT.

Passaram 18 cenários do probe principal, controle negativo e recusa de suporte em /tmp,
além de três recusas de configuração de CLI (modo Python otimizado, tamanho experimental
excedido e combinação inválida). O baseline passou 17 testes de mocks, um do bloqueio
e 19 frontend; dois Rust ignorados têm motivos registrados. Medições finais: 18 workers
sintéticos com bytes de backing, PSS/RSS e cleanup; série inicial arquivada separadamente.

[Resumo estruturado](../../../docs/evidence/assets/us5-identity/summary.json) e
[recusas do CLI do probe](../../../docs/evidence/assets/us5-identity/cli-guards.json).
T081/G1 aguarda decisão sobre a proposta de mecanismo/orçamento da ADR 035; não usar
a passagem dos scripts para marcar validated=true ou iniciar T082 sem esse aceite.

## Prova de menor custo em RAM · T107 · pendente de autorização local

O probe novo cria apenas uma imagem ext4 própria de 64 MiB, usa mkfs nela e solicita
um loop/mount via UDisks. Não passe dispositivos ou diretórios de projetos como alvos
de formatação. A opção directory é somente o pai da nova pasta temporária 0700.
Não usa sudo, instala pacotes, executa CLI de IA nem modifica credenciais.

Comando automático executado, bloqueado pelo Polkit, com limpeza confirmada:

```bash
python3 scripts/poc/ai-fsverity-probe.py --directory "$PWD/docs/evidence/assets/us5-identity"
```

Para executar a prova, o proprietário pode rodar no próprio terminal, na raiz do ArP:

```bash
python3 scripts/poc/ai-fsverity-probe.py --directory "$PWD/docs/evidence/assets/us5-identity" --interactive-setup
```

Esse modo permite ao Fedora solicitar autorização local para o disco virtual da
fixture. Digitar eventual senha somente no diálogo/terminal do sistema; não enviá-la
ao agente. Negar mantém o bloqueio. O código recusa modo interativo sem terminal.
O agente não executou esse modo nem presumiu a aprovação do Polkit.

Resultado esperado, ainda não observado: oito casos e status passed; escrita e
truncamento recusados, versão/generation pelo mesmo descritor, substituição/unlink
preservando original, identidade distinta apesar de versão igual e recusa de arquivo
sem verity. Qualquer erro de limpeza preserva a imagem e informa seu diretório para
inspeção; não apagar enquanto houver loop/mount associado. O sucesso dessa suíte
inicial ainda não conclui orçamento, origem/runtime, G1 ou qualificação de provedores.

### Correção após o primeiro teste interativo

O proprietário retornou EINVAL com limpeza concluída. Identificada e reproduzida
incompatibilidade no probe: mkfs escolhia blocos de 1024 bytes para a imagem pequena,
enquanto ENABLE solicitava 4096. Agora mkfs recebe `-b 4096`, o mesmo valor do ioctl;
o probe verifica o tamanho efetivo após montar e inclui `stage`, errno e casos já
concluídos no relatório de falha. O relatório antigo não permite afirmar qual syscall
falhou nem quantos casos parciais ocorreram, porque descartava progresso ao falhar.

Regressões offline executadas: geometria real da imagem compatível com o argumento
ENABLE; números/estrutura de ioctl conferidos compilando contra headers locais Linux.
Ambas passaram. Nova execução automática continua bloqueada em loop-setup pelo Polkit,
com limpeza; repetir o comando interativo acima para confirmar a correção na montagem.

### Rodada básica confirmada e rodada ampliada

O proprietário retornou os oito casos passed, stage complete, cleaned=true e nenhum
erro de limpeza, com hash `ac89a721…`; o JSON foi preservado em
[`fsverity-owner-passed.json`](../../../docs/evidence/assets/us5-identity/fsverity-owner-passed.json).
Isso confirma a rodada básica dessa revisão, sem transferir resultados aos casos novos.

Preparado `--extended`: imagem descartável de **512 MiB**, até uma fixture de 320 MiB
por vez, **20 casos** e **nove medições** (64 KiB, 16 MiB e 320 MiB, três repetições).
Acrescenta entradas inseguras, cancelamento antes de abrir/ENABLE, escritor aberto,
coleta de filho por cancelamento/timeout, troca de pai e descritores. Recursos: tempo
ENABLE+MEASURE e RSS/PSS antes/depois de habilitar, mmap/touch/unmap/liberação.

No terminal do proprietário, na raiz do ArP:

```bash
python3 scripts/poc/ai-fsverity-probe.py --directory "$PWD/docs/evidence/assets/us5-identity" --extended --interactive-setup > docs/evidence/assets/us5-identity/fsverity-extended-owner.json
```

O relatório fica no workspace; avisar quando terminar permite ao agente lê-lo sem colar
todo o JSON. Consultar status, stage, cleanupErrors e cleaned mesmo em falha.
Tetos experimentais: endereçamento 1,5 GiB, arquivo 512 MiB, 128 FDs e 45 s de CPU;
limites herdados inferiores são preservados. Não são orçamento aprovado de produção.

Quatro regressões locais passaram (geometria, ABI, sete recusas sem ioctl/vazamento,
coleta real de fixture nativa). A tentativa ampliada do agente permanece bloqueada no
Polkit, com limpeza. Os 20 casos montados e as nove medições ainda não executaram.

PSS é do supervisor Python: não inclui todo o cache do kernel/loop nem memória de CLI
real. mmap/touch intencionalmente pode elevar PSS proporcionalmente ao arquivo.
Cache não controlado; posix_fadvise é dica. Sem corrupção injetada ou garantia de
interrupção dentro de ENABLE. Cancelamento antes do ioctl e coleta são provas distintas.

### Resultado da rodada ampliada recebido

O relatório foi lido do workspace: **20 casos e nove medições passaram**, com hash
correspondente ao probe, repetições/digests consistentes e limpeza completa.
[Dados](../../../docs/evidence/assets/us5-identity/fsverity-extended-owner.json) ·
[resumo/verificações](../../../docs/evidence/assets/us5-identity/fsverity-extended-summary.json).
Não é necessário repetir a rodada sem mudança ou dúvida nova. T107 concluída no
recorte sintético. A proposta G1 revisada está na ADR 035; próximo passo é seu aceite,
seguido de T082–T092, não remover o bloqueio de geração. As limitações permanecem.

Inspeção adicional encontrou e desmontou duas fixtures antigas de 64 MiB com backing
apagado ainda montado. A revisão seguinte confere liberação por findmnt/sysfs, preserva
a imagem se continuar associada e evita agir sobre loop reutilizado. Seis regressões
locais passaram; rotina nova não foi repetida montada. A revisão da prova está arquivada.


## 7 · Melhorias posteriores de preferências · T108–T120

Executar somente após implementação priorizada; este roteiro não é resultado atual.
Usar fixtures Fedora e build sintético aprovado T094/G2, sem contas/chamadas reais.

1. Abrir registro v1 com provider/modelo conhecido, desconhecido e none. Confirmar
   seleção por teclado nas duas telas, padrão explícito e preservação do legado
   ausente no catálogo sem trocar silenciosamente. Testar migração no salvamento,
   Cancelar, erro/resultado incerto e coexistência dos escritores conforme T108.
2. Alternar idioma, coautoria, referência none/branch/task, descrição, emoji,
   Conventional Commits e limite. Salvar/reabrir; restaurar só altera formulário até
   salvar. Configuração não chama ferramenta nem transmite contexto.
3. Preparar staged e conferir prévia dos valores efetivos/origem e referência exata.
   Sem histórico anterior/unstaged. Projeto confiável pode ajustar estilo permitido,
   mas não ferramenta/modelo/coautoria/referência ou políticas globais.
4. Gerar com ambos os provedores falsos: verificar idioma solicitado no prompt e
   resposta conhecida, descrição/emoji/formato/identificação sem duplicação e limite
   final. Não alegar detectar automaticamente todo idioma a partir de mocks.
5. Resposta com trailer de IA conhecido, coautor humano, Signed-off-by e prosa sobre
   IA: remover só o trailer elegível quando checkbox marcado. Preservar demais casos
   e resultado quando desmarcado; não alterar histórico/Git config/rascunho manual.
6. Trocar preferência/modelo/catálogo/regras ou branch usada antes/durante geração;
   recusar saída obsoleta preservando edição. Testar HEAD destacado, identificador
   inválido/com controle, prefixos que não cabem, enum desconhecido e campos extras
   no IPC. Manter cancelamento/coleta/escopo de janela/workspace do portão existente.
7. Capturar prints em janela larga/estreita e validar labels, foco, Tab/Space/Enter,
   estado bloqueado e transferência manual ao formulário. Registrar comandos,
   aprovados/ignorados/falhas e limpeza; não clicar commit/Push para validar texto.

Comandos de base: cargo test --test ai_mock, cargo test --test ipc e Vitest de
ai-settings/ai-initial-setup/commit (usar flags offline/locked e caminhos da seção 1).
Adicionar filtros de testes novos após existirem; conferir contagem não zero. Desktop
somente com seleção estrita do build de fixture, sem seam no release.


## Execução concreta da fixture aprovada · T094–T096 · 31/12/2026

Pré-requisitos locais existentes: compilador C, Python/GI, Btrfs/cache compatível com
fs-verity, tauri-driver/WebKitWebDriver e wmctrl/X11. Sem instalar, montar ou alterar
features globais. O runner usa D-Bus privado e GDK_BACKEND=x11 para pedido nativo de
fechamento; não usar o namespace externo que conflita com a comparação Git.

```sh
python3 scripts/poc/us5-desktop-fixture/build-desktop.py
GTK_USE_PORTAL=1 dbus-run-session -- python3 scripts/poc/us5-desktop-fixture/run-desktop.py
```

O builder preserva o release e grava manifesto/hash próprios. O runner verifica a
variante, usa repositórios e perfil de demonstração e limpa seus dados. Saídas em
`docs/evidence/assets/us5-desktop/`. Não chamar wdio com build normal para reativar o
caso positivo; sem manifesto válido ele continua ignorado. Controle de pause/PID é
compilado no ELF falso e nunca recebe comando, código ou identidade de ferramenta.

Após migrar a rota antiga para cfg(test), as 19 regressões anteriores estão em:

```sh
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --lib services::ai_mock::legacy_tests -- --test-threads=1
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test ai_mock -- --test-threads=1
```

A segunda linha agora cobre dois contratos públicos. Não usar `services::ai_ --ignored`:
isso inclui o caso real ignorado e a pendência US4. Provas privadas autorizadas devem
selecionar estritamente `services::ai_tools::identity::tests::private_` e
`services::ai_mock::permit_tests::private_`, com worker normal recém-compilado e
filesystem privado conforme G1. Real_tool permanece ignorado sem G3.

Prova negativa de compilação: `cargo check --manifest-path src-tauri/Cargo.toml --offline
--locked --release --features us5-desktop-fixture` deve falhar especificamente com a
recusa de release, não apenas por erro alheio. Recompilar/inspecionar release normal
sem marcadores/endpoint informativo e manter teste desktop bloqueado/manual separado.
