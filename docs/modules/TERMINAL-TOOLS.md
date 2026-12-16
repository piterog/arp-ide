# Terminal e ferramentas
xterm.js para renderização, portable-pty para PTY real; shell padrão/configurável, cwd, resize, fluxo de entrada/saída, múltiplas abas, limites de scrollback e encerramento de processos. Terminal explícito em projeto confiável. Detectar PHP, Git, Composer, rg, Phpactor, Node.js (build/opcional no uso), Docker opcional. Exibir caminho, versão, teste, configuração por projeto; não instalar automaticamente sem autorização.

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

A interface permite até quatro abas por workspace, cada uma com uma sessão independente. Uma
aba nova abre seu shell somente após o usuário acionar **Abrir terminal**. Ao alternar abas as
outras sessões continuam ativas; fechar a aba encerra a sessão associada, e a revogação de
confiança encerra todas. Recolher o painel conserva o terminal. Ao voltar, o painel
recalcula o tamanho. Se uma aba e o projeto fecharem ao mesmo tempo, o serviço compartilha
o resultado do encerramento concluído e mantém visíveis as falhas de limpeza.
Ver [verificação no Fedora](../evidence/002-ide-diaria.md). Shell configurável e comandos
personalizados continuam pendentes.
