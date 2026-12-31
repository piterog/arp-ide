# Plano proposto · piloto macOS Apple Silicon

**Estado:** planejamento para discussão; implementação e distribuição não iniciadas. **Data:** 21/12/2026.

## Objetivo

Preparar uma versão do ArP para um colega testar toda a experiência disponível no Fedora em Mac Apple Silicon com macOS atualizado e relatar sua experiência. O proprietário informou que não possui conta Apple Developer, prefere usar GitHub e, em 22/12/2026, autorizou pré-release pública no repositório existente. A preparação de ferramentas não deve depender de uma instalação prévia pelo colega. Fedora continua sendo a plataforma principal. O piloto não equivale a suporte geral ao macOS nem à conclusão do MVP.

## Diagnóstico do repositório

- Um DMG sozinho não resolve a portabilidade: [serviços](../../src-tauri/src/services/mod.rs) como Git, busca, explorador, sessão e confiança são condicionados a Linux, enquanto o IPC os utiliza. O diagnóstico macOS falhou com 67 erros, conforme [evidência](../evidence/007-diagnostico-macos.md).
- [Resolução segura de caminhos](../../src-tauri/src/security/paths.rs) retorna `ResolutionUnavailable` fora do Linux. O Linux usa `openat2`, descritores e `/proc`; não se deve substituí-los por concatenação ou canonicalização isolada sem análise de corridas.
- A [comparação e o histórico Git](../modules/GIT.md) dependem de isolamento Linux, incluindo Landlock e snapshots. Não afirmar isolamento equivalente no Mac sem projeto e testes próprios. Terminal, descoberta de ferramentas e encerramento de processos também precisam de revisão; o [supervisor LSP](../SECURITY.md) de morte abrupta é específico do Linux.
- A configuração Tauri atual tem `bundle.active: false` e só declara ícone PNG. App bundle, ícone macOS, identificador de distribuição e DMG são trabalho futuro, não recursos validados.
- Credenciais/cofre, diretórios de dados, permissões, atalhos com Command e layout WebKit devem ser avaliados no Mac. `PATH` do aplicativo gráfico pode diferir do shell; Git, PHP e Phpactor não devem ser considerados disponíveis sem detecção verificável.

## Etapas propostas para o piloto completo

1. **Marco de viabilidade:** workflow de diagnóstico [007](../../specs/007-diagnostico-macos/plan.md) executado no GitHub; `cargo check` falhou com erros de portabilidade. A [evidência](../evidence/007-diagnostico-macos.md) registra o trecho recebido e os metadados ainda ausentes. Preservar execução Fedora e limites de segurança.
2. **Base:** abrir o app e pasta de demonstração, navegar, editar e salvar com proteção definida e validada para macOS; portar sessão, confiança, busca e recuperação. Recursos ainda não portados ficam indisponíveis com motivo durante o desenvolvimento.
3. **Experiência completa:** portar e validar terminal, PHP/LSP, Git e IA, além de menus, atalhos, preferências e múltiplas janelas já disponíveis no Fedora. Cada capacidade depende de suas próprias garantias de segurança e testes; limitações de ferramentas externas devem ser visíveis.
4. **Pacote para pré-release:** depois de validação, gerar `.app` em `.dmg` para `aarch64-apple-darwin` com GitHub Actions, identificar commit, versão, arquitetura e checksum SHA-256 e disponibilizar em pré-release pública, conforme escolha do proprietário. Conferir licenças, conteúdo e segurança antes de publicar.
5. **Piloto:** instalar no Mac real, usar fixture/cópia com backup, testar modo restrito, edição, busca, recuperação, terminal, PHP, Git e fluxos de IA disponíveis, registrar versão do macOS, permissões, falhas e feedback. Testar instalação e fluxo Gatekeeper na máquina do colega, não inferir sucesso a partir do runner. Chamadas reais de IA exigem autorização específica e conteúdo sintético.

## Ferramentas e preparação do colega

O objetivo é uma instalação que funcione sem o colega precisar preparar Git, PHP ou Phpactor manualmente. Na definição técnica, avaliar incluir versões compatíveis no bundle ou preparar componentes pelo próprio fluxo do ArP, com validação de integridade, licenças, arquiteturas e atualizações; não instalar nem baixar componentes silenciosamente. Validar subprocessos, tamanho, PATH da aplicação gráfica e permissões em Mac real. Se algum componente não puder ser incluído, apresentar alternativas explícitas ao proprietário antes de definir o piloto como completo.

A [pesquisa inicial sobre distribuição do Git](../evidence/010-macos-git-distribuicao.md) compara build próprio, pacote de terceiros e Git preexistente; nenhuma alternativa foi implementada ou escolhida como final.

O [experimento de Git incluído no XPC](../evidence/011-macos-git-empacotado.md) compilou uma configuração reduzida no runner macOS e passou no teste com bundle sintético; o experimento não habilita HTTPS nem distribuição.

Terminal depende de um shell disponível no macOS. As funções de IA atuais dependem de ferramenta compatível e conta autenticada do usuário: investigar uma experiência de configuração guiada, sem distribuir credenciais, presumir contas ou enviar conteúdo automaticamente. O acesso à internet e serviços externos, custos eventuais e autenticação permanecem condições a esclarecer para as funções que os exigem.

## Assinatura e distribuição

Sem Apple Developer Program, o pacote não terá Developer ID nem notarização. Pode haver bloqueio ou aviso do Gatekeeper; o fluxo disponível depende da versão e políticas do Mac. A Apple descreve a possibilidade de autorizar um aplicativo individual em Privacidade e Segurança após tentativa de abertura, quando disponível; isso é decisão informada do usuário e não deve implicar desligar a proteção do sistema. O teste só prossegue se o colega aceitar as condições e puder usar a máquina para esse fim. [Apple: abrir apps com segurança](https://support.apple.com/en-us/102445).

Alternativa para uma distribuição mais simples no futuro: assinatura Developer ID e notarização; isso exigiria adesão paga, credenciais de assinatura e envio à Apple para notarização. Essa alternativa requer decisão e autorização próprias. [Apple Developer](https://developer.apple.com/programs/) · [Tauri: assinatura](https://v2.tauri.app/distribute/sign/macos/).

GitHub oferece runners ARM64 macOS. Em repositórios privados, computação e armazenamento usam cotas da conta e podem gerar cobrança; verificar plano, limites e disponibilidade antes de executar. O workflow deve usar menor privilégio, versões de ações fixadas por commit, prazo, retenção limitada e nenhuma credencial Apple. Em 22/12/2026, a API pública do GitHub informou `piterog/arp-ide` como **público**; o proprietário escolheu pré-release pública quando o pacote estiver validado. [Runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [Cobrança](https://docs.github.com/en/billing/concepts/product-billing/github-actions) · [Artefatos](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts).

## Segurança, decisão e aceite

A [ADR 026](../decisions/026-piloto-macos.md) foi aprovada em 21/12/2026 e prevê resolução por descritores e investigação de auxiliar Git com XPC. O [primeiro experimento](../evidence/008-macos-descritores.md) passou no Fedora e no runner macOS; dois cenários demonstram limites que continuam abertos. Antes de habilitar operações privilegiadas, os mecanismos concretos precisam ser demonstrados em Mac real. Se uma garantia necessária não puder ser demonstrada, manter a função indisponível com erro explícito. Não expor shell genérico, remover a necessidade de confiança ou substituir isolamento por suposições.

Aceite proposto: regressões Fedora pertinentes passam; testes macOS cobrem IPC, autorização por janela, travessia/symlinks, corridas relevantes, salvamento e alterações externas; build ARM64 e pacote são reproduzíveis; instalação e cada fluxo da experiência existente passam em Mac real, incluindo editor, busca, sessão, terminal, linguagem, Git e IA com mock e eventuais chamadas reais autorizadas; limitações e resultados são registrados. Um recurso que não passar permanece pendente, sem declarar paridade completa. Mac sem acesso real impede afirmar validação gráfica ou de instalação.

## Decisões em aberto

- Registrar a versão exata do macOS durante o teste; o proprietário informou que o sistema está atualizado. Identificar a conta GitHub do colega quando chegar a hora de conceder o acesso autorizado.
- Decidir e validar distribuição, licenças e versões das ferramentas necessárias, incluindo a experiência de autenticação de IA sem credenciais prévias presumidas.
- Comprovar as primitivas e os limites da [ADR 026](../decisions/026-piloto-macos.md) antes de habilitar operações de arquivos e isolamento Git.
- Disponibilidade do colega para instalação/testes e limites de consumo do Actions. Não enviar mensagens ao colega sem instrução explícita nem publicar a pré-release antes das validações.

## Entregas propostas

Spec e ADR de portabilidade; teste de compilação macOS; adaptações incrementais com regressões; workflow e DMG; roteiro de instalação, coleta de feedback e remoção; evidência de teste real. A experiência completa é o objetivo; a ordem e as soluções técnicas dependem das decisões acima.
