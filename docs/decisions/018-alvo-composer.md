# ADR 018 · Alvo de análise definido depois de selecionar a pasta

**Aprovada pelo proprietário em 17/12/2026.**

## Contexto

A [ADR 017](017-arpi.md) escolhe o primeiro PHP da lista na CLI. No piloto, uma pasta com PHP 8.2 abriu como PHP 7.0. O seletor manual também exige uma escolha antes de conhecer o projeto. Propomos substituir essa regra e manter a CLI, a raiz privada e a abertura sem confiança.

## Decisão proposta

Na CLI e no seletor, fixar a raiz no Rust e ler apenas o arquivo regular `composer.json` dessa raiz por descritor confinado, sem seguir links. Permitir essa leitura antes da confiança. Limitar a 256 KiB mais um byte para detectar excesso, com prazo de dois segundos fora da UI. Invalidar a resposta ao cancelar, fechar ou trocar de projeto. Nenhuma execução de Composer, PHP ou scripts na detecção.

Aplicar a [tabela de restrições](../../specs/003-melhorias-piloto/research.md) inteira. Preferir plataforma compatível, depois versão exata ou piso simples declarado. Comparar patches antes de reduzir a major.minor, cruzar Laravel com a matriz suportada e indicar a origem. Em dúvida, exibir motivo fechado, preservar sugestão PHP válida e permitir escolher ou adiar. O usuário pode editar enquanto a análise está pendente. Reavaliar a cada abertura.

Retirar o alvo do pedido de abertura e retornar rótulo sanitizado de até 128 caracteres, estado e geração conforme o [contrato](../../specs/003-melhorias-piloto/contracts/interface.md). Exibir o nome final da pasta e sufixo do ID, sem expor a raiz, o manifesto ou erros internos. Adicionar exclusivamente `workspace_set_target`, validando janela, vida, geração e par PHP/Laravel no Rust. A escolha vale nesta abertura e preserva a confiança corrente. Serializar com o ciclo do LSP, confirmar a parada antes de mudar, invalidar resultados anteriores e reanexar os buffers somente com confiança e alvo definido.

## Consequências e verificação

O nome final da pasta ficará visível na janela e em capturas de tela. Um piso declarado pode divergir do PHP de produção. O ajuste manual cobre esse caso e restrições fora do subconjunto. PHP instalado e lockfile também podem divergir. O runtime do Phpactor continua independente. Atualizar simultaneamente os dois lados do IPC e testar arquivos adversos, duas janelas, cancelamento, revogação e troca durante inicialização antes de concluir a história.
