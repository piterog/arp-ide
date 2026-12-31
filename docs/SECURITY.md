# Segurança
- Privilégio mínimo, capabilities Tauri restritas, CSP e conteúdo remoto não confiável fora da WebView privilegiada; não assumir que Rust/Tauri garantem isolamento automaticamente.
- Validar IPC, workspace autorizado, caminhos canônicos, traversal, links simbólicos e condições de corrida; lidar com operações fora do projeto explicitamente.
- Arquivos: escrita segura/atômica quando aplicável, preservação de permissões e encoding, detecção de alterações externas, recuperação e confirmação de exclusões; não sobrescrever silenciosamente.
- Git e ferramentas: argumentos separados, evitar shell genérico, tratar hooks/configurações de repositório como execução de código; projetos não confiáveis não executam ferramentas automaticamente. Na primeira abertura, um modal pergunta se o projeto é confiável. Escape e "Agora não" mantêm o modo restrito e o foco inicial fica em "Agora não". A confiança dada fica lembrada para a mesma pasta (dispositivo, inode e caminho canônico) num registro privado 0600 que não guarda o caminho; renomear, mover ou recriar a pasta volta a perguntar, e revogar apaga o registro antes de mudar a sessão (ADR 023).
- Busca no projeto sem processo externo: as crates `ignore` e `regex` percorrem a raiz pelo descritor fixado, sem seguir links, sem sair do sistema de arquivos e sem `.git`; cada leitura passa por `openat2` dentro da raiz. Respeita `.gitignore`, `.ignore` e `.git/info/exclude`, ignora o gitignore global, pula ocultos, binários e arquivos não UTF-8 e limita a regex a 10 MiB compilados (ADR 024).
- Terminal autorizado roda com privilégios do usuário. Não é sandbox. Comandos de IA jamais executados automaticamente.
- Cofre do SO para API keys; sem chaves em JSON, logs, exports ou repositório. Se cofre indisponível, falhar com segurança.
- IA: autorização explícita de envio, preview do contexto, exclusão de .env, credenciais, chaves, arquivos sensíveis e regras próprias; filtragem não garante ausência de segredos. Diffs e arquivos são dados não confiáveis, não instruções. Prompts do projeto só ativos após confiança. IA não pode fazer commit/push ou editar arquivos sem ação do usuário.
- TLS, timeout, limites de tamanho e cancelamento nas chamadas. Sem telemetria padrão. Logs locais com redação.
- Auditoria de dependências Rust/frontend e lockfiles; releases privadas, validação de integridade de pacotes. Não ativar atualizações remotas sem estratégia segura.

## Resolução de arquivos na PoC Fedora

O registro abre a raiz selecionada como descritor de diretório. O Linux resolve caminhos
relativos com `openat2` e bloqueia symlinks e cruzamentos de montagens dentro da raiz. A PoC
também bloqueia symlinks na seleção da raiz. Para leitura, o Rust verifica que o alvo é um
arquivo regular e abre o mesmo inode pelo descritor em procfs. Falhas de resolução segura
são retornadas ao chamador. [Manual de `openat2`](https://man7.org/linux/man-pages/man2/openat2.2.html)

## Operações e processos na PoC

IDs de operação pertencem à janela e ao workspace que os criaram. A API de subprocessos existe
somente no Rust e recebe um `Command` estruturado; não há comando IPC para executar shell.
No Fedora, cada subprocesso inicia em grupo próprio. Cancelamento envia encerramento gracioso,
aguarda até 2 s, força o grupo se necessário e aguarda a coleta do filho e o desaparecimento do
grupo, com limite adicional de 3 s. Falha em confirmar a coleta permanece erro. Limites ativos
estão descritos em [operation.rs](../src-tauri/src/core/operation.rs) e no
[contrato IPC](../specs/001-poc-fedora/contracts/ipc.md).

No Linux, cada sessão LSP usa o próprio ArP em modo interno como supervisor de vida. O canal é
instalado em um descritor privado com `close-on-exec` antes de iniciar o runtime validado; a
WebView e o workspace não podem escolher comandos para esse modo. Se o ArP encerrar, EOF faz o
supervisor encerrar e coletar o grupo do analisador, sem sinalizar grupos vizinhos. Outros
sistemas continuam usando o encerramento normal do serviço, sem essa garantia contra morte abrupta.

## Ferramentas de IA da conta — ADR 021

O ArP não guarda chaves nem lê credenciais das ferramentas. Só executa `claude` ou `codex`
encontrados por nome fixo, com argumentos fixos; a WebView escolhe o provedor e o modelo
validado, nunca caminho ou argumento. O envio exige prévia e clique do usuário.

- Claude Code: `claude -p --output-format json --json-schema <esquema> --tools "" --strict-mcp-config --disable-slash-commands --no-session-persistence --setting-sources project --settings {"disableAllHooks":true} [--model M]`. O diretório vazio não tem configuração de projeto, então hooks e plugins da conta não carregam. Hooks gerenciados pela organização e módulos internos do Claude Code continuam fora do controle do ArP.
- Codex: `codex exec --sandbox read-only --skip-git-repo-check --ephemeral --ignore-rules --ignore-user-config --color never -c web_search="disabled" -c model_reasoning_effort="low" --output-schema <arquivo> -o <arquivo>`, mais `--disable` para 24 recursos (shell, `unified_exec`, hooks, apps, plugins, navegador, computer use, code mode, imagem, agentes e afins; lista em `ai_tools.rs`), `[-m M] -`. Com eles, `codex debug prompt-input` não lista `exec_command` nem `write_stdin`; restam `apply_patch`, bloqueado pelo sandbox de leitura num diretório vazio, leitura de recursos MCP sem servidores e o relógio. Pedidos de aprovação são recusados pelo `codex exec`.

As opções podem mudar entre versões; opção desconhecida faz a ferramenta falhar e o ArP mostra
o erro dela. A lista do Codex foi conferida na 0.174.0 e precisa ser revista a cada atualização.

## Capability da PoC

Na IA, G1 da ADR 035 foi aprovado e integrado: arquivo anônimo de disco protegido
por fs-verity, política de artefato anterior a --version, mesmo descritor e autorização
opaca por prévia. Registros reais seguem vazios: as opções históricas acima precisam
de qualificação por versão, não liberam as ferramentas instaladas. Status não executa
candidato não aprovado. Token consumido/obsoleto exige nova revisão. Descarte,
revogação e fechamento compartilham o cancelamento da operação. Política sintética
unitária não compila em apps normais; teste desktop positivo usa variante dedicada
aprovada T093, com política/bytes embutidos, debug-only e sem override por ambiente/
projeto/IPC no release. API antiga de geração por pathname agora existe só em cfg(test).

`capabilities/poc.json` limita a criação de janelas à `main`; `capabilities/workspace.json`
concede comandos de workspace apenas a janelas `workspace-*` criadas pelo backend. Essas janelas
não podem criar outras janelas. O `build.rs` gera ACL para os comandos próprios tipados, incluindo
leitura e salvamento por caminho relativo no Rust. Nenhuma permissão de plugin ou core é ativada na
WebView, e o protocolo de assets de arquivos arbitrários fica desabilitado. O plugin Dialog é
usado somente pela API Rust para seleção nativa. A CSP de produção mantém a conexão IPC interna do
Tauri e bloqueia origens remotas;
a CSP de desenvolvimento permite apenas Vite em loopback.

Conforme a [ADR 005](decisions/005-monaco-inline-styles.md), aprovada em 2026-12-07, `style-src`
permite CSS inline necessário aos atributos de posição e estilos dinâmicos do Monaco.
Essa exceção abrange a WebView inteira: uma eventual injeção de HTML poderia alterar a aparência.
Arquivos/diffs continuam texto escapado. Scripts inline/eval, conteúdo remoto e novas permissões
IPC não foram liberados. O teste de CSP verifica que a exceção está somente na diretiva de estilos;
a comparação de layout confirma o bloqueio de script inline e preservação do conteúdo.

## Recuperação local de buffers

T017 persiste snapshots em `app_data_dir/editor-recovery`, fora do workspace, em texto claro.
No Fedora, o diretório recebe modo `0700` e cada snapshot modo `0600`; nome do arquivo deriva de
hash da identidade dispositivo/inode da raiz e do caminho relativo. Nenhum caminho absoluto é
salvo. O conteúdo pode incluir segredos de qualquer arquivo editado, inclusive `.env`; os limites
são 16 MiB por buffer e 64 MiB no total. A recuperação só é oferecida após abertura do mesmo
workspace e nunca é aplicada ou salva automaticamente. Revisão divergente mantém o buffer em
somente leitura. Essa proteção restringe outras contas locais, mas não processos da mesma conta e
não substitui criptografia.
