# ADR 021 · IA pelas ferramentas instaladas na conta

**Aprovada pelo proprietário em 18/12/2026.**

## Contexto

A [geração de commit](../modules/AI.md) ainda é uma simulação determinística em
[ai_mock.rs](../../src-tauri/src/services/ai_mock.rs). O plano previa provedores por API
com chaves no cofre. O proprietário já usa Claude Code 2.1.352 e Codex CLI 0.174.0 com a
própria assinatura. Ele pediu uma área para configurar a IA do PC e o modelo
([spec 004](../../specs/004-ia-e-git-rapido/spec.md)). Em 18/12, um teste com Ollama local
nesta máquina (i7-1355U, só CPU) levou 82 s com um modelo 3B para um diff de 800 tokens,
longe da meta de 5 a 10 s.

## Decisão proposta

Aceitar só dois provedores fechados, `claude` e `codex`. A WebView envia apenas o
identificador do provedor e o nome do modelo, nunca caminho, comando ou argumento. O Rust
procura o nome fixo nos diretórios do `PATH` da conta e em `~/.local/bin`. O candidato
precisa ser arquivo regular executável, pertencente ao usuário ou ao root. A versão vem
de `--version`, com prazo curto. O modelo é opcional, tem de 1 a 64 caracteres
`[A-Za-z0-9._:-]` e segue como argumento separado. Vazio usa o padrão da ferramenta.

Gravar a escolha em `workbench/ai.json` nos dados da aplicação, com `schemaVersion: 1`.
O projeto continua definindo idioma, formato e prompt em `.arp/settings.json`. Os campos
`provider` e `model` do projeto continuam sem efeito. A área de IA mostra o aviso de que
modelos leves bastam para mensagens de commit.

A geração só começa depois da prévia e da confirmação já existentes: diff staged, exclusões
de segredos, limites e verificação do índice. O processo roda em diretório temporário
privado e vazio, em grupo próprio, com o prompt pela entrada padrão. O prazo é de 120 s e
a saída fica limitada a 256 KiB. O cancelamento encerra o grupo. A resposta passa pelo
esquema atual de título, corpo e resumo e é tratada como dado não confiável.

- Claude: `claude -p --output-format json --json-schema <esquema> --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence [--model M]`.
- Codex: `codex exec --sandbox read-only --skip-git-repo-check --ephemeral --ignore-rules --output-schema <arquivo> -o <arquivo>`, com as ferramentas de shell, apps, navegador e MCP desligadas por `-c features.*=false` e `[-m M] -`.

As regressões usam executáveis falsos que registram os argumentos recebidos. Antes de
liberar cada provedor, uma chamada real com conteúdo sintético precisa demonstrar que
nenhuma ferramenta nem comando foi executado. Se isso não for garantido para o Codex, ele
fica indisponível até nova decisão. O ArP não lê nem guarda credenciais: o login é feito
na própria ferramenta, pelo terminal.

## Alternativas e consequências

APIs diretas exigiriam chaves no cofre e cobrança separada da assinatura. Ollama ou
llama.cpp ficariam muito acima da meta de tempo nesta máquina. O Codex pode voltar a usar
um modelo local depois por `--oss`. Embutir um modelo traria uma dependência pesada.

O diff staged filtrado sai do PC para a Anthropic ou para a OpenAI, sob a conta e os termos
do usuário. A filtragem não garante ausência de segredos. Hooks e plugins de usuário do
Claude Code ainda podem rodar, porque `--bare` não aceita login por assinatura. As
ferramentas podem mudar opções entre versões; o ArP verifica a versão e falha com mensagem
clara. O consumo de cota não é mensurável pelo ArP e não será estimado.

## Nota de implementação · 18/12/2026

A primeira verificação no Codex 0.174.0 mostrou que `-c features.*=false` não bastava: o modelo
ainda receberia `exec` em JavaScript com `exec_command` aninhado. A implementação passou a usar
`--disable` para 24 recursos, além de `--ignore-user-config`, busca na web desligada e esforço
baixo. No Claude Code foram somados `--setting-sources project` e `disableAllHooks`, o que
impede hooks e plugins da conta sem exigir `--bare`. O consumo passou a ser mostrado quando a
ferramenta o informa, sem estimativa. Comandos finais em [SECURITY](../SECURITY.md).

## Evidências e aceite

Regressões com executáveis falsos para detecção, argumentos, prazo, cancelamento, saída
inválida e ausência de login. Uma chamada real por ferramenta, com autorização e conteúdo
sintético, registrando o tempo com modelo leve na evidência da rodada.
