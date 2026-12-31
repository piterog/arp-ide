# Inteligência PHP

Faixa-alvo confirmada: PHP 7.0 em diante; validação inicial com PHP sem framework e Composer,
além de Laravel 6 em diante nas combinações PHP compatíveis. O PHP de execução da ferramenta
de análise é independente do PHP-alvo do projeto. Registrar capacidades e limitações por versão;
não prometer suporte a uma combinação não testada. Ver [base de validação](../decisions/001-validation-baseline.md).

Na PoC, Eloquent e Facades devem ser testados como casos exploratórios, com limitações
registradas por versão. Sua cobertura completa não bloqueia a PoC; os recursos básicos em
classes e métodos PHP convencionais continuam com aceite obrigatório. Não adicionar IDE Helper
ou gerar stubs automaticamente.

Phpactor por stdio LSP, lifecycle por workspace confiável, initialize/shutdown/exit, didOpen/didChange/didSave/didClose, IDs e cancelamento. Adaptar URI, posições e encoding negociados. Monaco providers para completion, definition, references, hover, diagnostics, document/workspace symbols, implementação e formatação se suportadas. Índice Composer e vendor conforme necessidade do LSP. Testar PHP real com classes, namespaces, métodos e dependências; testar recursos dinâmicos e frameworks antes de afirmar paridade com PhpStorm. PHP executável e servidor configuráveis; diagnosticar falta de ferramenta. Outros LSPs no futuro.

Na PoC, o Phpactor fica isolado em `$XDG_DATA_HOME/arp/tools/phpactor/2026.11.22.0/phpactor.phar`
(ou `$HOME/.local/share/...`). `ARP_PHP_ACTOR` substitui esse caminho e `ARP_PHP_RUNTIME`
seleciona o PHP que executa o PHAR; o runtime padrão é `php`. O runtime não é o alvo configurado
no workspace. A sessão começa apenas após confiança explícita no workspace. O subprocesso recebe
ambiente reduzido, configuração/cache próprios do ArP, e stdio LSP com mensagens limitadas a 1 MiB
e fila de respostas limitada a 4 MiB. URI `file:` é canonicalizada e precisa permanecer sob a raiz;
métodos externos ao allowlist LSP são rejeitados. O serviço termina o grupo de processos ao fechar
a sessão ou o workspace. A sessão é registrada antes de `initialize` para que o fechamento também
alcance analisadores ainda inicializando. Pipes usam escrita parcial com backpressure e prazo;
o encerramento dispõe de 2 s gracioso + 3 s forçado, mantém a sessão para repetir cleanup falho
e não bloqueia a thread da interface nos comandos IPC.

No Linux, um supervisor interno por sessão detecta EOF do canal de vida do ArP e recolhe o grupo
do analisador mesmo após morte abrupta do aplicativo; o canal não é herdado pelo PHP. Solicitações
iniciadas pelo servidor LSP passam por uma fila limitada e writer serializado: configuração recebe
valores nulos por item enquanto não houver configuração exposta, workspaces retorna a raiz
autorizada, diálogos são recusados com resultado nulo e métodos desconhecidos recebem erro
JSON-RPC estruturado.

A integração Monaco implementa completion, definition, references e diagnostics, filtra resultados
de documento obsoletos e converte o cancelamento do Monaco em `$/cancelRequest`. A T023 executou
112 cenários contra o PHAR oficial; os 80 casos required passaram após aguardar a indexação
inicial. Eloquent e a definição através de Facades ainda têm limitações exploratórias, registradas
em [evidence/us2.md](../poc/evidence/us2.md). Não afirmar cobertura dinâmica completa.

## Pesquisa inicial de ferramentas macOS · T017

O Phpactor atualmente previsto na PoC é o PHAR `2026.11.22.0`. Os [metadados dessa versão](https://root.packagist.org/packages/phpactor/phpactor) declaram PHP `^8.2` e extensões `mbstring`, `posix` e `tokenizer`, além de dependências PHP; a [instalação oficial](https://phpactor.readthedocs.io/en/master/usage/standalone.html) descreve o PHAR e recomenda Composer e Git para melhores resultados. A versão do runtime para o piloto ainda não foi fixada ou construída para ARM64, e não se deve supor que o PHP do sistema esteja disponível. O PHP executa o analisador; a versão analisada do projeto é configuração separada.

O [projeto Phpactor](https://github.com/phpactor/phpactor) declara licença MIT; o PHAR completo ainda exige inventário e licenças dos componentes incluídos. A [licença oficial do PHP](https://www.php.net/license/index.php) alerta que arquivos específicos podem ter licenças adicionais. Uma distribuição compilada também exige examinar licenças e dependências efetivamente incluídas, extensões, bibliotecas dinâmicas e avisos de redistribuição. Isso não constitui parecer jurídico.

A direção a investigar é empacotar runtime PHP ARM64 e PHAR de origem e versões fixadas, com integridade verificada, manifesto de dependências/licenças e atualização explícita; ainda não há decisão aprovada, nem prova de funcionamento após realocação e assinatura no pacote. Verificar também Composer, dados de CA e recursos auxiliares conforme as funcionalidades realmente incluídas, sem baixar ferramentas silenciosamente. A escolha de versão, integridade, builds e teste em Mac continuam pendentes.

## Alvo da pasta

A CLI e o seletor consultam o Composer da raiz, com limite de 256 KiB e dois segundos para a detecção. Uma plataforma compatível tem precedência sobre o requisito declarado. O rodapé mostra origem e versão ou permite escolher manualmente. A análise requer alvo definido e confiança explícita. Uma troca encerra o analisador anterior e reanexa os modelos PHP com o texto atual. Reabrir a pasta reavalia o manifesto. Consulte a [tabela de restrições](../../specs/003-melhorias-piloto/research.md).
