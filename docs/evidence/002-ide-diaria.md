# IDE diária no Fedora · 15/12/2026

[Plano](../../specs/002-ide-diaria/plan.md) · [Fila](../../specs/002-ide-diaria/tasks.md) · [Atalhos](../modules/EDITOR-WORKSPACE.md) · [Captura do aplicativo](002-workbench.png)

Versão local no Fedora 45 com as ADRs 014, 015 e 016 aprovadas e integradas. A [PoC foi aceita](../poc/decision.md). O piloto pessoal começou em 16/12/2026; veja o relato posterior ao final deste documento.

## O que foi demonstrado

Os testes desktop usam Tauri compilado em release, WebKitWebDriver, perfil temporário, repositório descartável, rede isolada e portal de seleção simulado. O portal fornece a pasta. A aplicação abre os arquivos, salva e executa os serviços reais.

| Roteiro                                                                  | Resultado observado                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Editor e Git](../../tests/desktop/workbench.spec.ts)                    | Editar A, buscar B por conteúdo e salvar B com Ctrl+S preservou A em memória e no disco. O botão de fechar o projeto exibiu o bloqueio. Ctrl+P voltou a A, que foi salvo com BOM e CRLF. A fonte passou de 14 para 18 px e voltou ao padrão. A seleção lateral abriu a comparação. Retiramos o .env fictício do índice antes da revisão. Ao conferir o commit local com Git, o único arquivo foi src/change.php na versão do índice, sem a edição posterior de B. |
| [PHP](../../tests/desktop/language-channel.spec.ts)                      | Com Phpactor 2026.11.22.0 e o exemplo Composer de PHP 8.2, definição abriu src/Greeting.php a partir de examples/first.php. O retorno reativou a origem, a consulta de referências incluiu o exemplo e o erro de sintaxe de broken.php recebeu diagnóstico. Ctrl+P encontrou Greeting.php e abriu examples/first.php pelo nome.                                                                                                                                   |
| [Terminal e comparação](../../tests/desktop/terminal-comparison.spec.ts) | A comparação manual mostrou os dois caminhos. A saída de php -v continuou visível após recolher e reabrir o painel. Duas sessões foram abertas explicitamente.                                                                                                                                                                                                                                                                                                    |

[Criação e sessão](../../tests/desktop/session.spec.ts) passaram no percurso A → B → A → A. A árvore abriu o arquivo real na outra demonstração. O editor criou work/Test.php em A, salvou uma edição e recusou recriar o nome sem alterar os bytes. B manteve fonte de 18 px, sem as abas nem a largura de A. A voltou com largura de 260 px, duas abas, apenas uma carregada e confiança desativada. Esquecer a sessão impediu a próxima restauração. [Captura](002-project.png).

O fechamento foi verificado pelo botão do aplicativo e pelo registro nativo em Rust. O botão do gerenciador de janelas não foi testado nesta rodada.

## Verificações e correções

O binário local desta rodada tem SHA-256 `cb8b6a732ee8fc84d7f1fef80cafbc2caec0abcb6b406ee4404fda0874d2eddc`. No desktop, Ctrl+E reabriu a aba de A pelo histórico com a edição salva e a lista foi limpa sem fechar os arquivos. A preservação da posição e o isolamento por editor também têm regressão de componente. O histórico de até 32 arquivos termina ao fechar o projeto.

Três agentes trabalharam em paralelo. Layout e abertura rápida usaram GPT-6.2 Sol com esforço médio. Explorador, Git e terminal usaram GPT-6.2 Sol com esforço alto. Editor e análise PHP usaram GPT-6.3 Astra com esforço alto. O coordenador fez a integração, as preferências e as demonstrações.

- Frontend com 90 testes aprovados em 21 arquivos. Um teste anterior de clipboard, IME e atalhos nativos segue como pendência. Tipagem, ESLint e Prettier passaram.
- Rust passou nas três seleções focadas. Foram 11 testes do serviço de linguagem, 11 de workspace e 8 de terminal. Formatação e Clippy da biblioteca e do teste de terminal passaram.
- O primeiro build detectou um erro no evento de fechar a revisão do Git. A ação foi movida para uma função. O primeiro teste do bloqueio de fechamento excedeu o prazo ao ler o rodapé completo. O teste agora consulta o aviso específico da interface.
- Uma repetição do roteiro de terminal não voltou à tela inicial após fechar uma aba e o projeto em sequência. A revisão encontrou uma corrida possível entre a captura dos IDs e a busca da sessão. O serviço passou a reter as sessões da janela até confirmar o encerramento e a compartilhar o resultado bem-sucedido. A regressão Rust e o roteiro gráfico passaram sem introduzir espera entre os cliques.
- Na repetição com recentes, uma consulta à definição de Greeting excedeu o prazo. O teste passou a registrar uma resposta vazia e repetir uma vez nesse caso. A execução seguinte passou de primeira no mesmo binário. A indexação inicial do Phpactor pode atrasar resultados, mas a causa desse episódio não foi confirmada.
- O jsdom avisou sobre Canvas indisponível no xterm. O terminal foi verificado no WebView real. Vite sinalizou pacotes grandes do Monaco e LSP. O ambiente isolado registrou avisos de acessibilidade e montagem virtual e recusas transitórias na partida do WebDriver.

- No explorador, o botão de comparação deslocava a linha durante o clique e o destino após criar podia mudar para a primeira pasta. Corrigidos posicionamento e seleção após atualizar o pai. Ambos os percursos passaram depois.
- A nova rodada Rust passou em 3 testes de explorador, 15 de busca, 4 de sessão e 6 de IPC. Clippy com todos os alvos e formatação passaram. A suíte Rust completa foi interrompida com código 143 durante a execução do ambiente.
- A auditoria online do npm detectou 12 alertas moderados no WebdriverIO, sem alertas em produção. A substituição de css-what por 8.1.0 no cheerio-select 2.1.0 foi verificada com seletores e repetição do fluxo desktop de edição e Git. npm audit passou com zero alertas. Cargo audit examinou 486 dependências e retornou um aviso de manutenção de chrono 0.4.45, sem caminho ativo na consulta cargo tree -i chrono.

## Fechamento da T024 e verificação de arpi em 16/12/2026

O SHA-256 do executável dos quatro roteiros acima foi conferido novamente. A execução
`cargo test --offline --locked --manifest-path src-tauri/Cargo.toml -j 2 -- --test-threads=1`
terminou com código 0, 194 testes aprovados e nenhuma falha. Dois testes exploratórios
de desempenho e o teste opcional do cofre real permaneceram ignorados. Com as verificações, auditorias e demonstrações acima, a candidata privada concluiu a fila 002.

O proprietário confirmou manualmente que `arpi .` abriu o projeto de demonstração com os arquivos
visíveis. O comando está instalado em `~/.local/bin/arpi`; o lançador local está em
`~/.local/share/applications/local.arp.poc.desktop`. A validação automatizada do lançamento pela
janela não foi concluída neste ambiente. O proprietário aceitou G05.5 em 2026-12-16 dentro do escopo registrado. O piloto pessoal começou nesta data, após confirmação de que `arpi .` abre o projeto com seus arquivos; nenhum resultado de uso foi presumido.

## Reproduzir localmente

Gerar o executável com `npm run tauri -- build --no-bundle -- --locked`. O arquivo local é `src-tauri/target/release/arp-poc`. Usar o ambiente e as ferramentas do [guia Fedora](../../specs/001-poc-fedora/quickstart.md).

1. Executar `python3 scripts/poc/prepare-manual-demo.py` e definir `DEMO` com o valor de `base` do JSON retornado. Para repetir o teste de commit, gerar outra demonstração limpa.
2. Executar `ARP_WORKBENCH_SESSION="$DEMO/session.json" bash scripts/poc/run-desktop-isolated.sh tests/desktop/workbench.spec.ts "$DEMO/repo"`.
3. Executar `ARP_LANGUAGE_SESSION="$DEMO/session.json" bash scripts/poc/run-desktop-isolated.sh tests/desktop/terminal-comparison.spec.ts "$DEMO/repo"`.
4. Para o PHP, gerar outra demonstração, atualizar `DEMO` e copiar o conteúdo de `fixtures/php/php-8.2/` para a raiz desse repositório descartável. Criar `src/broken.php` nele com `<?php\nfunction broken( {\n` usando quebras LF. Definir `ARP_PHP_RUNTIME` e `ARP_PHP_ACTOR` com caminhos absolutos para o PHP e o PHAR verificado. Executar `ARP_COMPOSER_DEMO=1 ARP_LANGUAGE_SESSION="$DEMO/session.json" bash scripts/poc/run-desktop-isolated.sh tests/desktop/language-channel.spec.ts "$DEMO/repo"`.

5. Gerar duas demonstrações novas, definir A e B com as respectivas pastas base e executar `ARP_SESSION_DEMO="$A/session.json" bash scripts/poc/run-desktop-isolated.sh tests/desktop/session.spec.ts "$A/repo" "$B/repo" "$A/repo" "$A/repo"`.

## Limitações e piloto pessoal

- Ctrl+P retorna até 200 nomes e a árvore até mil entradas por pasta. O registro mantém até 32 abas e dimensões. O fechamento pelo sistema pode perder a última posição durante a espera de 350 ms. A recuperação do texto é separada. A identidade usa dispositivo e inode, que podem ser reutilizados.
- Um processo Git externo pode alterar o índice entre revisão e commit. Diagnósticos sem versão podem chegar atrasados. A matriz Laravel completa não foi repetida.
- Reservar uma demonstração ou cópia com backup autorizada. Trabalhar com uma classe PHP, navegar, editar, rodar o comando habitual no terminal e revisar a alteração no Git. Reabrir a mesma pasta. Interromper se houver perda de texto, escrita fora da pasta ou execução inesperada. Registrar cada motivo de saída, quantidade de ocorrências e impacto. Priorizar os bloqueios e depois os desvios frequentes. Nenhum dia de uso foi contabilizado.

Registro inicial, anterior ao relato de 21/12:

| Bloqueio observado        | Ocorrências no piloto | Impacto | Próximo passo     |
| ------------------------- | --------------------- | ------- | ----------------- |
| Piloto ainda não iniciado | —                     | —       | Aguardar uso real |

### Relato do proprietário · 21/12/2026

O proprietário relatou que não encontrou bloqueios no uso e que há pontos de melhoria que
não precisam impedir a continuidade. Autorizou seguir com a evolução do projeto. Não foram
informados duração do uso, cenários específicos ou quais melhorias deseja priorizar; este relato
não comprova, por si só, os demais critérios de aceite do MVP.
