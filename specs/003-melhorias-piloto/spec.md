# 003 · Melhorias do piloto do ArP

Anotações do proprietário de 16/12/2026. As prioridades e as escolhas de interação são propostas para revisão. Escopo local no Fedora, uma pasta por janela. [Plano](plan.md) · [Fila](tasks.md)

## US1 · P1 · Abrir o projeto sem escolher PHP antecipadamente

Pontos 2 e 4. Quero usar `arpi .`, `arpi pasta` ou o seletor e reconhecer a pasta aberta no rodapé. A versão de análise deve vir do Composer quando possível. Se faltar uma resposta segura, quero escolher depois de abrir a pasta e poder adiar sem perder o editor. Usar o mesmo fluxo em outra janela.

Aceite independente — abrir duas pastas com o mesmo nome em locais diferentes, distingui-las pelo rodapé, fechar e verificar limpeza. Em projeto com versão suportada, nenhum seletor. Sem manifesto, com restrição inconclusiva ou arquivo inválido, uma pergunta contextual por abertura e escolha revisável. Nunca assumir PHP 7.0 silenciosamente. Confiança e runtime continuam separados do alvo.

## US2 · P1 · Trabalhar pelo menu e teclado

Pontos 3 e 5. Quero Arquivo como primeiro menu, com abrir projeto, abrir arquivo, recentes, salvar, fechar aba e fechar projeto. Editar oferece copiar, colar, recortar e preferências. Sobre mostra a versão do editor. Quero atalhos visíveis para Git e terminal.

Aceite independente — substituir o formulário permanente por ações de menu, abrir por nome e caminho relativo, reabrir recente e proteger alterações. Operar os menus sem mouse, editar a seleção correta, conferir versão e alternar os dois painéis sem criar processos. Comandos indisponíveis indicam o motivo.

## US3 · P1 · Usar o terminal habitual

Pontos 6, 7 e 8. Quero iniciar meu shell padrão, inclusive Fish, identificar a pasta atual de cada sessão, renomear a aba por duplo clique e usar + e × para criar e fechar.

Aceite independente — abrir duas sessões em projeto confiável, mudar a pasta de uma, renomear a outra e fechar uma aba inativa e depois a última. Verificar perfil Fish e perfil Bash. Recolher preserva sessões. Sem confiança, nenhum shell inicia.

## US4 · P2 · Ampliar o terminal

Ponto 9. Quero arrastar o terminal até pelo menos 90% da altura útil e voltar ao editor.

Aceite independente — atingir 90% da área de trabalho entre cabeçalho e rodapé, inclusive por teclado, reduzir, redimensionar a janela e reabrir a pasta preservando uma dimensão válida. Manter controles acessíveis e sessões vivas.

## US5 · P2 · Reconhecer o ArP

Ponto 1. Quero uma marca original de arpia em neon. Direção proposta para a primeira prova visual — cabeça de harpia brasileira com crista e silhueta legível em tamanho pequeno.

Aceite independente — comparar a proposta na abertura, em Sobre e como ícone no Fedora, em fundos claros e escuros. Registrar a escolha do proprietário antes de substituir a marca.

## Limites e qualidade

Respeitar a [constituição](../../.specify/memory/constitution.md), R01–R06 e R08–R10 conforme aplicáveis. Exigir regressões por história e demonstrações descartáveis no Fedora. Registrar erros, cancelamento, conflitos de foco, sigilo de caminhos, perda de alterações e processos residuais. Sem instalar dependências, executar Composer, transmitir projetos ou ampliar confiança automaticamente. O relato orienta esta rodada e não encerra o piloto.
