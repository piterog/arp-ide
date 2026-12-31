# ADR 044 — Identidade Git para commits

**Estado:** correção solicitada e direção de precedência local/global autorizada pelo proprietário.

O processo de commit isolava as configurações global e de sistema e, por isso, ignorava
a identidade Git da conta. O proprietário solicitou que a identidade configurada no projeto
tenha precedência e que a identidade global seja usada na ausência de valor local.

Antes do commit, o serviço consulta as opções efetivas de identidade `user.name`,
`user.email`, `user.useConfigOnly`, `author.name`, `author.email`, `committer.name`
e `committer.email` com Git,
usando a configuração da conta e a do repositório. A consulta mantém o prazo, cancelamento
e limites do serviço. Cada valor é limitado a 4096 bytes, deve ser UTF-8 e não pode conter
NUL ou quebra de linha. Apenas esses valores são passados ao processo do commit pelo
ambiente de configuração do Git. O commit continua com configuração global e de sistema
isoladas; a consulta não fornece ao Git do commit outras opções globais nem abre rede.
Na ausência de valor, não é inventada identidade e o Git trata a ausência.

O processo não herda variáveis `GIT_*` da conta e a semântica completa de ambientes Git
personalizados não é reproduzida. A identidade pode mudar entre as
consultas e o commit; os valores consultados são os usados, sem snapshot atômico da
configuração. Includes são interpretados pelo Git da consulta; erros de leitura ou
interpretação não devem virar sucesso silencioso. Os dados de identidade não são
registrados pelo ArP.

Os testes usam identidades e repositórios sintéticos. A regressão cobre identidade local,
global incluída por arquivo, combinação de nome local com e-mail global e um hook definido
somente na configuração global. O teste não demonstra todas as formas de includes ou
concorrência externa; não foi feito commit em projeto real.
