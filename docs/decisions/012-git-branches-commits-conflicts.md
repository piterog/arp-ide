# ADR 012 — Evolução Git: branches, comparação de commits e conflitos

**Estado: aprovada pelo proprietário em 2026-12-14; G05.1–G05.4 autorizadas.**

## Contexto

O proprietário pediu funções Git inspiradas no GitKraken. A aplicação já oferece status,
comparação staged/unstaged por arquivo e histórico paginado do HEAD. ADRs 009–011 autorizam apenas
esses contratos de leitura. Elas não autorizam escolher refs pela WebView, criar ou trocar
branches, aplicar commits, resolver conflitos nem usar remoto real.

Operações mutáveis podem sobrescrever trabalho do usuário e podem alterar o repositório entre a
confirmação visual e a execução. O frontend não pode enviar comandos, flags Git, refs arbitrárias
ou caminhos de saída. É necessário limitar o escopo antes de implementar.

## Decisão aprovada

1. Dividir G05 em três entregas independentes: (a) leitura de branches locais e comparação de dois
   commits; (b) criar e trocar branches locais; (c) resolução visual de conflitos. Cada entrega
   exige variante IPC tipada e revisão de segurança própria. Esta ADR não autoriza qualquer
   operação remota, push/pull/fetch, rebase, cherry-pick, reset, limpeza ou descarte de alterações.
2. Para leitura, o backend lista somente branches locais por meio de consulta estruturada e limitada.
   O frontend escolhe entradas retornadas pelo backend; envia identificadores opacos vinculados à
   janela/workspace, nunca strings de ref ou OID. Comparação de commits aceita somente commits
   alcançáveis a partir de refs locais enumeradas pelo backend, com commits resolvidos novamente
   dentro do Rust e executados pelo snapshot Git isolado. Resultados são somente leitura, paginados
   e sujeitos aos limites do histórico e do IPC; diferenças por arquivo reutilizam o contrato da
   ADR 009 sem aceitar pathspec da WebView.
3. Criar branch recebe nome simples validado no backend e um identificador opaco de commit-base
   produzido pelo backend. Rejeitar nomes inválidos, branch existente, repositório em conflito,
   índice com conflitos e alterações staged/unstaged/não rastreadas que seriam afetadas. A criação
   não muda o HEAD. A confirmação mostra nome e base imediatamente antes da ação.
4. Trocar branch exige confirmação explícita com branch de destino e resumo do estado atual. A
   operação é recusada se houver alterações que Git precisaria sobrescrever, conflitos, operação
   Git em andamento ou HEAD diferente do capturado na confirmação. Não oferecer descarte automático
   nem `--force`; alterações preserváveis precisam ser commitadas pelo usuário antes. Revalidar
   HEAD, índice, status e confiança imediatamente antes e depois de adquirir o lock.
5. Implementar mudanças mutáveis em operação backend dedicada e curta, sem shell e sem API Git
   genérica. Registrar a operação, propagar cancelamento antes do ponto de commit da mutação,
   invalidar status/histórico/diffs ao terminar e reportar resultado estruturado. Se a operação
   puder ter sido aplicada apesar de timeout/fechamento, marcar o estado como desconhecido e exigir
   refresh; não repetir automaticamente.
6. Resolver conflitos fica fora da primeira entrega. Antes disso, especificar modelos de estágios
   1/2/3, salvamento atômico, proteção de conteúdo não resolvido, recuperação e interação acessível.
   Nenhuma tela pode marcar conflito como resolvido sem escrever o arquivo e atualizar o índice de
   forma consistente e explícita.
7. Toda chamada continua vinculada a janela, workspace e geração de confiança. Revalidar após
   espera no lock e antes de emitir resposta; revogação, troca/fechamento de workspace e respostas
   obsoletas invalidam a operação. Reusar limites e executor isolado somente depois de ampliar e
   testar explicitamente o contrato permitido; não ler diretamente `.git` original como fallback.

## Testes e aceite

- Fixtures descartáveis para branches, HEAD destacado, commits não alcançáveis, SHA-1/SHA-256,
  merge, nomes hostis, conflito, operação em andamento e status com alterações em cada estado.
- Provar que o frontend não controla ref, OID, comando, opção ou pathspec; testar autorização por
  janela/workspace, revogação concorrente, cancelamento, timeout e evento IPC limitado.
- Criar branch sem mover HEAD; trocar branch limpa sem perda de conteúdo; recusar troca que
  sobrescreveria qualquer alteração; testar HEAD mudado entre confirmação e execução.
- Comparação de commits deve conferir arquivos adicionados/removidos/renomeados, paginação, merges,
  limites e integridade do índice/worktree. Conflitos permanecem explicitamente sem suporte até
  ADR dedicada e testes de recuperação.
- Executar integração em repositório descartável e smoke desktop Fedora, atualizar contratos IPC,
  documentação de módulo, evidência e changelog. Nenhuma operação deve tocar projetos do usuário.

## Alternativas e consequências

Uma interface Git ampla reduziria trabalho futuro, mas entregaria ao frontend controle excessivo
sobre refs e mutações. O plano incremental limita o IPC e permite provar cada operação, com custo
de mais contratos e etapas. Fazer stash automaticamente facilitaria troca de branch, mas adiciona
estados ocultos e recuperação; por isso a proposta exige estado limpo e decisão explícita do
usuário. Resolver conflitos junto com branches aumentaria o risco de perda, então requer desenho
separado.

## Decisão

O proprietário aprovou esta ADR em 2026-12-14. Em seguida, também aceitou os critérios específicos
de G05.4 em 2026-12-14: criar branch local a partir de base emitida pelo backend sem mover HEAD;
trocar de branch somente após confirmação, com worktree limpo e revalidação de HEAD, refs, status e
confiança. A implementação segue esses limites. G05.5 (resolução visual de conflitos) continua fora
do escopo e exige ADR e aceite próprios antes de implementação.
