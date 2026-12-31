# Validação SSH real pelo ArP · T059/T060

**Preparação T059 e execução T060 concluídas em 30/12/2026.**
O estado e os passos abaixo preservam o roteiro aprovado antes da execução;
os clones já avançaram. Não repetir sem nova preparação e revalidação.
Resultados e limites em [evidência 012](../../../docs/evidence/012-fedora-1-0.md).
O alvo foi indicado e autorizado pelo proprietário: `github.com/piterog/test_arpi`.
As consultas desta preparação foram somente de leitura. O roteiro delimita os novos
envios; na preparação T059 não houve publicação. Na T060, o proprietário autorizou
a execução assistida e os dois commits foram publicados pela interface conforme a evidência. A execução da interface é uma
etapa separada e não pode ser presumida pela conexão SSH bem-sucedida.

## Identidade e estado inicial conferidos

| Parâmetro | Valor |
| --- | --- |
| Destino | `git@github.com:piterog/test_arpi.git` |
| Conta autenticada no GitHub | `piterog`, confirmada por SSH sem shell. Usuário SSH do serviço: `git`. |
| Autenticação | Configuração SSH existente da conta, sem prompts nem alteração de chaves, agente, cofre ou known_hosts. |
| Branch/upstream | `main`, rastreando `origin/main` nos dois clones. |
| HEAD/ref remota inicial | `e12f0f4e120b12acf60b635619e77e1c7a6175f6` |
| Clone principal | `/tmp/arp-us1-ssh-ocobl1qm/principal` |
| Clone secundário | `/tmp/arp-us1-ssh-ocobl1qm/secundario` |
| Raiz privada da fixture | `/tmp/arp-us1-ssh-ocobl1qm`, modo 0700, com `manifest.json`. |
| Aplicativo candidato | `src-tauri/target/release/arp-poc`, versão de pacote 0.1.0. |
| SHA-256 do executável existente | `65df1677ea1cb69e95ea56b7c251123172547087f4ef04fd5adb292f0e2af6ac` |
| Ambiente | Fedora 45, Git 2.98.0, OpenSSH 10.6p1. |

O hash identifica o executável observado; não prova correspondência a toda a árvore
fonte local, que contém alterações não commitadas. Se houver nova compilação antes
da T060, registrar o novo hash em vez de atribuir resultados ao executável anterior.

Os clones foram criados localmente a partir da fixture já existente e conferidos
contra a ref remota consultada. Cada um contém somente três commits alcançáveis e o
arquivo rastreado `teste-arp.txt`; todos os caminhos do histórico conferido se limitam
a esse arquivo. A clonagem usou `--no-local --single-branch --branch main`, sem
compartilhamento direto de objetos. O origin foi definido para o alvo acima. Os clones
originais `/tmp/arp-teste-github-lbzqja6e` e `/tmp/arp-teste-segundo-clone` permaneceram
intactos. A visibilidade pública/privada do GitHub não foi presumida nem alterada.

No principal, a única alteração preparada é `?? validacao-ssh-arp.txt`.
O secundário está limpo. Não foi criado commit; não houve push.

## Conteúdo exato previsto

Primeiro envio, a partir do principal: adicionar apenas `validacao-ssh-arp.txt`, UTF-8,
com newline ao final, contendo:

```text
Validação SSH real do ArP — T060.
Etapa 1: envio pelo ArP.
Conteúdo sintético, sem dados do projeto.
```

Mensagem proposta: `Valida envio SSH pelo ArP (T060)`.
Não selecionar `teste-arp.txt`, `manifest.json` (fora dos clones) ou outros arquivos.

Segundo envio, a partir do secundário após receber o primeiro: acrescentar somente
esta linha ao mesmo arquivo, preservando as anteriores:

```text
Etapa 2: atualização recebida pelo ArP.
```

Mensagem proposta: `Valida recebimento SSH pelo ArP (T060)`.
O conteúdo final esperado é a primeira versão acrescida dessa linha, com newline final.

## Sequência de execução da T060

1. Revalidar os caminhos canônicos e o manifest da fixture, o origin exato, branch,
   upstream, HEAD e status. Consultar a ref remota com SSH estrito antes de publicar.
   Se a main remota mudou desde a preparação, parar e rever o plano; não resetar,
   sobrescrever, forçar ou escolher outra branch automaticamente.
2. Abrir o principal no ArP e conferir visualmente o nome da pasta. Conceder confiança
   somente a essa fixture. Registrar executável/hash, versão, ambiente e horário.
   Revisar e selecionar apenas o novo arquivo, conferir o índice e confirmar o commit
   com a mensagem proposta. O proprietário inicia Commit/Push na interface, ou fornece
   autorização explícita para essas ações concretas antes de execução assistida.
3. Iniciar Push no ArP. Observar loading no botão, bloqueio de Fetch/Pull/Push durante
   a operação, check de sucesso por cerca de três segundos e sua saída. A operação
   deve terminar dentro do orçamento do serviço de 120 s; em erro, registrar mensagem
   e possível alteração e conferir a ref remota antes de qualquer tentativa seguinte.
4. Conferir que a main remota corresponde ao novo HEAD principal. No secundário,
   executar Fetch pelo ArP e confirmar que origin/main avançou, mas HEAD, índice e
   arquivos locais mantiveram o estado inicial. Executar Pull pelo ArP; depois, HEAD,
   origin/main e a ref remota devem coincidir, e o arquivo recebido deve corresponder
   exatamente ao primeiro conteúdo. O worktree deve estar limpo.
5. No secundário, acrescentar apenas a linha da etapa 2, revisar o diff e confirmar
   o segundo commit e Push pelo ArP sob a mesma condição de autorização da etapa 2.
   Conferir que a ref remota coincide com o HEAD secundário.
6. No principal, executar Fetch pelo ArP e verificar novamente que somente as refs
   remotas avançaram, com HEAD, índice e arquivo preservados. Executar Pull pelo ArP;
   comparar HEADs, origin/main, ref remota e os bytes do conteúdo final. Ambos os
   clones devem ficar limpos e em sincronia. A main recebe apenas dois commits normais,
   sem force. Registrar seus OIDs reais, sem inventá-los nesta preparação.
7. Registrar evidência da interface separada das consultas CLI: operação, clone,
   horário, progresso, resultado, refs e status antes/depois. Um relato manual deve
   ser identificado como relato; consulta CLI sozinha não demonstra funcionamento
   pelo ArP. Em falha, conservar a fixture e o resultado, sem declarar rollback.

Consultas CLI auxiliares não substituem as ações do ArP. Exemplos para cada clone:

```sh
git status --porcelain=v1 --untracked-files=all
git rev-parse HEAD refs/remotes/origin/main
git ls-files --stage
git show :validacao-ssh-arp.txt
```

A última consulta só se aplica após o arquivo entrar no índice. Para a ref remota,
foi usado nesta preparação `git ls-remote --exit-code` do destino exato, limitado a
`refs/heads/main`, com BatchMode=yes, StrictHostKeyChecking=yes e ConnectTimeout=10.
Essas opções pertenceram às consultas CLI; a T060 precisa conferir o comportamento
real do ArP com a configuração da conta e suas políticas próprias.

## Limites, falhas e limpeza

Nenhuma alteração de senha/chave/known_hosts, instalação, shell remoto, exclusão do
remoto ou teste com dados profissionais integra este roteiro. Configurações da conta
podem direcionar conexão e executar comandos; não se promete snapshot do destino.
Fetch segue ADR 045; Pull/Push seguem ADR 022. Não habilitar configuração proibida
no projeto para contornar uma recusa.

Host desconhecido, chave recusada, TLS inválido, conflito e rejeição por divergência
já têm evidência sintética T057/T058. Não provocar esses erros mudando credenciais ou
o histórico deste alvo externo. Esta T060 cobre o caminho positivo SSH real; não é
prova de HTTPS real nem de todos os helpers/configurações da conta.

Interromper se aparecer conteúdo inesperado, worktree divergente, ref remota alterada
por terceiros, recusa de confiança ou falha de autenticação. Não repetir Push às
cegas; uma mensagem de erro pode chegar após uma alteração remota.

A fixture nova foi conservada para execução, não declarada removida. Após encerrar o
ArP e registrar os resultados, conferir manifest, caminhos e ausência de alterações
que precisem ser guardadas antes de descartar somente `/tmp/arp-us1-ssh-ocobl1qm`.
`/tmp` pode ser limpo pelo sistema, tornando necessária nova preparação. Os clones
originais e o repositório GitHub ficam sob controle do proprietário; não há exclusão
remota automática. Não gravar tokens, chaves privadas ou dumps de ambiente na evidência.
