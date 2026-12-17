# ADR 019 · Shell da conta e pasta de cada terminal

**Aprovada pelo proprietário em 17/12/2026.**

## Contexto

Hoje [terminal_open](../../src-tauri/src/ipc/mod.rs) fixa `/bin/sh`. O ambiente herdado
pelo lançador gráfico pode diferir daquele de `arpi .`. No piloto, o usuário quer abrir
seu shell habitual, inclusive Fish, e reconhecer cada aba após mudar de diretório.

## Decisão proposta

Somente um gesto de início em um projeto confiável cria uma PTY. O Rust consulta pelo
UID o shell de login da conta e, se indisponível ou inválido, tenta `SHELL` herdado pelo
ArP. Cada candidato precisa ser um caminho absoluto para arquivo regular executável.
Se ambos falharem, oferecer `/bin/sh` apenas com confirmação explícita para essa abertura.
Revalidar fontes, posse da janela, confiança e limites ao confirmar. Se faltar alternativa
válida, devolver `TOOL_MISSING` com orientação. A WebView pode confirmar a alternativa,
sem fornecer executável, comando ou argumentos. Ignorar configurações de projeto na escolha.

Manter o argumento fixo `-i` e o diretório inicial fixado pelo descritor do projeto.
O terminal executa com os privilégios do usuário e pode carregar sua configuração
interativa, inclusive comandos e extensões pessoais. A confiança no projeto e a ação
explícita de iniciar a sessão continuam necessárias. Abrir o painel ou restaurar a sessão
da IDE não inicia processos.

Enviar à janela proprietária o nome e a origem do shell. Começar a aba com o nome da
raiz. Ao consumir a saída ou vencer a espera de 500 ms, observar `/proc/<pid>/cwd`
do líder no Linux no máximo duas vezes por segundo por sessão. Conferir PID e instante
de início antes e depois da leitura. Comunicar só alterações do último componente
válido (1–128 caracteres, sem separadores, controles ou sinais de direção) ou da
disponibilidade. Se a observação falhar, manter o último nome e sinalizar a falha.
Preservar bytes, ordem e controle de fluxo. Não publicar após o encerramento.

Os metadados não incluem caminho completo, mesmo após sair da pasta do projeto.
O próprio prompt e os comandos ainda podem mostrar caminhos ou segredos no terminal.
Apelidos de até 64 caracteres ficam em memória por aba. Manter até quatro sessões ou
reservas por projeto, grade de 1–500 linhas e colunas, entrada de até 64 KiB e fila
de 64 blocos de até 64 KiB. Revogar confiança encerra as sessões.

## Alternativas e consequências

Usar só `SHELL` pode escolher o shell errado ao abrir pelo menu. Permitir um caminho
no IPC ampliaria a execução de código. Interpretar títulos ou prompts aceitaria nomes
forjados por programas. Consultar o líder aproveita o fluxo existente e dispensa outro
temporizador. A indicação pode atrasar sob carga e descreve o shell principal, mesmo
durante uma sessão remota ou um shell aninhado.

## Evidências e aceite

[Serviço atual](../../src-tauri/src/services/terminal.rs) · [Pesquisa](../../specs/003-melhorias-piloto/research.md)
· [Contrato](../../specs/003-melhorias-piloto/contracts/interface.md)
· [Roteiro de demonstração](../../specs/003-melhorias-piloto/quickstart.md).
Validar precedência, alternativa, perfis Fish e Bash, isolamento, troca de pasta, saída
contínua e limpeza. Registrar resultados e perfis indisponíveis na [evidência da rodada](../evidence/003-melhorias-piloto.md).
