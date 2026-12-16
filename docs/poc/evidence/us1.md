# Evidências da US1 — edição sem perda de conteúdo

**Atualização posterior em 2026-12-08:** T018 concluída nas amostras documentadas. Em rede
isolada passaram edição, salvamento, F12 para definição, diagnóstico PHP, busca, terminal e Git
local, em execuções desktop separadas com seletor simulado; a escolha nativa foi validada com o
proprietário anteriormente. Não foi exercitado IME de conversão CJK. Evidências em [desktop](desktop.md).

**Atualização em 2026-12-08**: smoke ampliado passou online e em rede isolada, incluindo
colagem Unicode simulada, Ctrl+S, geometria e bytes preservados. Navegação LSP offline ainda
não foi exercitada; detalhes em [desktop](desktop.md).

**Estado em 2026-12-07: rodada manual online concluída; T018 parcial pelo fluxo offline. Trabalho
pausado a pedido do proprietário após concluir o arquivo grande.** A cobertura de
serviços e componentes está automatizada, mas ela não substitui o fluxo ponta a ponta na janela e
no seletor nativo.

Atualização: busca, terminal, Git e IA mock já estão integrados. A suíte atual passou com 104
testes Rust, 31 Vitest e quatro testes básicos de desktop; os detalhes e as exceções estão em
[quality.md](quality.md). O [smoke integrado](desktop.md) passou em execução explícita com seleção
nativa do proprietário: edição/save e BOM/CRLF, navegação e ferramentas locais na WebView real.
Os demais itens gráficos seguem abaixo. Os números da seção Executado abaixo são o
registro histórico da primeira implementação, e não a contagem atual da suíte.

## Executado

- `cargo test` no `src-tauri`: 34 testes passaram (11 unitários, 9 filesystem, 5 IPC e 9 workspace).
  Inclui BOM/EOL, revisão conflitante, recuperação após reabrir o workspace, permissões `0700`/
  `0600`, descarte condicionado ao digest e limites.
- `cargo fmt --check` e `cargo clippy --all-targets -- -D warnings`: passaram.
- `npm run typecheck`, `npm run test:unit`, `npm run lint`, `npm run format:check` e
  `npm run build`: passaram; Vitest executou 14 casos e manteve 1 `todo` gráfico.
- `CARGO_NET_OFFLINE=true npm run test:desktop`: passaram os testes de inicialização da janela
  principal e ciclo de vida da janela secundária (2 specs). Um aviso inicial de conexão recusada
  durante o startup do driver foi transitório; ambos os specs concluíram com sucesso.
- Build inclui Monaco e workers locais; a sessão WebDriver real ainda não abriu um arquivo nem
  acionou o seletor nativo.

## Rodada manual e pendências

Em 2026-12-07, o proprietário informou sucesso na digitação de `ação Café`, colagem de
caracteres não latinos e clipboard, mas falha em Ctrl+Z/Ctrl+Shift+Z/Ctrl+S. O método de
entrada não foi informado. Depois esclareceu que usou **Título revisável/Corpo revisável** do
painel de IA; portanto, esse primeiro relato não comprovava digitação nem falha dos atalhos do
editor de arquivos. A
[investigação de atalhos](editor-shortcuts.md) adicionou regressão em WebKit com IPC simulado;
os três atalhos passaram nessa condição. O relato dos inputs de IA foi mantido separado,
sem tratá-lo como aceite ou falha do Monaco.

Depois de abrir `manual.txt`, o proprietário confirmou que os atalhos funcionaram. A nova
captura mostrou caracteres colados sobrepostos à primeira linha. O texto salvo está íntegro;
a [reprodução do layout](editor-layout.md) confirmou que a CSP bloqueia os estilos dinâmicos
de posição. A variante de CSS corrigiu o caso isolado; a alteração nativa foi aprovada na
[ADR 005](../../decisions/005-monaco-inline-styles.md) e aplicada. Build e política nativa
passaram; o smoke ampliado não concluiu. Na reabertura manual do release atualizado, o
proprietário confirmou “Sim perfeito” para o texto `世界 🙂` em sua linha correta, sem
sobreposição. A correção visual está confirmada. T018 segue parcial pelos outros cenários.

| Cenário US1                                                           | Estado    | Motivo                                                                                     |
| --------------------------------------------------------------------- | --------- | ------------------------------------------------------------------------------------------ |
| Abrir projeto, editar, salvar, reabrir e conferir BOM/EOL             | passou na amostra | Edição/save e bytes BOM/CRLF conferidos; proprietário reabriu `manual.txt` no release atualizado e confirmou a exibição. |
| Composição IME, caracteres não latinos, seleção e clipboard           | passou nos itens observados | Acentos digitados preservados e CJK/emoji colados confirmados. Engine observado: US International via IBus; IME de conversão CJK não executado. |
| Alteração externa concorrente e tentativa de salvar                   | passou na amostra | Ctrl+S recusado com mensagem de conflito; digest externo e snapshot da edição preservados. Ver [us1-conflict.md](us1-conflict.md). |
| Comparação entre buffer e versão salva                                | passou na amostra | Captura do proprietário confirma externo à esquerda, edição à direita e segunda linha comum. |
| Simular falha, reabrir e recuperar sem sobrescrever alteração externa | passou na amostra | Falha controlada, reabertura e restauração readonly confirmadas; edição e versão externa preservadas por digest. Ver [us1-conflict.md](us1-conflict.md). |
| Fluxo offline de navegação, busca e ferramentas locais                | `not_run` | Ferramentas integradas; falta executar o fluxo completo na janela em condição offline.     |
| Arquivo grande, clipboard e atalhos do WebKitGTK                      | passou na amostra | Edição e fechamento protegido confirmados; bytes salvos iguais ao snapshot, prefixo original intacto e encerramento normal. Ver [us1-large.md](us1-large.md). |

## Ambiente e próximo passo

Referência: Fedora 45 Workstation, Wayland (`wayland-0`, XWayland `:0`), Tauri 2/WebKitGTK.
O executável local atualizado é `src-tauri/target/release/arp-poc`. A infraestrutura gráfica
disponível ao agente não expõe as janelas Wayland a `xdotool`/`wmctrl`; o WebDriver só cobriu
renderização e janelas. Para fechar T018, o proprietário precisa realizar os cenários acima na
sessão gráfica e informar os resultados; os campos `not_run` devem permanecer explícitos para
qualquer item não exercitado.

Na primeira etapa foi criada uma cópia descartável em `/tmp/arp-us1-demo.tAFTmb`.
Para a rodada atual, usar `scripts/poc/prepare-manual-demo.py` e o `session.json` retornado,
conforme [desktop.md](desktop.md); os arquivos versionados em `fixtures/editor/` permanecem intactos.

A rodada de arquivo grande foi preparada em `large.txt`: 8.100.000 bytes e 100.000 linhas,
com digest original conferido. Observações serão registradas em [us1-large.json](us1-large.json);
abertura/navegação/edição e fechamento com buffer sujo foram verificados, com prefixo original
intacto no snapshot e no arquivo salvo. A sequência de save/reabertura foi dada como concluída
e o app encerrou normalmente; detalhes em [us1-large.md](us1-large.md).

Na retomada, concluir o fluxo offline e os itens T047/T048 antes de consolidar a decisão T050.
Não ampliar a cobertura de métodos de entrada ou inferir números de desempenho desses relatos.
