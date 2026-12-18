# Terminal e ferramentas
xterm.js para renderização, portable-pty para PTY real; shell padrão/configurável, cwd, resize, fluxo de entrada/saída, múltiplas abas, limites de scrollback e encerramento de processos. Terminal explícito em projeto confiável. Detectar PHP, Git, Composer, Phpactor, Node.js (build/opcional no uso), Docker opcional. Exibir caminho, versão, teste, configuração por projeto; não instalar automaticamente sem autorização.

Comandos personalizados: nome, ícone, ID, executável/args ou modo shell explicitamente autorizado, cwd, env por referência segura, atalho, confirmação e saída. Exemplos: php artisan optimize:clear; php artisan test; composer update; ./vendor/bin/pint; docker compose up -d; npm run build. Integração Docker avançada e execução remota ficam para depois.

## Serviço da PoC — T036

`src-tauri/src/services/terminal.rs` fornece sessões Linux com `portable-pty` 0.9.0,
shell absoluto executável e workspace confiável, até quatro sessões por workspace. Cada ID
pertence à janela e ao workspace de origem. Dimensões aceitam 1–500 linhas/colunas; entrada
tem limite de 64 KiB, e saída usa fila de 64 chunks de até 64 KiB com backpressure.
O fechamento descarta o consumidor, sinaliza membros da sessão Linux (inclusive grupos de
jobs), confirma saída e aguarda threads com prazo. PID e start time evitam identificar
processos apenas pelo número reutilizável. Falhas retornam erro, inclusive cleanup não confirmado.

O terminal opera com privilégios do usuário. O acompanhamento de sessão não é contenção de
daemons que criam outra sessão com `setsid`; esse caso não foi validado. UI xterm, Channels IPC,
revogação de confiança e teardown pela janela serão conectados na T039. Nesta etapa o serviço
é exercitado diretamente por testes Rust, sem novo comando shell exposto ao frontend.
Reprodução e resultados em [terminal.md](../poc/evidence/terminal.md).

## Abas de terminal

Em projeto confiável, mostrar o painel sem nenhuma aba já inicia uma sessão na pasta do projeto, com o shell interativo da conta; **+** abre outras. A segunda fonte é o ambiente do aplicativo. Se nenhuma fonte indicar um executável válido, a alternativa `/bin/sh` precisa de confirmação. A configuração pessoal do shell pode executar comandos ao abrir.

Cada aba mostra a pasta do shell principal. F2 ou duplo clique permite dar um apelido, Enter confirma e Esc cancela. O × dentro da aba encerra a sessão e fecha a aba; não há botão separado para encerrar. Recolher o terminal mantém os processos e revogar a confiança os encerra. Fechar a última aba deixa o painel vazio, sem reabrir sozinho até o painel ser mostrado de novo. Ctrl+Shift+T mostra e recolhe o painel. O limite é de quatro sessões por projeto. O divisor responde ao arraste e às teclas Home, End e setas. End amplia o terminal a 90% da altura central.
