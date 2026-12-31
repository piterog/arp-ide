# ADR 038 — Proposta de arquitetura e isolamento do JamirX

**Estado:** direção preliminar e preparação de provas aprovadas pelo proprietário em 24/12/2026; configuração final e implementação integrada aguardam aprovação complementar. Não implementada; nenhuma garantia demonstrada. **Data:** 2026-12-24. **Escopo:** primeiro piloto Fedora com mocks e fixtures sintéticas. Relacionada às [ADRs 036](036-jamirx-fixtures.md) e [037](037-proposta-constituicao-jamirx.md), [spec 010](../../specs/010-jamirx-avaliacao-interface/spec.md) e [matriz de ameaças](../../specs/010-jamirx-avaliacao-interface/quickstart.md).

## Problema

O JamirX deve enxergar e operar a interface do ArP como usuário, mas não pode alcançar a sessão cotidiana, dados reais, credenciais, código do ArP ou executar ações fora do cenário aprovado. O runner desktop atual não demonstra essa separação. O proprietário autorizou uma direção limitada a fixtures e aprovou a emenda constitucional; nenhuma escolha técnica ou prova foi aprovada por aquelas decisões.

## Alternativas consideradas

1. **Sessão gráfica descartável e namespaces Linux:** Bubblewrap, compositor Weston próprio e canal visual privado. Menor dependência de uma imagem de sistema completa; exige demonstrar os limites de kernel compartilhado, descritores, sockets, Wayland e captura/entrada.
2. **VM descartável:** fronteira adicional, mas requer ferramenta e imagem próprias, mais CPU, RAM, armazenamento, manutenção e provas do console. Manter como alternativa de projeto caso a primeira opção não atenda aos portões; mudança para VM exige decisão técnica e aprovação adequadas.
3. **Portal sobre a sessão cotidiana ou runner WebDriver existente:** recusados para o piloto. O primeiro não demonstra separação do desktop ou dados; o segundo usa acesso à WebView e não comprova avaliação visual por mouse/teclado.

A [evidência de candidatos](../evidence/014-jamirx-candidatos.md) descreve as fontes, os custos e as incertezas. Nenhuma alternativa foi validada neste ambiente.

Após a aprovação preliminar, a pesquisa do [canal visual](../evidence/018-jamirx-canal.md), a proposta de [fronteiras entre processos](../evidence/019-jamirx-fronteiras.md) e o [inventário de pacotes](../evidence/020-jamirx-pacotes.md) detalharam as lacunas para a decisão complementar. O backend candidato aparece em metadados locais, mas não está instalado; a atualidade do cache e a configuração em execução não foram comprovadas.

A [ADR 039](039-jamirx-configuracao.md) apresenta uma candidata de configuração complementar para revisão, ainda não aprovada nem demonstrada. As sondagens mínimas de namespaces registradas na evidência 020 não demonstram as barreiras da solução.

## Direção preliminar aprovada

Preparar uma **prova local limitada** usando Rust 1.92 / edição 2024 como candidato para o supervisor e contratos tipados, Bubblewrap como candidato para contenção e Weston como candidato para a sessão gráfica descartável. Investigar primeiro o backend RDP do Weston como canal de imagem e eventos de ponteiro/teclado dentro de um namespace de rede privado, com loopback sem acesso ao host ou à rede externa; o adaptador cliente deve aceitar somente o destino privado criado pelo supervisor e nunca um endereço arbitrário. A [documentação do Weston](https://wayland.pages.freedesktop.org/weston/toc/running-weston.html) e o [manual do backend RDP](https://manpages.debian.org/trixie/weston/weston-rdp.7.en.html) descrevem capacidades gerais; a presença do backend, a viabilidade de integração e a segurança da configuração Fedora ainda não foram demonstradas. A configuração exata do protocolo, biblioteca cliente, autenticação e proteção da conexão ainda precisa ser projetada e submetida a aprovação técnica complementar **antes de construir a implementação dependente ou executar provas que exijam essa configuração**. Se qualquer capacidade ou barreira não puder ser demonstrada, **parar**, registrar o bloqueio e retornar ao proprietário com alternativa, sem fallback para o desktop cotidiano.

O processo de teste opera somente sobre a interface da única instância de ArP iniciada na sessão dedicada, com fixture sintética; o avaliador recebe observações visuais e ações estruturadas de mouse/teclado, sem terminal, comando arbitrário ou acesso direto a IPC/DOM do ArP. O protótipo começa com avaliador simulado para demonstrar comportamento e falhas, não comprova a qualidade de uma avaliação crítica por modelo. Modelo, fornecedor e eventual envio externo não são escolhidos ou autorizados; qualquer envio de conteúdo permitido a fornecedor exige prévia e autorização explícita específica.

### Fronteiras ainda a especificar antes da aprovação técnica complementar

- Localização do supervisor, avaliador, validador, ArP, compositor e adaptador em relação aos namespaces e às identidades de conta; inventário de montagens, descritores, sockets e canais entre cada processo. Um supervisor com acesso ao host não constitui barreira para um avaliador que possa influenciar ações privilegiadas; a autoridade concedida deve ser mínima e demonstrável.
- Política de capacidades do validador: quais eventos e alvos são permitidos por cenário, como verificar alvo e foco, como recusar terminal, atalhos e diálogos fora do escopo e como impedir efeitos indiretos. A escolha deve ser provada negativamente; apenas pedir ao modelo que se comporte não é controle.
- Canal RDP e suas bibliotecas, autenticação/proteção, identidade verificável das pontas, configuração exata da sessão e prevenção de conexões externas, inclusive por processos da mesma conta. Não aprovar essa configuração enquanto não estiver especificada.
- Destino, permissões e isolamento de relatórios e capturas em relação à mesma conta, revisão/redação, limites de retenção, remoção de temporários e tratamento de falha de limpeza. A política precisa ser aprovada antes de provas que gerem evidências.

Se qualquer uma dessas fronteiras não puder ser definida, aprovada e demonstrada, a execução dependente permanece indisponível. A aprovação desta direção preliminar não preenche essas lacunas nem aprova implementação integrada.

### Política proposta

- **Raiz e dados:** montagem mínima do runtime e binário do ArP somente leitura; fixture descartável e áreas temporárias de execução em escrita; sem diretórios pessoais, código-fonte real, credenciais, chaves ou pontos de montagem do host além dos estritamente necessários e revisados. Testar todos os caminhos expostos, links, descritores, montagens e canais antes de confiar na política.
- **Sessão:** compositor, instância ArP e canal de controle privados, vinculados à execução. Não repassar os sockets do desktop cotidiano, D-Bus da sessão do usuário, cofre, agente SSH, clipboard do host ou diretórios XDG/HOME reais. O supervisor valida o alvo por identidade verificável; título, coordenada ou marcador visual isolados são insuficientes.
- **Processos e rede:** namespace de processos/rede, loopback privado, execução sem privilégios e capacidades extras, ambiente mínimo e descritores fechados. O namespace de rede não basta para bloquear sockets herdados ou IPC: provar os canais reais e recusar o que não for explicitamente necessário. O avaliador não recebe uma interface de linha de comando ou destino de rede configurável.
- **Controles externos ao modelo:** validador independente restringe ações ao cenário, à janela e à fixture verificados. Captura, revogação, perda de identidade/foco, excesso de limite ou comunicação inesperada impedem novas ações; cancelamento encerra e coleta os processos, indicando falhas e estado incerto.
- **Evidências:** guardar apenas conteúdo sintético revisto ou redigido; relatórios e capturas ficam fora da fixture, com permissões restritas, integridade e erros de gravação explícitos. Essas permissões não isolam outros processos da mesma conta; o mecanismo precisa proteger também essa fronteira.
- **Recursos iniciais propostos para o piloto:** uma execução, uma janela e fixture; até 10 minutos, 256 ações, 128 capturas e 64 MiB no total de evidências por execução. Ao atingir qualquer limite, interromper com estado explícito, sem truncamento silencioso. Estes valores são limites candidatos para revisão e medição em T009, não benchmarks ou resultados demonstrados; caso não possam ser impostos, falhar fechado.

## Caminhos propostos

A eventual mudança de caminhos exige atualizar a fila depois desta ADR aprovada; nenhum destes arquivos precisa existir antes da aprovação.

- `tools/jamirx/Cargo.toml` e `tools/jamirx/src/main.rs`: crate externa local e entrada do supervisor.
- `tools/jamirx/src/isolation.rs`, `tools/jamirx/src/session.rs` e `tools/jamirx/src/report.rs`: contenção/ciclo de vida, sessão/ações e registro. Os contratos devem ser tipados, com erros estruturados, limites e cancelamento; não expor shell genérico.
- `tools/jamirx/tests/isolation.rs`, `tools/jamirx/tests/session.rs` e `tools/jamirx/tests/report.rs`: provas sintéticas e testes de ciclo de vida, relatório e falhas.
- `fixtures/jamirx/`: projetos e repositórios sintéticos de demonstração; dados efetivos de cada execução residem em cópia descartável fora do repositório fonte.
- `docs/evidence/jamirx/`: relatórios locais revisados e redigidos, identificados como avaliações externas; capturas brutas e dados temporários não são versionados nem enviados. Definir retenção de temporários, descarte e proteção antes da execução; `docs/evidence/015-jamirx-isolamento.md` e `docs/evidence/016-jamirx-piloto.md` registram comandos, resultados e limitações.

O compositor Weston e um cliente/biblioteca RDP são dependências candidatas adicionais, não presentes ou comprovadas conforme T001–T002. Antes de instalar ou fixar versões, conferir disponibilidade para Fedora, licença, procedência, compatibilidade, manutenção e integridade; não instalar automaticamente em nome desta proposta. Usar componentes maduros e justificar cada dependência; não criar servidor HTTP, banco de dados ou serviço persistente do produto.

## Portões de validação

1. Após aprovação desta ADR, preparar provas e mecanismo candidato em ambiente descartável, sem executar o JamirX em piloto mutável antes de demonstrar os controles da constituição. Seguir a matriz T003 e usar somente sentinelas sintéticas; não ativar serviços na sessão cotidiana.
2. Provar indisponibilidade de dados e credenciais representados por sentinelas externas, isolamento de arquivos/processos/rede/sockets, identidade e revalidação, janela/foco incorretos, captura e entrada restritas, revogação, concorrência, limites, cancelamento, falhas e limpeza. Registrar condições e resultados, inclusive falhas e cenários não testados.
3. Medir e revisar os limites candidatos; alterações materiais desta arquitetura ou limites exigem aceite aplicável. Depois da implementação da integração efetiva, repetir as provas em T033 na configuração usada pelo cliente. Alterar mecanismo, sessão, componentes ou configuração relevante exige revalidar os controles afetados.
4. O proprietário escolhe a funcionalidade piloto após apresentação das opções disponíveis. T018 somente executa após as provas, a escolha e as autorizações aplicáveis. Nenhum relatório equivale ao aceite da 1.0.

## Consequências e riscos

Sessão Wayland/Weston/RDP, WebKitGTK, proteção de sockets, separação da conta e suporte a namespaces podem tornar a proposta inviável; QEMU/VM permanece alternativa para uma nova decisão. O kernel é compartilhado no caminho Bubblewrap, e isolamento de rede não isola por si só filesystem ou IPC. A integridade da janela, o conteúdo não confiável e a resistência do avaliador a instruções indevidas exigem controles independentes do modelo e provas específicas. Nenhuma medição, compatibilidade gráfica, instalação ou evidência de segurança foi executada por esta ADR.

## Aprovação registrada e próximo portão

O proprietário aprovou a **direção preliminar e a preparação das provas** descritas acima na conversa de 24/12/2026. A configuração detalhada, as fronteiras e a implementação integrada dependem de proposta e aprovação técnicas complementares. Esta aprovação não escolhe fluxo piloto, não autoriza envio externo, dados reais, publicação, alteração de credenciais ou execução do piloto antes das provas, nem significa que os controles já funcionem.
