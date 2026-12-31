# ADR 032 — Proposta de histórico de branches conhecidas

**Estado:** direção aprovada pelo proprietário em 23/12/2026; não implementada. A ampliação dos contratos das ADRs [010](010-git-isolation.md), [011](011-git-history.md) e [012](012-git-branches-commits-conflicts.md) permanece condicionada aos portões desta ADR; não altera o escopo da [ADR 013](013-git-conflict-resolution.md) para conflitos.

## Objetivo e cobertura proposta

Mostrar histórico visual dos commits alcançáveis a partir das branches locais e das referências de acompanhamento remoto conhecidas no snapshot, incluindo branches divergentes e pais de merges. Não consultar rede. O painel informa que refs remotas refletem apenas o último estado local conhecido e podem estar desatualizadas ou permanecer após exclusão no servidor. Tags, refs arbitrárias e commits apenas alcançáveis por elas ficam fora do escopo aprovado da 1.0.

Para HEAD destacado, propor incluir também o commit corrente se não for alcançável das branches conhecidas; HEAD sem commit e lista vazia devem ser apresentados explicitamente. Referências simbólicas remotas, como `origin/HEAD`, não devem duplicar commits ou ser tratadas como branch independente sem uma decisão de apresentação. Formatos inválidos, refs que não apontem a commit, fronteiras shallow e limites de dados devem produzir erro ou indicação de cobertura conforme caso, sem omitir silenciosamente informações.

## Contrato e leitura propostos

1. Enumerar refs locais e remotas em cópia privada limitada, usando consultas fechadas do auxiliar isolado. Preservar regras de resolução segura, objetos, SHA-1/SHA-256, limites de snapshot e falha fechada das ADRs 010/011. Não estender privilégios de filesystem, rede, subprocessos ou argumentos sem demonstração e decisão específica. A WebView não escolhe ref, OID, caminho de saída ou opção Git arbitrária.
2. Validar nomes, tipo e OIDs no backend e derivar o conjunto de pontas a partir da própria cópia. Ordenar e deduplicar as pontas antes da consulta, impor limites explícitos à quantidade de refs, commits, metadados e bytes, e manter apenas entradas internas validadas. A ampliação não deve trocar por `--all` sem análise, pois isso incluiria refs fora da cobertura desejada.
3. Emitir IDs opacos de branches e commits vinculados a janela, workspace, geração de confiança e sessão de snapshot. OID completo pode ser dado de apresentação, mas não autoriza consulta arbitrária. Uma seleção de commit só pode alcançar nós efetivamente emitidos pela sessão ativa; validar novamente autorização antes de devolver metadados ou comparação.
4. Paginar sem duplicação ou perda usando ordenação e sessão estáveis; revalidar HEAD e identidade/conjunto de refs relevantes a cada continuação, e invalidar se mudarem ou se não for possível demonstrar consistência. Herdar inicialmente o teto de 50 nós por página, 10.000 posições e 10 minutos de cursor da ADR 011 como limites propostos, sujeitos a medições e revisão. Especificar limites de refs, e apresentar erro ou cobertura parcial explícita se forem excedidos. Não supor que leituras repetidas constituam snapshot atômico contra qualquer escritor externo.
5. Para detalhes de commit, definir consulta fechada, framing, limites de corpo, autor, caminhos e número de arquivos. Comparações e conteúdo por arquivo usam objetos identificados internamente e proteção equivalente à ADR 010; recusas para binários, links, submódulos, renomeações e tamanhos precisam ser explícitas. Não aceitar pathspec ou OID da UI como autoridade. Conteúdo e mensagens são dados não confiáveis.
6. Preservar cancelamento, timeout, limites de IPC e limpeza; fechar painel, trocar workspace ou revogar confiança invalida sessões e respostas atrasadas. Trabalhos acima dos limites não devem cair para leitura direta do `.git` original. Acrescentar limites de CPU, memória, disco e custo por página antes de aceite.

## Conflitos e mutações

Esta proposta não amplia resolução visual de conflitos além da ADR 013, nem altera criação/troca de branches ou adiciona reset/rebase/force push. Add/add, delete/modify, rename e demais tipos não suportados devem continuar identificados como tais e orientar resolução manual até decisão separada. Exibir uma branch remota não autoriza trocar automaticamente a branch local ou modificar rastreamento.

## Provas e aceite antes da implementação

- Fixtures SHA-1/SHA-256, refs soltas/empacotadas, branches locais e remotas divergentes, HEAD destacado/nascente, merges, shallow, refs simbólicas e commit apenas em tag. Conferir cobertura, topologia, ausência de duplicações e indicação de limites; não contar tag-only como branch.
- Testar invalidação por criação, remoção e alteração de ref entre páginas, cursor adulterado ou reutilizado, duas janelas, confiança revogada, cancelamento durante cópia/consulta e resposta atrasada. Verificar formatos malformados e conteúdo hostil sem vazamento ou execução.
- Revisar inclusão de refs remotas na cópia e impacto em alternates, replace refs, symlinks e limites; verificar identidade antes e depois da leitura, com limitações de corrida documentadas.
- Validar detalhes, paginação e arquivos com tamanhos e formatos suportados; testar interface por teclado, janela estreita e limites explícitos. Medir custo e uso de memória em fixtures declaradas.

## Alternativas e evidência

Manter somente HEAD preservaria o limite atual, mas não atende ao histórico de branches conhecido da spec 009. `git rev-list --all` seria simples, porém pode incluir tags e outras refs fora do escopo. A proposta usa apenas pontas enumeradas e validadas pelo backend, ao custo de controlar mais dados e invalidação.

`python3 tests/integration/git_history_refs_probe.py -v` passou em fixtures SHA-1/SHA-256 com pontas local e remota divergentes, ordenação topológica e commit exclusivo de tag excluído. A prova chama Git diretamente com OIDs internos da fixture: não usa snapshot, executor isolado, cursores, IPC, conteúdo hostil ou interface, e não comprova segurança do desenho. O proprietário aprovou a direção em 23/12/2026, condicionando as funcionalidades ao cumprimento dos portões.

A mesma prova foi ampliada nas duas famílias de objeto para refs empacotadas, `demo/HEAD` simbólico de fixture, inclusão explícita de commit destacado, merge com dois pais e clone local shallow. A enumeração direta excluiu a ref simbólica como ponta adicional e a tag isolada; o clone shallow revelou somente o commit da fronteira. São comandos Git diretos, sem sessão de snapshot, paginação ou isolamento do produto; não substituem os portões acima.

Também foram verificadas fixtures de HEAD nascente: o nome simbólico da branch inicial existe, mas não há ponta enumerada nem commit resolúvel. A interface ainda precisa representar o caso explicitamente.

Outra fixture leu uma ref, atualizou duas refs com uma transação `update-ref`, e leu a segunda ref depois: as duas leituras compuseram uma combinação do estado anterior e do posterior. Isso demonstra que leituras separadas não equivalem a uma captura coerente; não estabelece quais estados intermediários são observáveis dentro da transação nem comprova um protocolo de captura seguro.
