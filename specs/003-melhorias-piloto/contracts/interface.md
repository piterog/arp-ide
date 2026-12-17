# Contratos propostos · 003

Os tipos e limites seguem o [modelo](../data-model.md). Alterações de IPC devem atualizar Rust, TypeScript, validadores e consumidores na mesma entrega. Para novo comando, incluir `src-tauri/build.rs`, `src-tauri/permissions/poc.toml`, allowlist e handler, com regressão em `src-tauri/tests/ipc.rs`. Nenhuma permissão genérica.

## US1 · Abertura e análise

- `workspace_open({startup?: boolean}) → Workspace | null`. Consulta inicial somente da janela principal. Sem seleção inicial retorna nulo. Na abertura manual usar o diálogo nativo e distinguir cancelamento. A CLI mantém zero ou uma pasta. Em ambos os casos fixar a raiz antes da leitura. Remover o par obrigatório do pedido antigo. A consulta inicial nunca reabre um projeto fechado.
- Migrar o retorno plano PHP/Laravel para `Workspace.analysis` e acrescentar `Workspace.label`. Não expor caminho absoluto, conteúdo do manifesto ou erros brutos. Atualizações de confiança devolvem a mesma identidade e o estado corrente. Mostrar nome e sufixo no rodapé, inclusive sem arquivo ativo. Permitir ler o rótulo completo com foco.
- `workspace_set_target({workspaceId, generation, target}) → Workspace`. Janela proprietária, workspace vivo, geração vigente e par suportado. Seleção manual não concede confiança. Serializar mudança com o ciclo de vida do analisador. Parar o anterior antes da troca, manter erro visível se a parada falhar, reanexar documentos abertos sem substituir buffers, bloquear callbacks antigos. Só iniciar análise com alvo definido e confiança explícita.
- Recusa de outro dono gera `UNAUTHORIZED`, par inválido `INVALID_INPUT` e geração obsoleta `CONFLICT`. Falhas de detecção produzem projeto aberto com análise pendente. Expor “Escolher versão” no rodapé e “Depois” no aviso. Preservar edição, busca, fechamento e restauração em ambos os estados.

## US2 · Menu e atalhos

| Superfície | IDs e comportamento propostos |
| --- | --- |
| Arquivo | `project.open` abre pasta sem projeto ativo. `files.quickOpen` (Ctrl+P) abre por nome e dá acesso a `files.openPath` para caminho relativo. `files.recent` (Ctrl+E), `editor.save` (Ctrl+S), `editor.close` e `project.close` usam o estado da janela. Manter Nova janela na principal. |
| Editar | `edit.copy`, `edit.cut`, `edit.paste` e `settings.open`. Preservar Ctrl+C/X/V nativos. Restituir foco e seleção. Recortar só após cópia bem-sucedida. Bloquear mutações em leitura, sem destino ou com revisão obsoleta. |
| Exibir | `git.toggle` (Ctrl+Shift+G) e `terminal.toggle` (Alt+F12). Alternar visibilidade e foco, sem iniciar PTY nem executar operação Git por atalho. `git.openCommit` (Ctrl+K) mantém contexto atual e exige confiança. |
| Sobre | `about.open` abre diálogo com marca, nome e versão real, inclusive sem pasta. Esc fecha e devolve foco. |

Arquivo vem primeiro. Exibir é uma proposta para tornar os atalhos descobríveis. Fornecer navegação por setas, Enter, Esc, foco visível e ajuda para itens desabilitados. Manter os demais atalhos cadastrados. Evitar captura em campos, xterm e diálogos, preservando Alt+F12 onde já funciona. Abrir arquivo continua restrito à raiz. Recentes continuam limitados à abertura atual. Proteger o fechamento de arquivos alterados. Nenhum acesso global à área de transferência em segundo plano. Se a API de edição falhar, preservar texto e informar a ação disponível.

## US3 · Terminal

- `terminal_open` mantém workspace, linhas e colunas. Adicionar apenas a opção fechada de confirmar o shell alternativo se a resolução falhar. O backend revalida as opções, confiança e limite de sessões. Responder com TerminalInfo e nome/origem do shell. Proibir caminho, comando e argumentos da UI. Erro sem alternativa válida retorna `TOOL_MISSING` com orientação.
- `terminal_output` mantém identidade, ordem e controle de fluxo. Anexar alteração opcional do nome da pasta ao quadro, ou emitir quadro de diretório quando o recebimento expirar e houver alteração. Não publicar após fechamento. Tratar falha de observação separadamente de saída do processo.
- `+` inicia uma sessão por gesto em projeto confiável. Sem sessão, exibir a ação inicial. Botão × acessível ao fim de cada aba, fora do botão de seleção. Chamar `terminal_close` por ID e só remover após confirmação. Falha mantém a aba. Fechar a última deixa o painel vazio com +. Recolher e alternar abas preserva processos. Revogar confiança encerra todos.
- Duplo clique ou F2 inicia edição. Enter confirma, Esc cancela e foco perdido cancela. Não enviar essas teclas à PTY. Apelidos iguais não misturam sessões.

## US4 e US5 · Apresentação

`getLayout` e `restoreLayout` preservam a sessão v1 e a dimensão desejada. Medir o contêiner central real, sincronizar arraste, Home/End, setas, CSS e valores ARIA. Ajustar xterm após nova geometria e limitar a PTY a 1–500 linhas e colunas. O assistente estreito conserva a própria regra.

A mesma marca aprovada aparece nas boas-vindas, em Sobre e no PNG de `src-tauri/icons/icon.png` consumido pelo pacote e pelo lançador. Nome, identificador do aplicativo e comando `arpi` permanecem iguais.

## Inventário conferido na base 002

| Fronteira | Comportamento encontrado | Migração e responsável |
| --- | --- | --- |
| Abertura | App usa `#target`, `workspace-open`, `workspace-trust` e `workspace-close`. Rust valida `phpTarget` obrigatório antes de consultar startup ou abrir o portal. A resposta expõe o par plano. | A (US1) migra abertura, tipos Workspace, IPC e rodapé. B (US2) reutiliza as ações no menu e migra seus seletores após A. |
| Arquivos e editor | `#relative-file-path` fica no formulário fixo da toolbar. QuickOpen já oferece abas, arquivos e recentes. Os botões das abas fecham por caminho. | B move o caminho para QuickOpen e expõe fechamento da aba ativa. Atualizar consumidores browser e desktop que preenchem o formulário ou acionam botões da toolbar. |
| Teclado | Registro associa cada comando a uma combinação obrigatória. Existem Ctrl+S/P/E/K/B, Alt+Seta esquerda/F7/F12, Ctrl+Shift+F e Ctrl+Alt+I. A guarda de App exige projeto para todos. | B separa catálogo e atalhos, acrescenta Git, menus e Sobre, preserva contextos, diálogos e composição. |
| Terminal | O IPC passa /bin/sh ao serviço. A aba inicial é montada sem PTY. Os testes usam terminal-open/close dentro da sessão e terminal-add/remove no painel. A saída trafega por terminal_output com canal da janela. | C (US3) migra protocolo, consumidores e seletores para criar/encerrar por ID. Em poc.spec, two-workspaces e terminal-comparison, B migra menu primeiro e C ajusta as abas depois. |
| Altura | WorkbenchLayout limita a preferência a 500 px e a trilha CSS a 55vh. O Rust recusa bottom acima de 500. FitAddon já observa o host em TerminalSession. | Coordenação (US4) integra geometria e ARIA, revisa redimensionamento da PTY após C liberar TerminalSession. |
| Marca | Boas-vindas têm SVG embutido. Sobre ainda não existe. | A (US5) integra a escolha visual após aprovação e B entrega a superfície Sobre. |

As alterações compartilhadas em App.vue, EditorPanel.vue e workspace.spec seguem A → B. Em poc.ts e ipc/mod.rs, A integra Workspace e C integra Terminal em seguida. A atualiza language-channel.spec antes da migração dos menus por B. A coordenação consolida evidências por história e a raiz registra tarefas concluídas.

## Disponibilidade da janela

| Ação | Sem pasta | Com pasta sem confiança | Com confiança | Fechando |
| --- | --- | --- | --- | --- |
| Abrir projeto / nova janela | Abrir pelo portal. Nova janela somente na principal | Só nova janela na principal | Igual | Aguardar |
| Sobre | Disponível | Disponível | Disponível | Aguardar |
| Preferências, abrir arquivo, recentes, busca | Indisponíveis | Disponíveis na pasta atual. Recentes da abertura | Igual | Aguardar |
| Salvar / fechar aba / fechar projeto | Indisponíveis | Salvar exige aba editável, fechar aba exige aba ativa. Confirmar fechamento com alteração | Igual | Bloquear reentrada e aguardar gravação/limpeza |
| Copiar, recortar e colar | Sem editor de arquivo | Conforme seleção e controle de origem. Mutação exige revisão atual e destino editável | Igual | Desabilitados |
| Mostrar Git ou terminal | Indisponível | Abrir e recolher o painel | Igual | Desabilitado |
| Operação Git / criar PTY | Indisponíveis | Indisponíveis | Gesto explícito, projeto da janela e limites do serviço | Recusar novas operações, confirmar a parada |
| Ajustar alvo / solicitar LSP | Indisponíveis | Escolha manual em projeto vivo, LSP suspenso | Escolha manual, LSP somente com alvo definido | Invalidar callbacks e concluir parada |
| Divisor inferior | Ausente | Disponível quando há painel inferior visível | Igual | Suspender gestos |

App centraliza estado ocupado, projeto, aba e sobreposições. A disponibilidade no menu e no teclado deve acompanhar as mesmas condições. Rust usa a janela fornecida pelo Tauri em cada chamada, confere posse e vida do workspace, valida a operação e confirma o encerramento. A decisão D1 cobre leitura pré-confiança e transição de alvo. D2 cobre origem do shell, confirmação e metadados da pasta. D3 cobre a faixa salva em v1 e o comportamento no retorno a binário antigo. O painel, sua visibilidade e as ações de edição seguem as permissões atuais.
