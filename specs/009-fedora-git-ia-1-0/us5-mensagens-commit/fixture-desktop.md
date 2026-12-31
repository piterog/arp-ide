# Separação da fixture desktop · proposta T093 · 31/12/2026

**Estado:** separação aprovada pelo proprietário em 31/12/2026 (“Aprovo”).
T093 concluída; T094 ainda não implementada/exposta. G1 aprovado cobre o mecanismo.
Não autoriza CLI real, chamada de rede, instalação ou mudança de credenciais.

## O que já está demonstrado

Os testes unitários Rust compilam registros/locator sintéticos exclusivamente em
`cfg(test)`, com escopo restaurado ao terminar e sem alterar o validador. Aplicações
normais, inclusive debug, não compilam esse código. As provas privadas usam ELF
nativo sintético e o worker real de aquisição, parser, coleta, consentimento e contexto.
Os testes de serviço não substituem a execução de `ai_start` pela janela Tauri.
T085 permanece aberta até a matriz pelo comando completo em T094/T095.

## Build proposto

1. Feature Cargo explícita `us5-desktop-fixture`, desativada por padrão. `build.rs`
   recusa perfis diferentes de debug, inclusive release com assertions habilitadas;
   `compile_error` também recusa compilação sem debug assertions. Não é um app que
   apenas esconde a configuração. O release padrão mantém política de produção vazia.
2. Compilar com alvo/diretório separados, sem substituir `target/release/arp-poc`.
   Configuração Tauri de teste usa identificador e título próprios, frontend local
   compilado e indicação visível de fixture. Não é um modo selecionado por IPC,
   preferência de projeto ou variável de ambiente da aplicação.
3. Embutir dois executáveis ELF sintéticos de fonte local conhecida (Claude/Codex),
   suas identidades e registros gerados no build de teste. Pré-requisitos existentes:
   compilador C/Python/Fedora; falhar explicitamente se ausentes, sem instalar nada.
   Digest fs-verity calculado somente em arquivo temporário privado em filesystem
   já compatível. Nunca habilitar feature de volume ou proteger ferramenta da conta.
4. O app de fixture materializa somente esses bytes embutidos em estado privado.
   Descoberta no build de teste aponta exclusivamente para eles: sem fallback para
   Claude/Codex reais, mesmo que estejam no PATH. Não aceitar manifest, digest,
   caminho, flags ou registros fornecidos pelo frontend/projeto/ambiente em runtime.
5. Pipeline idêntico ao normal: resolução, cópia limitada, arquivo anônimo fs-verity,
   comparação da identidade antes de --version, parser, token/seleção/confiança,
   mesmo descritor, cancelamento, limites e coleta. Nenhum retorno antecipado de
   validated=true ou aceitação somente por texto de versão.

## Comportamento das ferramentas falsas

Código C local recebe os argumentos normais e stdin. Responde com JSON sintético,
sem sockets, downloads, shell, plugins ou chamadas a serviços. Claude usa envelope
stdout; Codex respeita o arquivo de saída criado pelo backend. Versão artificial
1.2.3 é identificada como fixture, nunca qualificação de uma versão instalada.

Para pausar/coletar processos, um diretório de controle privado e seus nomes fixos
ficam associados ao build e registrados no manifesto do harness; são dados de teste,
nunca código/comando. O harness pode criar flags conhecidas e observar PIDs. A
aplicação não recebe override de política/caminho por esse canal. Testes de alteração
de identidade continuam recusando execução antes de --version.

Os helpers antigos que constroem `AiTool` por pathname devem ficar exclusivamente
em `cfg(test)`/testes internos, preservando suas regressões de formato/redação/flags.
Não distribuir essa rota como mecanismo alternativo à geração validada. Registrar
eventual migração dos testes sem perder casos ou reativar teste real ignorado.

## Seleção e isolamento do executor

- WDIO aceita o build dedicado somente após conferir manifesto/hash, localização
  esperada e marcador da variante. Sem autoescolha de outro binário em caso de erro.
- HOME/XDG e controle em pasta nova 0700 sobre filesystem compatível, fora do projeto
  e das preferências/credenciais reais. `/tmp` tmpfs não serve ao cache fs-verity;
  não montar um volume para contornar isso. Portal seleciona só o repositório demo.
- Manter isolamento Git interno. Usar sessão gráfica/D-Bus privada já disponível;
  não repetir o namespace externo incompatível com comparação Git documentado.
- Registrar hashes dos builds normal e dedicado; demonstrar que o normal permanece
  bloqueado para registros sintéticos e que a variante fixture não compila em release.
- Limpar somente perfis/artefatos próprios, coletar todos os filhos e conferir
  descritores/ausência de montagens temporárias. Falha de limpeza permanece erro.

## Matriz após aceite

Executar `ai_start` real: preview/Generate, metadados visíveis, token ausente/alterado/
consumido, dono/workspace divergentes, provedor/modelo diferentes, confiança revogada
e reatribuída, descarte, fechamento, alteração de índice/regras durante a resposta e
resultado tardio. Ambos os provedores falsos devem ser pausados/cancelados e coletados,
mantendo outro workspace utilizável. Release normal mantém edição manual e recusa IA.

Reativar o teste desktop de geração somente sob a seleção estrita da variante. Esses
resultados fecham G2/T085/T094–T096 no escopo offline; não aprovam G3/G4 ou US5 final.

## Aceite solicitado

Aprovar esta separação para implementar T094 e expor/executar a fixture desktop.
Antes do aceite, manter somente os testes unitários privados já autorizados pelo G1
e o desenho. A exigência está na T093 da fila canônica, não é uma aprovação nova de G1.


## Aceite recebido · 31/12/2026

O proprietário aprovou a separação e pediu, antes de continuar o desenvolvimento,
explicação e prints do estado atual. Essa apresentação usa o release normal com
repositório/perfil privados de demonstração, sem habilitar geração sintética ou real.
Aprovação autoriza T094/T095; sua implementação aguarda a apresentação solicitada.


## Implementação e provas · T094/T095 · 31/12/2026

Feature `us5-desktop-fixture` sem ativação padrão. `build.rs` rejeita PROFILE diferente
de debug antes de compilar fixtures; lib.rs também rejeita ausência de debug assertions.
Tauri usa configuração/identificador próprios e assets locais com badge fixo “FIXTURE
US5 · offline”. Build em target/us5-desktop-fixture, cópia dedicada arp-us5-fixture;
o release normal não é substituído. Python/C locais produzem dois ELF e fingerprints
fs-verity em arquivo anônimo privado, sem executar candidatos reais nem montar volume.

`desktop_fixture.rs` só compila nessa feature: bytes/registros/origem/revisão e raiz de
controle são embutidos pelo build. App materializa/verifica apenas esses bytes e
recusa perfil HOME/XDG divergente do dedicado. Descoberta aponta só para os artefatos
embutidos, sem fallback ao PATH real. `ToolPolicy::production()` segue vazio; seleção
de política corrente só compila a variante dedicada ou a injeção unitária cfg(test).
Helpers AiTool/draft/generate por caminho agora são cfg(test), com 19 regressões e
dois casos ignorados preservados em ai_mock/legacy_tests.rs, sem rota alternativa no app.

Manifesto é seleção do harness, não entrada de política da aplicação. WDIO confere
campos/variante, caminho dedicado, permissões, hash e marcador, e cruza root/buildId
com a informação compilada do binário. Remove variáveis de seleção de fixture e
injeção unitária do ambiente do app. Só o build dedicado tem o modo informativo
interno; ele não recebe caminhos, comandos ou registros. Perfil privado é removido
após sessão; artefatos pequenos conhecidos do build são identificados separadamente.

Primeira matriz completa: dois testes desktop aprovados e 32 verificações de IPC,
16 por provedor. O caso de release bloqueado é ignorado somente nessa variante;
deve rodar separadamente no release. Coletores confirmam PID encerrado, ausência de
resposta utilizável e outro workspace respondendo. Dados em
[desktop-result.json](../../../docs/evidence/assets/us5-desktop/desktop-result.json).

Ajustes do harness preservados nas tentativas: descarte explícito após cada cenário
para respeitar quatro prévias/workspace; fechamento nativo por wmctrl/X11, conferindo
PID do app e XID novo único. WebDriver close encerra página WebKit diretamente e não
é prova do evento Tauri CloseRequested. Esse caminho não validou coleta e não foi
contado como sucesso; o pedido nativo subsequente passou. Nada ampliou capabilities
ou adicionou comando de teste ao IPC da aplicação.
