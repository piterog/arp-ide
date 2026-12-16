# Investigação de atalhos — T018 em aberto

Data: 2026-12-07, Fedora 45/Wayland. O proprietário relatou que digitou `ação Café`, colou
caracteres não latinos e usou clipboard com sucesso, mas Ctrl+Z, Ctrl+Shift+Z e Ctrl+S não
funcionaram. Em seguida esclareceu que digitou nos campos **Título revisável** e **Corpo
revisável** do painel de IA. O relato se refere a esses inputs; o editor de arquivos ainda
não havia sido exercitado nessa rodada. O layout/método de entrada não foi informado.
Ctrl+S nesses campos não aciona o salvamento de arquivo, que pertence ao EditorPanel.
O comportamento de desfazer/refazer desses inputs não foi reproduzido nem declarado corrigido.

**Atualização posterior**: ao abrir o editor `manual.txt`, o proprietário confirmou que os
atalhos funcionaram. O problema então observado é de renderização após colagem, reproduzido
separadamente em [editor-layout.md](editor-layout.md). IME específico e demais cenários T018
continuam pendentes; não foi necessária alteração dos handlers de teclado.

O smoke integrado anterior salvava pelo botão, portanto não cobria a falha dos atalhos.
Sua aprovação não foi usada para aprovar o teclado. A janela manual e o texto foram mantidos
abertos. Foi solicitado esclarecer se o texto está na área Monaco ou no campo de caminho e
se o botão Salvar fica habilitado. A verificação posterior do arquivo `manual.txt` ainda
encontrou os bytes iniciais, sem a edição salva, coerente com o esclarecimento de que a
digitação ocorreu no painel de IA. Nenhuma falha dos atalhos do Monaco foi confirmada pelo
relato. O teste físico agora deve abrir `manual.txt` pelo campo Caminho relativo do arquivo.

## Reprodução isolada executada

```bash
npx wdio run tests/browser/wdio.conf.ts
```

Resultado final: **exit 0, 1 teste aprovado em 4,3 s**. Ambiente: MiniBrowser/WebKitGTK 2.54.3,
Monaco 0.58.0 real e código Vue do projeto via Vite. A fixture usa `mockIPC`/`mockWindows`
oficiais da API Tauri somente num navegador comum, sem privilégios nativos. Não modifica a
ponte imutável nem a capability/CSP da aplicação. Serviços escutam somente em loopback,
portas 1421/4446, com perfil XDG temporário e cleanup ao concluir.

O teste abre `shortcuts.txt` simulado, edita uma sentinela, confere o conteúdo antes/depois de
Ctrl+Z e Ctrl+Shift+Z e verifica o texto enviado a `file_save` por Ctrl+S. Registra eventos de
teclado apenas da janela de fixture. Observado:

```text
undo: true
redo: true
save: true
keydown target: inputarea monaco-mouse-cursor-text
Ctrl+Z: key=z, code=KeyZ, ctrl=true
Ctrl+Shift+Z: key=Z, code=KeyZ, ctrl=true, shift=true
Ctrl+S: key=s, code=KeyS, ctrl=true
commands: ... file_save, file_recovery_clear, workspace_mark_dirty
```

Esse resultado verifica Monaco/eventos WebKit e despacho frontend com IPC simulado. Não
comprova gravação no disco, entrada física do usuário, IME nem comportamento do release na
janela Tauri. O teste real integrado anterior comprova save pelo botão em arquivo descartável.
Não houve alteração do código de produção baseada apenas numa hipótese de foco/atalhos.

## Tentativas de infraestrutura e limites

- A primeira reprodução pela janela Tauri aguardou seleção nativa e terminou com exit 1,
  `invalid session id` após cerca de 120 s; não chegou a abrir o arquivo ou testar teclas.
- A tentativa de simular IPC dentro dessa janela não substituiu `invoke`, que é não gravável
  e não configurável. O teste não encontrou o formulário esperado. A ponte permaneceu intacta;
  a fixture foi movida para navegador comum com a API de mocks.
- O WebKitWebDriver inicialmente procurou MiniBrowser no caminho GTK 6 inexistente. A seleção
  explícita de `/usr/libexec/webkit2gtk-4.1/MiniBrowser`, sem filtro de nome de browser, e
  `--automation` corrigiu os erros de capabilities e timeout de criação da sessão.
  Nenhuma dessas tentativas foi contada como teste de teclado aprovado.
- Typecheck detectou um cast de tipo insuficiente no primeiro harness; foi corrigido na fixture.

Próximo passo: concluir a correção de layout registrada em `editor-layout.md` e os outros
cenários gráficos. A aprovação de T018, o aceite
dos atalhos e qualquer recomendação geral da PoC continuam pendentes.
