# Matriz PHP/Laravel offline — 2026-12-08

O cache temporário usado em 2026-12-02 não estava mais disponível. Uma cópia isolada do cache
atual não continha todas as distribuições: oito instalações offline iniciais terminaram com
exit 1 por pacotes ausentes. As distribuições públicas fixadas pelos lockfiles foram então
baixadas para cache temporário, com Composer em diretório isolado, scripts/plugins desativados
e sem credenciais. Em outra cópia limpa das fixtures, as oito instalações passaram sem rede;
os SHA-256 dos oito lockfiles permaneceram iguais aos originais.

A matriz completa rodou em namespace de rede com somente loopback, Phpactor 2026.11.22.0,
PHP 8.4.1 e espera de indexação de 20 s. O [resultado inicial](us2-offline-20261208.json)
retornou exit 1: 78 required passaram, 2 required não executaram, 7 exploratory passaram,
21 falharam e 4 não executaram. Em Laravel 11, o executor respondeu a uma solicitação JSON-RPC
do servidor com objeto inválido; os seis casos restantes daquele alvo ficaram `not_run`.

Corrigido o executor para responder conforme o tipo da solicitação, com regressão em
`tests/integration/language_matrix_test.py`. Na [repetição de Laravel 11](us2-offline-laravel11-retry.json),
os 4 required passaram, 1 exploratory passou e 3 exploratory falharam; exit 1 devido às falhas
exploratórias. Contando a repetição apenas para os seis casos inicialmente não executados, o
conjunto tem 80/80 required aprovados, 8/32 exploratory aprovados e 24/32 falhos. Resultados
originais e repetição permanecem separados; nenhum `not_run` inicial foi apagado.

Essa matriz avalia o Phpactor por stdio nas fixtures e não substitui a verificação da aplicação
completa ou a decisão do proprietário. A comparação de desempenho com PhpStorm foi dispensada
pelo proprietário. Os JSON ficam nesta pasta
para não serem contados como resultados duplicados pelo agregador da matriz original.
