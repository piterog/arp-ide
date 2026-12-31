# ADR 026 · Portabilidade segura para piloto macOS Apple Silicon

**Estado:** direção aprovada pelo proprietário em 21/12/2026; mecanismos de produção ainda não implementados nem validados no macOS.

## Contexto

O proprietário quer testar no Mac Apple Silicon atualizado a experiência existente no Fedora, sem exigir instalação manual prévia de ferramentas. Em 22/12/2026 escolheu disponibilizar o pacote validado em pré-release pública no GitHub. O [diagnóstico](../evidence/007-diagnostico-macos.md) chegou ao código e falhou com 67 erros, sobretudo módulos e dependências específicos de Linux. O objetivo desta ADR é definir a direção e os portões de implementação, não afirmar equivalência de segurança sem evidência.

## Direção aprovada

Manter a arquitetura Tauri/Rust/Vue e os contratos tipados; implementar suporte macOS por capacidade, preservando a implementação e os testes Linux. Nenhum endpoint privilegiado passa a executar comandos ou acessar caminhos arbitrários escolhidos pela WebView. Cada capacidade permanece indisponível até passar seus critérios; não retirar `cfg` nem adicionar dependências apenas para silenciar erros de compilação.

### 1. Raiz, leitura e escrita

Construir uma implementação `WorkspaceRoot` para macOS na mesma fronteira de [paths.rs](../../src-tauri/src/security/paths.rs), sem mudar os contratos de janela, identidade, geração de confiança e revisão. Ao abrir um projeto, validar seleção e fixar descritor de diretório; para cada componente relativo, recusar caminho absoluto, `..`, componentes inválidos e links simbólicos, percorrendo por `openat` com `O_NOFOLLOW` e `O_DIRECTORY` quando aplicável. Usar `fstat` no descritor aberto para conferir tipo, dispositivo e identidade; ler arquivos regulares pelo mesmo descritor, com limites existentes e sem reabrir pelo nome.

Antes de habilitar a escrita, demonstrar em Mac real como lidar com substituição e renomeação concorrente dos ancestrais, pontos de montagem e ACLs. Comparar `st_dev` pode detectar algumas travessias de sistema de arquivos, mas **não é garantia geral equivalente a `RESOLVE_NO_XDEV`**, inclusive para montagens do mesmo dispositivo. A fixação de descritores não prova que uma pasta não foi movida para fora da raiz após aberta. Enquanto esses casos não tiverem mecanismo e limites documentados e aceitos, manter escrita e operações afetadas indisponíveis. Abertura do destino deve evitar bloqueio em FIFO ou dispositivos e validar que o handle efetivamente aberto é regular.

Para salvamento, a proposta é criar temporário exclusivo no diretório pai fixado, preservar as propriedades necessárias, escrever e sincronizar, revalidar revisão e identidade e usar substituição atômica por operação relativa ao descritor; reportar falhas de sincronização e limpeza. Investigar explicitamente ACLs, atributos estendidos, permissões e garantias de durabilidade em APFS; não prometer preservação ou atomicidade superiores às demonstradas. A verificação de revisão antes da troca não elimina uma corrida com outro escritor entre comparação e substituição; registrar e testar esse limite, conforme [ADR 003](003-safe-file-revisions.md). Tratamento de hardlinks, case folding e normalização Unicode deve ser declarado e testado antes de liberação.

A documentação da Apple recomenda descritores, `O_NOFOLLOW`, `fstat` e criação exclusiva para reduzir corridas; cada um cobre parte do problema, não o percurso inteiro. [Apple: operações seguras de arquivo](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html).

### 2. Isolamento de leitura Git

Preservar as garantias das [ADRs 009 e 010](010-git-isolation.md) para comparação e histórico: snapshot privado limitado, componentes e formatos suportados validados, recusa de alternates e links, ambiente e argumentos restritos, limites, cancelamento e verificações de obsolescência. Não executar Git contra o repositório original como fallback quando a cópia ou contenção falhar.

Investigar um **serviço auxiliar XPC com sandbox próprio** que receba apenas capacidades e dados necessários para a leitura do snapshot, sem acesso amplo à pasta do usuário, e avaliar se o Git e seus recursos necessários podem operar sob essas restrições. Antes de adotá-lo, demonstrar assinatura e execução de helper no pacote de teste sem Developer ID, concessão explícita de acesso ao snapshot, disponibilidade de runtime, negação de leitura de sentinelas e escrita fora do permitido, controle de rede, fechamento de descritores e limpeza. São hipóteses a verificar, não capacidades já comprovadas.

A Apple recomenda XPC para separação de privilégios e informa que um processo filho herda apenas direitos estáticos do sandbox do pai, não automaticamente concessões posteriores do seletor. [Apple: herança de sandbox](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html). Não assumir que App Sandbox, XPC ou `sandbox-exec` substituem Landlock automaticamente. Se o protótipo não comprovar os requisitos, manter comparação/histórico indisponíveis e submeter alternativa concreta à aprovação; não reduzir a proteção para completar o piloto.

### 3. Demais capacidades

| Área                             | Adaptação proposta                                                                                                                                    | Critério de liberação                                                                                                                         |
| -------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| IPC e módulos                    | Selecionar implementações por plataforma; capacidades ausentes retornam erro estruturado e permanecem desativadas.                                    | Contratos, ACL e isolamento por janela preservados; sem endpoint genérico.                                                                    |
| Explorador e busca               | Usar a raiz e o percurso seguro de macOS, manter filtros, cancelamento e limites.                                                                     | Testes de links, montagens, concorrência e sentinelas passam no Mac.                                                                          |
| Sessão, preferências e confiança | Diretório privado de aplicação, persistência atômica e validação de dono, modo, formato e identidade.                                                 | Permissões e isolamento entre projetos/janelas testados no Mac; sem salvar credenciais.                                                       |
| Terminal e processos             | Adaptar cwd e obtenção de processos que hoje usam `/proc`, mantendo IDs, grupos, cancelamento e encerramento.                                         | Testes de processos residuais, revogação, duas janelas e encerramento normal; diferença em morte abrupta explicitada. Terminal não é sandbox. |
| PHP/LSP                          | Adaptar ciclo de vida e detecção de runtime; substituir a garantia de supervisor Linux somente por solução verificada.                                | Edição, diagnóstico, definição, referências, cancelamento, isolamento e fechamento testados.                                                  |
| Credenciais                      | Avaliar Keychain por biblioteca nativa madura, com falha segura e sem fallback em texto claro.                                                        | Probe com item fictício, limpeza e indisponibilidade testados; sem mexer em credenciais reais.                                                |
| IA                               | Preservar consentimento, preview, limites, cancelamento e ferramentas de conta; planejar configuração guiada sem empacotar credenciais.               | Mock local primeiro; chamadas reais apenas com autorização e conteúdo sintético.                                                              |
| Ferramentas                      | Avaliar empacotar Git, PHP e Phpactor ou fluxo de instalação assistida; fixar versões, verificar licenças e integridade e não baixar silenciosamente. | Funcionamento sem preparação manual prévia, ou alternativa aprovada explicitamente se inviável.                                               |
| Interface e pacote               | Validar WKWebView, atalhos Command, seletor, múltiplas janelas; produzir DMG ARM64 via Actions para pré-release pública após validação.               | Testes em Mac real e documentação de Gatekeeper, remoção e limitações; sem presumir assinatura/notarização.                                   |

### 4. Sequência e critérios verificáveis

1. Preparar fixtures e testes macOS reproduzíveis; manter Fedora verde. Separar verificação de compilação de validação funcional.
2. Prototipar, em dados descartáveis, percurso de diretórios e demonstrar limites em renomeações, montagem, links e arquivos especiais; registrar primitivas e comportamento observado antes de habilitar leitura/escrita.
3. Prototipar contenção do auxiliar Git e verificar os portões acima. Documentar riscos residuais, alternativas e custos; uma falha bloqueia o recurso afetado.
4. Portar progressivamente os demais serviços e integrar somente após testes de segurança e contratos. Corrigir os erros de compilação observados junto com as implementações reais, sem stubs que aparentem sucesso.
5. Montar distribuição e roteiro para Mac, exercitar todos os fluxos do piloto em máquina real e registrar limitações e feedback. A versão exata do macOS do colega será anotada no teste.

Testes incluem: traversal e symlinks em cada componente; substituição e movimentação concorrente de pais e arquivo; monta/desmonta quando o ambiente permitir; FIFO/dispositivo; hardlinks; caminhos ambíguos; preservação de bytes, modo, ACL e atributos suportados; erro de gravação/sincronização; recuperação; revogação e janelas distintas; índice e objetos Git adversos; tentativas de acesso a sentinelas externas; cancelamento e processos órfãos. Registrar o que o ambiente não permitir testar. Não usar projetos reais antes de validação e backup autorizado.

### Avaliação do Keychain para T028

Uma candidata para o adaptador Rust é a crate [`security-framework` 3.7.0](https://docs.rs/crate/security-framework/3.7.0), que usa o Security.framework do sistema para acessar itens do Keychain. A versão examinada declara Rust mínimo 1.85 e licença `MIT OR Apache-2.0` em seu [manifesto publicado](https://docs.rs/crate/security-framework/3.7.0/source/Cargo.toml); verificar também as licenças das dependências transitivas e compatibilidade com a toolchain efetiva antes de fixar qualquer versão. Esta avaliação não adiciona a crate nem confirma que a versão será incluída no pacote. Origem, versão, integridade, arquitetura e dependências devem constar no manifesto de procedência antes da distribuição.

A proposta para o probe é criar item fictício identificado por um nome único de serviço e conta, ler e comparar seu valor e tentar removê-lo mesmo após erro de leitura. O código deve reportar falha de limpeza separadamente e nunca registrar o valor ou expor identificadores internos ao frontend. A Apple alerta que atributos de busca e de unicidade podem diferir e que o acesso a material de um item pode falhar com `errSecInteractionNotAllowed` quando indisponível ([orientações SecItem](https://developer.apple.com/forums/thread/724013)); por isso item ausente, acesso negado, cofre bloqueado e falha de limpeza não devem ser confundidos com sucesso. Os detalhes de mapeamento dos erros e do prompt de acesso ainda exigem teste no macOS, inclusive com o aplicativo de teste assinado ad hoc.

O adaptador deve executar chamadas potencialmente bloqueantes fora da thread da interface, manter o estado de indisponibilidade explícito e jamais recorrer a arquivo de texto claro. Um probe real deve usar apenas item fictício, sem acessar credenciais do usuário; criação, leitura, limpeza, cofre bloqueado e persistência de acesso entre versões do app continuam por validar em T029–T030. O consentimento para uso de IA permanece separado da disponibilidade do cofre.

## Alternativas e consequências

- `canonicalize` seguido de abertura por nome é rejeitado como proteção única, pois deixa janela de troca concorrente.
- Usar `st_dev` ou um snapshot sanitizado como única sandbox é insuficiente para afirmar equivalência às restrições Linux.
- Biblioteca Git madura pode ser avaliada se oferecer suporte e garantias demonstráveis, mas adiciona dependência e superfície de formatos; não é considerada solução segura por padrão.
- App Sandbox global pode restringir shell, ferramentas e acesso concedido pelo seletor; sua viabilidade deve ser medida antes de adotá-lo. Um helper XPC também exige protótipo real antes de assumir que funciona em distribuição sem Developer ID.
- A experiência completa não tem prazo ou paridade garantidos até a validação. Ausência de Mac real, restrições de assinatura ou inexistência de mecanismo suficiente bloqueiam a capacidade afetada, sem fallback inseguro.

## Aprovação e limites

O proprietário aprovou esta direção e autorizou sua execução. Isso **não equivale à comprovação das garantias nem aprova redução de segurança**. Cada mecanismo ainda indefinido, em especial contenção Git e casos de movimentação concorrente, precisa de desenho concreto e aceite antes de ser habilitado. O piloto sem Developer ID e notarização continua sujeito às políticas do macOS. Resultados do primeiro experimento de descritores estão em [evidência 008](../evidence/008-macos-descritores.md).
