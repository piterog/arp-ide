# Contrato de avaliação e relatório · proposta

Contrato conceitual para planejamento, sem API, protocolo ou formato de arquivo aprovados.

## Entrada de avaliação

- Identificador do cenário autorizado, versão do ArP, sessão/instância alvo, fixture sintética, pré-condições, etapas e resultados esperados.
- Limites aprovados de duração, ações, capturas e evidências; o piloto admite apenas uma avaliação ativa.
- Antes de iniciar: verificar autorização, identidade do alvo e fixture, controles aprovados e disponibilidade do ambiente. Se não for possível demonstrar qualquer pré-condição, recusar com motivo e não executar.
- A execução é pela interface observável, com mouse e teclado. A exceção constitucional não autoriza dados reais ou credenciais como alvos dos testes, nem execução arbitrária de comandos. O contrato tampouco concede acesso direto a interfaces técnicas do ArP ou publicação.

## Saída e erros

Para cada cenário: estado, passos previstos e executados, esperado, observado ou motivo da ausência, referências de evidência ou justificativa, falhas e incertezas. Para cada achado: classificação, justificativa, passos, evidência ou ausência e distinção de hipótese e observação. Identificar relatório como avaliação externa, versão do ArP, ambiente e momento.

Estados finais: `concluída`, `bloqueada`, `interrompida` ou `falhou`; `concluída` requer execução do cenário e resultados observáveis, não significa aceite geral do produto. Falhas de captura, interação, identidade, limites, consentimento, gravação ou limpeza são informadas explicitamente. Não inventar observação, aprovação ou reversão.

## Cancelamento e retenção

Cancelamento bloqueia novas ações, tenta encerrar e coletar recursos conforme limites aprovados e registra resultado parcial e estado incerto. Em erro de gravação, informar ao operador que o relatório não foi persistido. Capturas e relatórios devem ser revisados/redigidos e protegidos conforme ADR técnica; acesso e retenção concretos são decisões pendentes.

## Envio externo e decisão humana

Nenhum envio é implícito. Se houver proposta de provedor externo, exibir o conteúdo permitido e o destino para prévia e obter autorização específica antes de enviar; sem essa autorização, falhar fechado. Essa autorização não amplia os alvos permitidos pela exceção constitucional. Sugestões não geram tarefas nem implementação automática. Bug, sugestão e impedimento são submetidos ao proprietário para avaliação.
