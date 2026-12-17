# ADR 020 · Altura do terminal e compatibilidade da sessão v1

**Aprovada pelo proprietário em 17/12/2026.**

O painel inferior usa a altura salva pela ADR 016. O Rust valida 120–500 px e o layout também limita a trilha a 55vh. Essas regras impedem dedicar 90% da área central ao terminal em janelas grandes. O divisor anuncia a preferência mesmo quando o CSS já reduziu a trilha.

## Decisão proposta

Manter o schema v1 e ampliar somente a faixa de `dimensions.bottom` para 120–16384 px CSS finitos. Guardar a dimensão desejada. Ao abrir, restaurar, redimensionar ou trocar de ferramenta, calcular a dimensão visível a partir da altura real do corpo do workbench. O terminal deve chegar a ceil(90% dessa altura) preservando o divisor. Em janelas extremas reduzir o mínimo visual quando necessário. O limite efetivo também rege o arraste, teclado e valores ARIA. Git, busca e assistente estreito conservam os limites anteriores. O redimensionamento da janela e a troca de painel preservam a dimensão desejada.

A grade de xterm acompanha o host visível e o backend conserva 1–500 linhas e colunas. A alteração usa o armazenamento privado, validação e autorização por workspace já definidos na [ADR 016](016-private-session.md).

## Alternativas e consequência ao voltar à 002

Manter o teto de 500 px perderia a dimensão desejada ao reabrir em uma tela grande. Migrar para v2 faria o binário anterior recusar inclusive sessões com alturas que já aceitava. Com a proposta, registros v1 antigos são válidos. Uma versão anterior pode recusar o registro inteiro quando a altura ultrapassa 500 px, deixando abas e posições sem restauração automática. Antes de voltar, reduzir a altura desejada para 120–500 px e fechar o projeto na versão nova para gravar. A redução visual automática em janela menor preserva a preferência e não prepara o downgrade.

A regressão deve verificar limites, entradas inválidas, restauração em dimensão menor, altura e ARIA após End e arraste, retorno ao editor e uso da PTY. [Modelo](../../specs/003-melhorias-piloto/data-model.md) · [Roteiro](../../specs/003-melhorias-piloto/quickstart.md).
