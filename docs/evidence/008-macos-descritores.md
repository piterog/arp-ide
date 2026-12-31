# Experimento de descritores · 21/12/2026

O proprietário aprovou a direção da [ADR 026](../decisions/026-piloto-macos.md). O protótipo [macos_path_probe.py](../../scripts/poc/macos_path_probe.py) é isolado em `scripts/poc`, atua apenas nas fixtures criadas pela suíte e não é usado pelo aplicativo nem exposto no IPC. A implementação de produto para macOS continua indisponível.

## Execução no Fedora

`python3 -m unittest discover -s tests/integration -p 'macos_path_probe_test.py' -v`: seis testes passaram em Python 3.15.2. O experimento leu arquivo regular pela cadeia de descritores, recusou caminhos absolutos, `..`, componentes inválidos e links simbólicos, e recusou FIFO aberto sem bloqueio. A suíte também demonstrou duas limitações esperadas:

- Um arquivo com hardlink dentro da fixture pode ter outro nome fora da raiz; comparar `st_dev` e usar `O_NOFOLLOW` não detecta sua origem.
- Um descritor de diretório já aberto continua permitindo leitura após esse diretório ser renomeado para fora da raiz. O teste demonstra o comportamento na sequência específica; não é prova de defesa contra corridas.

`python3 -m unittest discover -s tests/integration -p '*_test.py'`: 19 testes passaram, incluindo os seis acima. `python3 -m py_compile` dos dois arquivos e a verificação de formato do workflow passaram.

## macOS e isolamento Git

O [workflow independente](../../.github/workflows/macos-path-probe.yml) executou no GitHub Actions e [passou no commit `47ae356`, branch `003-melhorias-piloto`](https://github.com/piterog/arp-ide/actions/runs/50868879334). A página informa sucesso do job e duração de execução de 8 segundos; o log completo e as versões exatas do sistema/Python exigem autenticação e não foram consultados. Como o job executa a suíte sem mascarar erros, o sucesso confirma os seis cenários do experimento no runner macOS ARM64, incluindo os dois testes que demonstram limitações, e não segurança geral. Não se testou montagem, ACL, dispositivos, alterações concorrentes generalizadas, salvamento, durabilidade ou isolamento de processos.

Para o Git, a ADR aponta a investigação de XPC com sandbox próprio; ainda não há comprovação de assinatura, acesso ao snapshot, rede, descritores e sentinelas. A implementação e liberação do recurso dependem dessas evidências; não se usa `sandbox-exec` como solução presumida.

## Nova rodada · hardlinks e auxiliar XPC

Após a execução `47ae356`, o protótipo passou a rejeitar um arquivo que já tenha mais de um link. Um novo teste demonstra que a contagem pode mudar depois da verificação; a rejeição inicial não garante proteção contra uma alteração concorrente. A suíte ampliada de sete casos passou no Fedora e no [runner macOS para o commit `0c42acb`](https://github.com/piterog/arp-ide/actions/runs/50880060260). O teste de diretório movido agora também comprova que a identidade correspondia imediatamente antes da movimentação.

Foi preparado um [experimento XPC inicial](009-macos-xpc.md), independente do produto. No macOS, um cliente iniciou um serviço XPC assinado ad hoc e recebeu uma resposta fixa. O experimento não verifica contenção Git.

## Fundação 008 · revalidação e flags nativas · 22/12/2026

Foram acrescentados testes com troca de diretório por outra thread, substituição da entrada, symlink e verificação simulada de dispositivo diferente. No Fedora, os dois testes de revalidação falharam inicialmente com `AttributeError`, como esperado antes do protótipo; depois da implementação de `parent_entry_matches`, os 11 testes da suíte passaram. Uma revalidação detectou a substituição depois da troca, mas a prova sincronizada demonstrou que uma verificação bem-sucedida não impede a movimentação antes do uso do descritor. O teste de outro dispositivo usa mock: **nenhuma montagem real foi criada ou validada**.

Pesquisa em [código-fonte XNU da Apple](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/vfs/vfs_vnops.c) e no [manual `openat` de macOS](https://man.freebsd.org/cgi/man.cgi?query=openat&sektion=2&manpath=macOS+26.7) identificou as flags candidatas `O_NOFOLLOW_ANY`, `O_RESOLVE_BENEATH` e `O_UNIQUE`. Foi preparada [prova nativa](../../scripts/poc/macos-native-flags.c), em fixtures descartáveis, para verificar suporte e casos de links, travessia, hardlink e movimentação posterior. Ela falha explicitamente como inconclusiva quando as flags não estão disponíveis; não é código de produção. No Fedora, a compilação C e o retorno 77 de plataforma não suportada passaram; verificou-se também sintaxe do ramo nativo com macros simuladas, o que não é compilação Darwin. **O ramo Darwin dessa prova ainda não foi compilado nem executado**; disponibilidade no SDK e kernel do runner é desconhecida. Mesmo em caso de sucesso, o teste não estabelece proteção geral contra movimentações posteriores, montagens, ACL ou operações de gravação.

`python3 -m unittest discover -s tests/integration -p '*_test.py'`: 24 testes passaram no Fedora. O workflow agrupado foi atualizado e enviado no commit `d55b341` para rodar a prova nativa após os testes Python. A proteção do produto continua bloqueada até existir desenho concreto demonstrado e aceito.

### Verificação automática isolada

A [execução 51057849983](https://github.com/piterog/arp-ide/actions/runs/51057849983), commit `1a4c7cf` na branch de validação, registrou falha no job de caminhos. Dez casos Python foram visíveis como aprovados nas anotações públicas; o limite de anotações truncou o restante, incluindo o resultado da prova nativa e a causa da falha. Não há base para afirmar que a suíte inteira passou, que as flags foram compiladas ou que a causa é sua ausência. O job XPC ainda aguardava runner ao registrar este resultado. Uma [nova execução](https://github.com/piterog/arp-ide/actions/runs/51058290076) do commit `b5d85cc` agrupa cada log em uma anotação para permitir diagnóstico; aguardava runner. Nenhum desses resultados altera os portões da ADR.

## Reproduzir no Mac

Disponibilizar o novo workflow e ambos os arquivos Python na branch padrão e na branch de teste, conforme requisitos de `workflow_dispatch`. Executar manualmente **Experimento de descritores macOS**; ele registra commit, sistema, arquitetura e versão Python antes de rodar os testes. Os testes de hardlink e renomeação descrevem limitações; o fato de passarem não indica proteção contra essas condições.
