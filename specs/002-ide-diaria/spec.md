# ArP 002 — IDE diária no Fedora

**Proposta de 15/12/2026** · [Plano](plan.md) · [Tarefas](tasks.md) · [Distribuição entre agentes](agentes.md)

O objetivo do ArP é permitir trabalhar um dia inteiro em PHP e Laravel no Fedora sem precisar abrir o PhpStorm. O primeiro marco é menor e observável. Em um projeto de demonstração, conseguir achar a classe, consultar outro arquivo sem perder a edição, salvar, usar o terminal, revisar o diff e criar um commit local. A versão pessoal candidata acrescenta retomada do trabalho e criação de arquivos.

A [PoC foi aceita](../../docs/poc/decision.md). O código existente é a base. O [MVP completo](../../docs/REQUIREMENTS.md) continua abrangendo R01–R10. A versão do manifesto do protótipo não comprova que uma versão pessoal já foi entregue.

## US1 · P1 · Trabalhar em vários arquivos

Como desenvolvedor, quero escolher uma pasta, expandir diretórios à esquerda e abrir arquivos em abas no centro. A busca abre o resultado na linha pedida mesmo com outra aba modificada. Reabrir o mesmo arquivo seleciona a aba existente. Uma aba preserva histórico de edição, posição e indicação de alterações ao perder foco.

**Aceite** — editar A, buscar B, abrir B, salvar B e voltar a A. O conteúdo de A continua em memória, o fechamento da janela permanece protegido e Ctrl+S salva apenas a aba ativa. Uma edição externa abre a opção de comparar. Conferir com a árvore e com o caminho manual. R01, R02, R04, R09 e R10.

## US2 · P1 · Seguir o código PHP

Quero encontrar um arquivo pelo nome, usar definição, referências e voltar ao ponto de partida. Em projeto confiável, a análise usa o alvo PHP selecionado, com o runtime do analisador separado. Se o Phpactor faltar ou o alvo não puder ser resolvido, o editor e a pesquisa continuam disponíveis.

**Aceite** — localizar uma classe em projeto Composer, seguir um método até outra aba, abrir uma referência, voltar à posição original e consultar um diagnóstico. Recusar destino fora do projeto. Registrar limitações dinâmicas de Laravel quando relevantes. R03 e R04.

## US3 · P1 · Executar e versionar na mesma janela

Quero alternar entre editor, terminal e Git pelo teclado. Quero escolher dois arquivos na árvore para comparar, abrir o arquivo de uma alteração Git, revisar staged e unstaged e confirmar um commit local. A comparação de disco identifica quando há alterações ainda em memória.

**Aceite** — alternar entre duas sessões de terminal sem perder saída, comparar dois arquivos, selecionar uma alteração salva, revisar o diff, fazer stage e confirmar localmente só o que foi revisado. Não incluir arquivos de demonstração sensíveis. A revogação de confiança encerra as atividades privilegiadas. R02, R05 e R06.

## US4 · P2 · Criar e retomar

Quero criar uma pasta e um arquivo PHP pelo explorador, ajustar fonte e indentação e retomar abas, posição e painéis ao escolher novamente a pasta. Metadados locais dependem da decisão de persistência. Recuperação de texto continua explícita.

**Aceite** — criação com nome já existente preserva o original. Fechar e reabrir a pasta restaura a posição em arquivos disponíveis, informa ausências e pede confiança de novo. Nenhum terminal, comando, envio ou gravação de texto inicia sozinho. R01, R02, R08 e R10.

## Limite da candidata pessoal

O fluxo começa com arquivos de demonstração. Uso profissional depende de estabilidade, backup e decisão do proprietário. O piloto de um dia é a medida de utilidade. Anotar cada motivo para sair do ArP, sua frequência e o impacto. Perda de dados, escrita fora da raiz e execução sem autorização impedem a entrega afetada.

O trabalho de IA permanece local com o mock atual. Git remoto autenticado, novos provedores, operações destrutivas, perfis avançados e distribuição pública ficam fora desta proposta. O [plano](plan.md) registra a sequência posterior.
