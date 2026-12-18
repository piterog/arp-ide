# 005 · Confiança lembrada, busca interna, Git à direita e árvore com ícones

Pedidos do proprietário de 18/12/2026, pontos 1 a 4. Aprovada em 18/12/2026, com as [ADR 023](../../docs/decisions/023-confianca-lembrada.md), [ADR 024](../../docs/decisions/024-busca-interna.md) e [ADR 025](../../docs/decisions/025-icones-de-arquivo.md). Escopo local no Fedora, uma pasta por janela.

## US1 · P1 · Não perguntar de novo em projeto já confiável

Ponto 1. Se eu já confiei numa pasta, reabri-la não deve mostrar o modal de confiança.

Aceite independente — em pasta descartável, confiar, fechar e reabrir pelo seletor e pela linha de comando: o projeto abre confiável, sem modal. **Revogar confiança** faz a próxima abertura perguntar. **Agora não** não grava nada. Pasta renomeada, ou removida e recriada no mesmo caminho, volta a perguntar. O registro fica nos dados privados do ArP, fora do projeto, sem o caminho em texto claro.

## US2 · P1 · Buscar no projeto sem programa externo

Ponto 2. Busca no projeto e Abrir arquivo não podem depender do ripgrep instalado no sistema.

Aceite independente — sem `rg` no sistema, buscar texto literal e regex, com filtros de extensão e exclusões, e abrir arquivo pelo nome. O comportamento atual é mantido: respeitar `.gitignore`, `.ignore` e `.git/info/exclude`; pular arquivos ocultos e binários; avisar quando um arquivo passa de 16 MiB; não seguir links nem atravessar outro sistema de arquivos; cancelar e limitar o tempo e o número de resultados. Regex inválida mostra erro claro. Registrar o tempo da busca na demonstração, que não deve piorar.

## US3 · P1 · Git à direita, com ícones, no estilo do GitKraken

Ponto 3. O painel Git abre à direita, com ações em ícones e organização inspirada no GitKraken: branches à esquerda, grafo de commits no centro e área de stage à direita.

- Barra de ícones com dica e nome acessível: Atualizar, Pull, Push, Nova branch, Histórico e Fechar.
- Painel redimensionável até 80% da largura da janela. Com 960 px ou mais, três colunas: branches locais (atual destacada, upstream e Pull/Push), grafo de commits com a linha **Alterações não commitadas** no topo, e stage com Não selecionadas, Selecionadas, Não rastreados e Conflitos. Cada arquivo tem ícone de status colorido (modificado, adicionado, removido, renomeado, conflito) e botões de ícone para selecionar, remover da seleção e comparar. Há botões para selecionar e remover tudo. Abaixo ficam resumo, descrição, **Commit de N arquivos** e a geração por IA da 004.
- Clicar num arquivo abre a comparação no centro, no lugar do grafo, com botão de voltar. Clicar num commit mostra seus arquivos.
- Abaixo de 960 px, as colunas viram abas de ícone: Alterações, Histórico e Branches.

Aceite independente — em demonstração descartável, todas as funções atuais continuam: stage, unstage, commit, comparação, histórico, comparação e troca de branches, conflitos, Pull/Push e IA. Tudo operável pelo teclado. Em modo restrito, sem ações Git. A referência é só de organização: sem nome, logotipo, ícones ou arte do GitKraken. Fora desta rodada: remotos, tags, stash, desfazer e refazer.

## US4 · P2 · Árvore de arquivos com ícones e ignorados esmaecidos

Ponto 4. Na árvore, cada arquivo mostra o ícone do seu tipo, e o que está no `.gitignore` aparece esmaecido.

Aceite independente — em demonstração com `vendor/`, `node_modules/` e `.env` ignorados, esses itens aparecem esmaecidos, mas continuam navegáveis, e o leitor de tela anuncia "ignorado". Mudar o `.gitignore` e recolher e expandir a pasta atualiza o estado. Funciona em modo restrito, porque só lê as regras, sem executar Git. Ícones para PHP, Blade, JavaScript, TypeScript, Vue, JSON, Markdown, YAML, XML, HTML, CSS e SCSS, imagens, SVG, shell, `.env`, lock, `composer.json`, `package.json`, arquivos do Git, Docker, SQL e texto, mais um ícone padrão e pastas aberta e fechada.

## Limites e qualidade

Respeitar a [constituição](../../.specify/memory/constitution.md) e os requisitos de segurança e desempenho. Não instalar pacotes do sistema. Dependências novas só as das ADRs 024 e 025. Regressões em pastas descartáveis, com bateria completa ao final e evidência registrada.
