# Experimento XPC inicial · 21/12/2026

## Objetivo

Investigar um pré-requisito da [ADR 026](../decisions/026-piloto-macos.md): se um serviço XPC com entitlement de App Sandbox, embutido em app experimental e assinado ad hoc sem conta Apple Developer, inicia no runner macOS e responde a uma mensagem fixa.

O experimento em [`scripts/poc/macos-xpc/`](../../scripts/poc/macos-xpc/run.sh) constrói bundle temporário em diretório criado para o teste, compila cliente e serviço Objective-C, assina serviço e app com identidade ad hoc, verifica assinatura e aguarda resposta fixa por no máximo 15 segundos. O workflow registra commit, macOS, arquitetura e Clang. Falhas de compilação, assinatura, início ou resposta são propagadas; nenhum aplicativo ArP, arquivo de projeto ou credencial é usado.

## Estado e validação

O experimento e o job foram enviados no commit `0c42acb` da branch `003-melhorias-piloto`. A [execução 50880060260](https://github.com/piterog/arp-ide/actions/runs/50880060260) concluiu com sucesso os dois jobs: descritores e início do auxiliar XPC. O passo de compilar, assinar e iniciar o serviço passou no runner macOS; isso comprova a resposta fixa naquele ambiente, não que o sandbox foi aplicado nem que controla filesystem, rede ou processos. Uma [execução posterior](https://github.com/piterog/arp-ide/actions/runs/50886975712) foi cancelada; seu estado final não altera o resultado da execução anterior.

No Fedora, `bash -n scripts/poc/macos-xpc/run.sh`, leitura dos plists e entitlement com `plistlib` e verificação de formato do workflow passaram. O código Objective-C não foi compilado localmente.

## Etapas seguintes

### Prova de contenção no runner macOS

Após o sucesso inicial foi preparada uma segunda prova no mesmo cliente e serviço. O cliente cria diretório temporário e dois arquivos sintéticos, abre um descritor de fixture e um servidor TCP em loopback, e passa ao serviço somente o descritor, caminhos de teste e a porta. O serviço tenta ler a fixture pelo descritor recebido, abrir a sentinela por caminho, criar arquivo no diretório do cliente e conectar ao servidor local. O teste exige leitura pelo descritor e erros `EACCES` ou `EPERM` para os três acessos não autorizados; outro erro ou sucesso indevido faz o job falhar. Arquivos são temporários, e o teste não usa rede externa nem projetos do usuário.

A prova foi enviada no commit `1df8562` da branch `003-melhorias-piloto`. Na [execução 50888410104](https://github.com/piterog/arp-ide/actions/runs/50888410104), os dois jobs e a etapa de compilar e iniciar o auxiliar concluíram com sucesso. Como o código retorna falha se qualquer condição acima não for satisfeita, os cenários específicos de leitura por descritor e recusa de acesso por caminho e loopback passaram no runner. Os valores detalhados de `errno` e a versão exata do sistema constam apenas nos logs autenticados e não foram verificados. Uma [execução posterior](https://github.com/piterog/arp-ide/actions/runs/50888428575) foi cancelada; não altera o resultado anterior.

Esses cenários, mesmo se passarem, não demonstram isolamento geral nem que Git consegue ler um snapshot: faltam concessão e revogação de acesso ao snapshot, leitura Git, casos adversos, herança de descritores, limites de recursos e ciclo de vida. A resposta fixa anterior continua distinta da prova de contenção. Se a prova falhar, registrar erro e investigar antes de alterar qualquer proteção. Não se autoriza habilitar Git no Mac com base nesses experimentos.

### Disponibilidade de Git no auxiliar

O commit `6c20a65` acrescenta uma chamada fixa de diagnóstico a `/usr/bin/git --version` dentro do serviço XPC, com ambiente limitado e prazo de cinco segundos. Não aceita argumentos ou caminhos do cliente e não abre repositórios. Em timeout o experimento pede encerramento e registra se não conseguir confirmá-lo. A compilação e execução no macOS ainda estão pendentes; disponibilidade de Git não demonstrará leitura de snapshot nem isolamento completo.

### Rodada consolidada de Git e isolamento

Na mesma execução do workflow, o commit `f964679` prepara um repositório temporário com um commit sintético, gera um Git bundle e o envia ao XPC por descritor. O serviço limita o tamanho, copia para seu diretório temporário e executa o comando fixo `git bundle list-heads`; o teste espera a branch fictícia `main`. A etapa também executa, independentemente entre si, o teste de restrição de caminhos/rede e o de versão Git, além dos testes de descritores em job separado. Não há acesso a projeto real ou rede externa. Testes locais Fedora: 20 casos de integração passaram, sintaxe do script passou e a criação/leitura do bundle sintético passou em Git local. O código XPC ampliado ainda não foi compilado ou executado no macOS.

Ler um bundle Git não é equivalente à comparação/histórico do ArP com snapshot validado, nem prova cancelamento, limpeza em encerramento abrupto, segurança de formatos adversos ou isolamento geral. Uma falha de inicialização pode impedir os testes que dependem do serviço; o resultado não deve ser mascarado.

### Resultado e diagnóstico ampliado

Na [execução de `f964679`](https://github.com/piterog/arp-ide/actions/runs/50896793115), o log compartilhado pelo proprietário confirma que o cliente recebeu a resposta XPC, que a leitura da fixture por descritor passou e que as operações de leitura/escrita por caminho e rede local retornaram `EPERM`. As chamadas fixas ao Git (`--version` e leitura do bundle) terminaram com status 1. A causa não pôde ser determinada porque a prova descartava stderr; não se deve atribuir o erro a um mecanismo específico sem evidência.

O commit `8377758` captura stdout e stderr limitados dos comandos com dados sintéticos e tenta, numa única execução, caminhos fixos de Git do sistema, Command Line Tools, Xcode e Homebrew, além de registrar a localização encontrada fora do sandbox. Cada alternativa retorna seu resultado, sem ampliar entitlements nem receber executável do frontend. Esses caminhos servem apenas ao diagnóstico no runner; não definem como o ArP distribuirá Git.

Na [execução 50899532561](https://github.com/piterog/arp-ide/actions/runs/50899532561), os jobs de descritores e XPC terminaram com sucesso. Pela lógica do teste, pelo menos uma alternativa retornou uma versão Git válida e pelo menos uma alternativa listou `refs/heads/main` no bundle sintético dentro do auxiliar, além de passarem os testes de acesso por descritor e recusa de caminho/rede. Os metadados públicos não indicam qual alternativa funcionou nem se foi a mesma nos dois cenários; o acesso ao log completo retornou HTTP 403 sem autenticação. Isso não constitui validação de formato Git adverso, cancelamento, uso com repositório real ou segurança geral.

O proprietário compartilhou posteriormente o log completo da etapa. No runner utilizado:

| Executável | `--version` | Bundle sintético |
| --- | --- | --- |
| `/usr/bin/git` | Falhou: `xcrun` informou que não pode ser usado no App Sandbox. | Falhou pelo mesmo motivo. |
| `/Library/Developer/CommandLineTools/usr/bin/git` | Passou: Apple Git 2.39.5. | Listou `refs/heads/main` e `HEAD`. |
| `/Applications/Xcode.app/Contents/Developer/usr/bin/git` | Passou: Apple Git 2.39.5. | Listou `refs/heads/main` e `HEAD`. |
| `/opt/homebrew/bin/git` | `NSTask` informou que o arquivo não existe. | Mesmo resultado. |

Fora do serviço, `command -v git` identificou `/opt/homebrew/bin/git` versão 2.56.1, e `xcrun --find git` apontou para o Xcode. A mensagem de `NSTask` dentro do sandbox não prova que o Homebrew não estava instalado no host; só registra que o serviço não conseguiu iniciá-lo naquele caminho. O sucesso das ferramentas do runner não garante sua presença no Mac do colega nem autorização para redistribuir seus binários. Antes de escolher o Git incluído no ArP, avaliar procedência, licença, dependências, assinatura e execução no pacote, sem exigir instalação manual pelo colega.

## Fundação 008 · entradas inválidas · 22/12/2026

Foram preparados dois casos XPC adicionais: enviar um descritor de pipe e um arquivo temporário maior que 2 MiB ao serviço e exigir a rejeição estruturada já prevista no experimento. O teste não aceita uma resposta de sucesso ou falha genérica como evidência de rejeição correta; fecha os descritores e remove o arquivo de fixture. Os casos foram incluídos no mesmo workflow agrupado e enviados no commit `d55b341`, mas **a revisão ainda não foi compilada nem executada no macOS**. Ainda faltam provas de isolamento de processos filhos, formatos Git adversos, limpeza e cancelamento; não marcar T007 como concluída.
