# Desempenho

Metas iniciais propostas, não benchmarks: até 150 MB sem projeto; até 400 MB em projeto PHP médio incluindo LSP; inicialização 1–2 s sem indexação completa; CPU próxima de zero em repouso após indexação. Revisar com evidências da PoC.

Medir árvore completa (ArP, WebKitGTK, LSP e filhos) por PSS quando disponível, registrar RSS também, evitar dupla contagem; CPU, startup, latência de autocomplete e pesquisa. Comparar com PhpStorm no mesmo hardware, projeto e estado de cache. Registrar Fedora, hardware, versões, tamanho do projeto e metodologia. Repetir cenários frio/quente, idle, edição, pesquisa, múltiplas janelas e fechamento.

Lazy loading e serviços sob demanda, árvore virtualizada, debounce, busca incremental cancelável, indexação conforme necessidade e capacidades LSP, liberação de modelos Monaco e processos, cache limitado, evitar polling e IA local permanente. Diagnóstico interno de processos e consumo. Testar regressões e vazamentos.

Na PoC, o editor Monaco é carregado somente depois de abrir um arquivo. Build de 2026-12-02:
chunk inicial JavaScript 99,01 kB minificado (35,95 kB gzip), chunk Monaco 2.836,65 kB
(731,27 kB gzip), editor worker 341,31 kB. O Vite emite aviso de chunk grande para o Monaco;
isso é tamanho de artefato, não uma medição de memória ou startup. Trabalhadores permanecem
locais no build; consumo real e latência continuam pendentes da T018/T032.
Snapshots de recuperação usam debounce de 1 s, escrita atômica limitada a 16 MiB por buffer e
64 MiB totais. O custo real de persistência e abertura de buffers grandes ainda não foi medido.

Cada sessão PHP no Linux mantém um supervisor interno adicional enquanto o analisador estiver
ativo. Ele verifica EOF com timeout de leitura de 100 ms, sem polling rápido. O impacto de memória
e CPU precisa ser medido no cenário real de T048; não há benchmark para esse custo ainda.

## Coletor da PoC

`scripts/poc/measure.py` identifica processos pelo PID, PPID e start time do procfs e percorre
somente descendentes do mesmo usuário. RSS e PSS são campos separados em bytes; se PSS não puder
ser lido, a medição fica ausente com motivo. O somatório RSS vem marcado porque páginas
compartilhadas podem ser contadas mais de uma vez. CPU é medida pelo delta de tempo de CPU da
árvore, em segundos e percentual de um núcleo. Startup e contagem de janelas só são informados
quando `wmctrl` encontra janelas pertencentes à árvore. Operações de editor podem usar `measure_latency` com callback
instrumentado; sem esse adapter, autocomplete e pesquisa permanecem sem medição.

Cada execução controlada usa grupo de processos próprio, argumentos sem shell e diretórios XDG
temporários privados. A ferramenta verifica instâncias do mesmo usuário antes de iniciar o app;
falhas de coleta/cleanup ficam explícitas. As regressões usam apenas subprocessos temporários,
sem abrir ArP/PhpStorm reais ou preencher resultados de benchmark.
