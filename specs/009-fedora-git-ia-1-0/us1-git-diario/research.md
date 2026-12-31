# Pesquisa · US1 Git diário e remoto

## Base e decisões

1. **Reusar a US1 da spec 009.** A spec já define operações e cenários; criar outra especificação duplicaria critérios e fragmentaria T006–T009. O plano detalhado é suplemento da 009, não uma substituição da fila.
2. **Priorizar Fetch sem reduzir a US1 a Fetch.** A fila identifica T006–T008 como prioridade; status, diff, stage/unstage, commit, Pull e Push também precisam de evidência integrada para o aceite da US1. Alternativa rejeitada: encerrar a história apenas pelos testes do Fetch.
3. **Respeitar duas políticas remotas.** A ADR 045 autoriza Git e SSH do sistema e configurações do projeto confiável para Fetch; a ADR 022 continua aplicável a Pull/Push. Alternativa rejeitada: presumir isolamento idêntico ou aplicar silenciosamente a ADR 045 às três operações.
4. **Usar fixtures antes de compatibilidade real.** A evidência 012 registra loopback e desktop sintéticos, além de timeout direto no serviço; não demonstra configuração SSH real ou rollback. Alternativa rejeitada: interpretar loopback como prova de compatibilidade com conta real. Validação real depende de autorização específica e infraestrutura sintética apropriada.
5. **Respostas e limites existentes primeiro.** Reutilizar contrato Git/Operation, prazos e serialização já implementados, verificando cada operação antes de qualquer mudança. Sem novas dependências ou primitivas até uma necessidade e a decisão correspondente serem demonstradas.

## Pontos que não são decisões pendentes de produto

- Fetch busca branches do upstream sem tags ou prune; o risco de configuração influenciar destino e executar comandos está documentado na ADR 045.
- A fila já pede validação SSH real e aceite; o roteiro específico, ambiente e credenciais sintéticas serão definidos antes de solicitar a autorização aplicável, sem presumir que essa validação foi dispensada.
- O inventário inicial em `docs/modules/GIT.md`, o contrato `specs/009-fedora-git-ia-1-0/contracts/interface.md` e `scripts/poc/fetch-loopback/README.md` contêm referências históricas a Fetch bloqueado; confrontar com ADR 045, código e seção mais recente da evidência antes de atualizá-los.
- Os resultados da evidência são históricos. Será preciso vinculá-los à revisão candidata e verificar se mudanças posteriores justificam repetição; não alegar que os testes foram executados durante o planejamento.

Referências: [ADR 022](../../../docs/decisions/022-git-remoto-do-projeto.md), [ADR 045](../../../docs/decisions/045-fetch-git-sistema.md), [evidência 012](../../../docs/evidence/012-fedora-1-0.md), [fila](../tasks.md).
