# ADR 031 — Proposta de descarte e stash Git

**Estado:** direção aprovada pelo proprietário em 23/12/2026; não implementada. Relacionada às ADRs [009](009-git-file-comparison.md), [010](010-git-isolation.md) e [013](013-git-conflict-resolution.md) e à [spec 009](../../specs/009-fedora-git-ia-1-0/spec.md). As provas nesta ADR não demonstram segurança de produto; funcionalidades dependentes permanecem indisponíveis até cumprir os portões.

## Objetivo e recorte proposto

Oferecer descarte consciente e stash sem sobrescrever conteúdo silenciosamente. Na primeira fatia, propor descarte das alterações **não staged** de um arquivo regular rastreado por vez, restaurando o conteúdo correspondente ao índice e preservando o próprio índice e as demais alterações. Prévia exata e confirmação são obrigatórias. Não rastreados, diretórios, links, submódulos, conflitos, renomeações, exclusões/criações ambíguas, modos especiais e conversões ou filtros não demonstrados devem ser recusados nessa fatia. Retirar conteúdo staged continua sendo operação distinta; o descarte proposto não altera HEAD.

Propor stash do estado rastreado do projeto, incluindo alterações staged e unstaged, sem incluir arquivos não rastreados; a interface deve dizer isso antes da criação. A primeira versão recusaria conflitos e operações Git incompatíveis. Listagem e prévia seriam somente leitura; aplicação restauraria o índice quando possível, sem remover automaticamente a entrada. A remoção seria operação separada, com prévia e confirmação. Inclusão de não rastreados, formatos especiais e casos que não possam ser revalidados exigem decisão e testes próprios; o escopo final da 1.0 não é limitado automaticamente por esta proposta.

## Contrato e requisitos de segurança

1. Backend emite IDs opacos vinculados a janela, workspace e geração de confiança para arquivo, prévia e stash. O frontend não fornece caminhos arbitrários, referência Git, comando nem índice numérico escolhido livremente. A prévia de descarte identifica alvo, conteúdo atual e resultado; a de stash identifica entrada e arquivos abrangidos, limitações e possíveis conflitos, sem omitir dados que mudem a decisão.
2. Cada confirmação é explícita, de uso único e vinculada à revisão observada. Alteração de HEAD, índice, arquivo, lista de stash, confiança ou contexto relevante invalida a prévia. Serialização interna não impede processos externos: o desenho precisa demonstrar como evitar aplicar ou remover um alvo diferente após reordenação da lista, inclusive no intervalo entre última checagem e mutação.
3. Para descarte, abrir o alvo pelo handle autorizado, verificar tipo, identidade e bytes, preparar o resultado e escrever atomicamente no mesmo filesystem somente após revalidação. Definir tratamento de permissões, EOL, atributos, conversões, cancelamento e falha de fsync/rename; não apagar ou sobrescrever um caminho divergente. Reutilizar componentes existentes apenas quando suas garantias cobrirem o caso. Não prometer recuperação após confirmação sem um mecanismo aprovado.
4. Antes de criar/aplicar stash, avaliar e revalidar o estado completo necessário, inclusive arquivos não rastreados que possam colidir. Não executar configurações locais, filtros, hooks ou helpers não autorizados. Se uma ação puder terminar parcialmente, informar quais fases foram concluídas, preservar a entrada sempre que possível e oferecer orientação de recuperação; não presumir que cancelamento desfaça o trabalho já iniciado.
5. Para aplicação, propor recusar previamente estado rastreado sujo e colisões com não rastreados quando o backend puder demonstrá-las. A análise deve cobrir o intervalo após a prévia: Git externo ainda pode mudar o repositório. Não remover stash ao aplicar; conflitos, estado parcial e impossibilidade de conclusão precisam ser explícitos.
6. Para remoção, o backend deve vincular identidade e estado da entrada à confirmação e demonstrar que concorrência não pode fazer a operação apagar outra entrada. Se não conseguir comprovar isso para o mecanismo escolhido, manter remoção indisponível. Uma posição `stash@{n}` isolada não é identidade estável.
7. Aplicar limites de entrada/saída, prazo, cancelamento, limpeza, autorização por janela e revogação. Preservar informação suficiente para orientar falhas sem registrar conteúdo sensível. Definir se serão necessários journal, backup ou recuperação em falha abrupta e obter aceite específico antes de persistir cópias do projeto.

## Provas e aceite antes da implementação

- Conferir bytes do índice e disco em fixtures de mudanças mistas, EOL/BOM/EOF, arquivos grandes e formatos recusados; testar recuperação e sucesso parcial sem afetar outros arquivos.
- Para stash, cobrir tracked staged/unstaged, não rastreados, binários e links conforme escopo decidido; reordenação concorrente, ref ou reflog alterado, conflito e colisão; conferir que aplicação não apaga a entrada e que remoção não alcança outra.
- Injetar falhas antes/depois de cada escrita, lock, sincronização e alteração de refs; testar disco cheio, processo encerrado, revogação, cancelamento, janela indevida e limpeza. Documentar efeitos que não podem ser revertidos.
- Validar prévias, confirmações, teclado, mensagens e estados obsoletos no desktop Fedora. Atualizar contratos, documentação e changelog antes do aceite; usar somente repositórios descartáveis.

## Alternativas

Expor comandos Git genéricos ou posições de stash definidas pela UI foi rejeitado na proposta por ampliar a superfície privilegiada. `stash pop` automático combina aplicação e remoção, tornando sucesso parcial menos claro; propor ações separadas. Executar descarte sem prévia não atende à confirmação solicitada. Uso de biblioteca Git ou journal requer análise e aprovação próprios.

## Evidência e decisão pendente

`python3 tests/integration/git_stash_probe.py -v` passou três provas locais de Git 2.56.1: stash de fixture preservou não rastreado e `apply --index` restaurou a separação de texto staged/unstaged sem remover a entrada; uma colisão com arquivo não rastreado foi recusada e o arquivo preservado; criar outro stash mudou a entrada apontada por `stash@{0}`. Isso não cobre corridas, processos externos, filtros, falhas parciais nem o ArP. O proprietário aprovou a direção em 23/12/2026, condicionando as funcionalidades ao cumprimento dos portões.

Após reordenar duas entradas na mesma fixture, `stash apply --index` com o OID anteriormente capturado aplicou a entrada esperada e preservou ambas as entradas. A prova é sequencial e direta no Git: não demonstra atomicidade diante de alterações concorrentes, autorização por ID opaco, tratamento de falhas ou remoção segura.

Numa prova adicional com dois arquivos, a aplicação do stash gerou conflito no primeiro e terminou com erro, mas aplicou a mudança do segundo; a entrada de stash permaneceu. Portanto, nessa versão do Git, erro não significa que a árvore de trabalho permaneceu intacta. A prova é sequencial, usa somente fixture e não implementa recuperação.

Na mesma fixture, `git stash drop` recusou o OID capturado e preservou ambas as entradas; nesta versão do Git, aplicar por OID não fornece por si um mecanismo correspondente de remoção por identidade. Isso não resolve a corrida de reordenação e a remoção continua indisponível.
