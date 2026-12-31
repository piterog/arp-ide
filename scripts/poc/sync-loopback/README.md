# Pull e Push por SSH e HTTPS em loopback · T058

Fixture do serviço Rust segundo a [ADR 022](../../../docs/decisions/022-git-remoto-do-projeto.md).
O proprietário solicitou concluir a T058, incluindo a execução sintética, após conhecer
o escopo de sucesso, autenticação, host/TLS, conflito e rejeição. Esta autorização não
inclui serviços externos nem credenciais reais. Resultados em
[evidência 012](../../../docs/evidence/012-fedora-1-0.md).

## Execução

```sh
python3 -m py_compile scripts/poc/sync-loopback/run.py
python3 scripts/poc/sync-loopback/run.py
python3 scripts/poc/sync-loopback/run.py --check-isolation
python3 scripts/poc/sync-loopback/run.py --run-authorized
```

Sem opção, mostra a prévia e não inicia serviços. A pré-verificação exige namespace de
usuário/rede privado com apenas loopback, ativa lo e descarta capacidades antes de
executar. Cada cenário cria seu próprio remoto bare sob diretório privado temporário;
o teste Rust cria clones e commits exclusivamente sintéticos. Não usa o repositório
ArP, o GitHub, agente SSH, helpers ou credenciais da conta. HOME/XDG e a configuração
Git são temporários; Cargo e Rustup usam somente o cache existente, offline.

Requer Git (incluindo git-http-backend), Cargo/Rust já preparados, OpenSSH cliente e
servidor, OpenSSL, Python, unshare, ip e setpriv. Não instala dependências.

## Matriz e verificações

São 18 cenários independentes. Para cada operação:

| Transporte | Casos |
| --- | --- |
| SSH | Sucesso; conflito no Pull ou rejeição por divergência no Push; host desconhecido; chave recusada. |
| HTTPS | Sucesso; conflito no Pull ou rejeição por divergência no Push; credencial ausente; credencial recusada; CA não correspondente ao certificado. |

O teste `sync_upstream_authorized_loopback_transport` é ignorado na suíte geral e
executado explicitamente por cenário, com autorização e identidade da fixture,
namespace privado, URL e remoto de loopback conferidos antes da operação.
Chama `GitRequest::PullUpstream` ou `PushUpstream` no serviço ArP.

O setup usa CLI local para popular o bare e criar a divergência; somente a operação sob
avaliação passa pelo serviço e transporte. O sucesso confere refs e conteúdo em disco e
índice; Push preserva HEAD, índice e arquivos. Recusas preservam HEAD, índice, arquivos
e ref remota. Conflito exige HEAD local preservado, MERGE_HEAD remoto, três estágios e
marcadores com as duas versões. Erros exigem diagnóstico e aviso de possível alteração,
sem reproduzir as senhas sintéticas. Não há force, reset nem limpeza de projetos reais.

## Servidores e limpeza

O SSH tem chave de host, chave de cliente e known_hosts temporários. StrictHostKeyChecking
fica ativo. A configuração global sintética define o comando SSH; nenhuma chave de
configuração proibida é liberada no projeto. A chave autorizada possui comando forçado:
um dispatcher compara o comando completo com uma lista exata de upload-pack e
receive-pack para os remotos descartáveis, sem interpretar shell. Terminal, forwarding,
senha, user rc e ambiente do cliente ficam desativados. Não se oferece shell remoto.

O HTTPS usa CA/certificado temporários verificados pelo cliente, autenticação Basic
fictícia e git-http-backend. Só aceita rotas GET de info/refs e POST de upload/receive-pack
dos remotos da lista, com corpo de até 8 MiB, timeout de leitura de 15 s e do backend de
20 s. O helper temporário fornece credenciais somente na ação get. A falha TLS é criada
com outra CA temporária; não se desliga a verificação.

Cada chamada Cargo tem teto de 180 s; o serviço conserva seu limite de 120 s. SSH é
encerrado e coletado em finally, HTTPS é desligado, fechado e sua thread aguardada.
Ao fim, o roteiro verifica a remoção do diretório temporário e procura outros processos
visíveis no namespace de rede, descontando o próprio roteiro e seus supervisores.
Falhas de teste, servidor ou limpeza encerram a execução com erro. Desconexões TLS
por BrokenPipe/ConnectionReset/SSLError são contabilizadas como esperadas somente
durante o cenário de CA inválida; outras exceções do servidor invalidam a rodada.

## Limites

É prova do serviço em transporte sintético, não do IPC, interface desktop, conta real,
serviço externo ou de todas as configurações SSH/HTTPS. O HTTP local existe somente na
fixture e não integra o aplicativo. Os testes específicos de cancelamento e timeout
estão na T055; essa prova não os repete nem presume rollback. Não demonstra isolamento
contra processos maliciosos da mesma conta. As credenciais são descartáveis e não devem
ser substituídas por credenciais reais.
