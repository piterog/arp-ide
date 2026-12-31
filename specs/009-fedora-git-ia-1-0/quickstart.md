# Validação proposta · 009

Executar apenas depois de implementar cada fatia e registrar versões, comandos, resultados, limitações e processo residual na evidência da entrega. Usar Fedora e fixtures temporárias; fazer backup e não usar dados profissionais. Nenhum resultado é afirmado por este roteiro.

1. Preparar repositório descartável com arquivos de texto, alterações staged/unstaged, branches divergentes, conflito e remoto bare local. Verificar status, comparação, commit, branches e histórico existentes.
2. Em cópias separadas, conferir bytes do índice/disco antes e depois de stage/unstage por linha, descarte e stash; testar cancelamento, confirmação, concorrência e formatos recusados.
3. Verificar fetch/pull/push local e falhas; com autorização específica e infraestrutura de demonstração, testar SSH/HTTPS e host/auth rejeitados, sem expor credenciais.
4. Com ferramentas simuladas, verificar configuração inicial, adiamento, mudança posterior, ferramenta ausente, preview e geração de commit; alterar índice e cancelar.
5. Com mock, verificar chat com trecho/arquivo e histórico, prévia e consentimento a cada envio, exclusões, invalidação, troca de janela, revogação, erro e cancelamento. Testar chamadas reais somente com autorização específica e conteúdo sintético.
6. Executar suítes pertinentes Rust, frontend e desktop, lint, formato, build, acessibilidade e medições; registrar comandos exatos, resultados e testes impossíveis. O aceite final exige evidências de todas as histórias e decisão do proprietário.

Para US4, usar duas instâncias e armazenamento temporário: ler a mesma revisão,
gravar numa instância e confirmar recusa na outra; repetir com ausência e A→B→A,
reinício, encerramento durante gravação, troca/restauração de diretório e processos
em namespaces distintos. Testar migração de registro v1, `none`, corrupção e erro
de I/O. Testar primeira abertura e adiamento sem workspace somente após demonstrar
a política de armazenamento e verificar abertura posterior de projeto que contenha
o diretório de dados. Registrar comandos, resultados e limites; nenhuma dessas
garantias é presumida pelo roteiro.


## Prioridade atual · roteiro da US5/T026

O [roteiro específico US5](us5-mensagens-commit/quickstart.md) ordena baseline local,
prova de identidade/orçamento, integração e mocks, qualificação autorizada por provedor
e aceite final. Não executar chamadas reais ou ignorados por consequência de criar o
plano. A geração continua bloqueada até os portões específicos de mecanismo e provedor.
