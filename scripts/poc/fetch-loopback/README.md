# Validação de fetch por SSH e HTTPS em loopback

**Estado atual:** roteiro de validação do serviço Fetch conforme a [ADR 045](../../../docs/decisions/045-fetch-git-sistema.md), com sete cenários SSH e três HTTPS. A execução depende de autorização aplicável ao ambiente sintético; a rodada T057 foi solicitada pelo proprietário. Ver [evidência 012](../../../docs/evidence/012-fedora-1-0.md).

**Histórico:** a execução autorizada de 22/12/2026 passou seis cenários na versão então bloqueada no IPC. Essa descrição não representa o estado atual: Fetch foi disponibilizado sob a ADR 045. O roteiro chama o serviço Rust, não a interface desktop.

## Produto atual e condições da fixture

Fetch está disponível no serviço, IPC e interface para workspace confiável. No produto,
a ADR 045 permite configuração Git/SSH do projeto e da conta, inclusive includes,
com risco de execução de comandos e mudança de destino; não há snapshot de configuração
nem confirmação de endpoint a cada clique. Pull/Push conservam a ADR 022.

O HOME, agente e credenciais isolados abaixo são condições desta fixture, não garantias
do produto. Seu comando SSH e known_hosts temporários impõem verificação estrita para
os testes de host; no Fetch real vale a política Git/SSH da conta. A variante histórica
com `ssh -F /dev/null` não exige que o aplicativo ignore a configuração do usuário.

Na T057 passaram os dez cenários do serviço; a T060 validou separadamente dois Fetch
pela interface com SSH real no alvo autorizado. Não confundir os níveis de prova:
este roteiro não opera a interface nem testa Pull/Push. Para o contrato e limites
atuais, consultar [módulo Git](../../../docs/modules/GIT.md) e
[contrato 009](../../../specs/009-fedora-git-ia-1-0/contracts/interface.md).

## Comportamento da execução autorizada

- Criará um namespace de usuário/rede privado com somente loopback e descartará as capacidades após ativá-lo. Criará um repositório Git bare, um projeto sintético e um diretório HOME temporários sob `/tmp`, com `umask` restritiva. Usará somente a conta atual, sem modificar `~/.ssh`, configuração Git ou credenciais existentes.
- Gerará chaves SSH e um certificado TLS fictícios de curta duração dentro do diretório temporário. Iniciará `sshd` em `127.0.0.1` numa porta efêmera, com autenticação por chave e comando forçado limitado ao `git-upload-pack` do repositório de fixture. Não habilitará shell, forwarding ou autenticação por senha nesse daemon.
- Testará SSH com host desconhecido, host conhecido/autenticação válida, chave recusada e agente temporário com e sem identidade. O cliente usa configuração e `known_hosts` temporários; não usa o agente SSH da conta.
- Iniciará servidor HTTPS somente em `127.0.0.1`, que serve apenas o repositório de fixture, exige autenticação Basic fictícia e usa o certificado temporário verificado pelo cliente. Testará credencial ausente, válida e recusada, sem consultar cofre nem helpers da conta.
- Chamará o teste Rust explicitamente ignorado `fetch_upstream_authorized_loopback_transport` em processo filho com HOME isolado, variáveis selecionadas e Cargo `--offline`. O helper de credenciais e cabeçalhos herdados da configuração de sistema são esvaziados na configuração temporária; a rede privada contém apenas loopback. O teste aceita somente URLs de loopback, compara objetos e verifica que HEAD, índice e arquivo local não mudaram. Casos negativos exigem mensagens correspondentes de host ou autenticação.
- Encerrará os serviços próprios e removerá os arquivos temporários ao fim. Não envia arquivos nem credenciais a serviços externos. Se algum pré-requisito ou asserção falhar, a execução falha e o resultado deve ser registrado; resultados de cada rodada devem ser consultados na evidência, sem presumir repetição em outra revisão.

## Verificação sem rede

```sh
python3 -m py_compile scripts/poc/fetch-loopback/run.py
python3 scripts/poc/fetch-loopback/run.py
python3 scripts/poc/fetch-loopback/run.py --check-isolation
```

O comando sem opção mostra somente a prévia. `--check-isolation` cria um namespace efêmero, valida que só existe loopback e termina; não inicia serviços nem cria credenciais. O teste Rust pode ser compilado sem executá-lo com `cargo test --manifest-path src-tauri/Cargo.toml --offline --locked --test git --no-run`.

## Execução após autorização

```sh
python3 scripts/poc/fetch-loopback/run.py --run-authorized
```

As variantes de configuração montada abaixo são provas históricas das ADRs 029/043,
substituídas para o Fetch de produção pela ADR 045. Não são requisitos de execução do
caminho atual e não demonstram as garantias desse caminho. A autorização deve cobrir
as condições específicas da variante a executar.

Para a prova separada de configuração montada:

```bash
python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config
```

Essa variante executa Git diretamente em repositórios temporários, com `.git/config` sintético em tmpfs somente de leitura em namespace de montagem; não chama o serviço do ArP. Exercita os cenários selecionados de SSH/HTTPS com o HOME e os helpers fictícios, e compara HEAD, índice e arquivo local. Não demonstra isolamento completo, proteção contra todos os processos nem segurança da seleção do destino; detalhes e limites em [evidência 012](../../../docs/evidence/012-fedora-1-0.md).

O Git recebe o nome do remoto e lê a URL sintética da configuração montada; a URL não é
incluída nos argumentos ou ambiente dessa invocação. O próprio processo de fixture a
recebe no ambiente e a remove antes de iniciar subprocessos. A prova não inspeciona
todos os descendentes nem estabelece sigilo da configuração montada.

A opção adicional `--probe-pinned-config` também fixa o diretório Git por descritor e substitui o caminho `.git` da fixture antes de cada fetch. Exemplo: `python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config --probe-pinned-config`. A prova continua restrita a loopback e não altera o serviço do ArP.

A opção `--probe-reflink-config`, usada junto das duas anteriores, cria o repositório temporário no filesystem do workspace para capturar a URL sintética por reflink anônimo antes de alterar a configuração original. Retorna falha quando o filesystem não suporta o mecanismo; não há fallback. Exemplo: `python3 scripts/poc/fetch-loopback/run.py --run-authorized --probe-mounted-config --probe-pinned-config --probe-reflink-config`. A fixture criada nesse filesystem é temporária e não usa arquivos do projeto.

O roteiro requer `cargo`, Git, OpenSSH cliente/servidor, OpenSSL, `unshare`, `ip` e `setpriv` já instalados, cache Rust disponível offline e um ambiente que permita iniciar `sshd` sem privilégios. Não instala pacotes. A execução autorizada passou no ambiente registrado na evidência; compatibilidade em outros ambientes permanece desconhecida. Não confundir sucesso nesse ambiente de fixture com validação de serviços ou credenciais reais do usuário.

Para concentrar a execução no SSH e no agente sintético, sem iniciar o servidor HTTPS:
`python3 scripts/poc/fetch-loopback/run.py --run-authorized --ssh-only --probe-mounted-config --probe-pinned-config --probe-reflink-config`.
Essa opção requer `ssh-agent` e `ssh-add`, mas não OpenSSL. O agente usa socket e chave
temporários e é encerrado ao fim; a execução não valida a configuração real da conta.
Um dos casos usa `ssh -F /dev/null` e known_hosts de fixture, verificando que um
`Match exec` na configuração sintética de HOME não executa. Isso não define a política
de leitura ou recusa da configuração SSH da conta no produto.


## Limites da cobertura

O namespace deve conter apenas loopback; não se usa o agente ou a credencial da conta.
HTTPS valida a CA sintética e SSH verifica a chave de host da fixture. As falhas de
credencial e de host têm diagnóstico conferido pelo teste Rust; sucesso confere o
OID remoto e preservação de HEAD, índice e arquivo local. Nenhuma dessas provas é
validação de conta ou serviço externo, nem prova de Pull/Push. O servidor SSH só
permite upload-pack e o HTTP de demonstração só atende leitura.
