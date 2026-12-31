# Modelo de dados · JamirX

Modelo conceitual proposto; não define formato de armazenamento nem comprova implementação.

Os nomes abaixo são identificadores conceituais para rastreabilidade, não exigem nomes de
campos em uma linguagem ou formato. As restrições canônicas são as descritas em cada seção.

| Identificador | Definição canônica nesta seção |
| --- | --- |
| `Avaliação.estado`, `Avaliação.alvo`, `Avaliação.fixture` | Avaliação: estados, alvo/fixture únicos e limite de concorrência. |
| `Cenário.estado`, `Passo.ação`, `Passo.observação` | Cenário e passo: estados, escopo autorizado, observação e ausência justificada. |
| `Fixture.identidade`, `Alvo.identidade` | Fixture e alvo: identidade validada pelo mecanismo aprovado. |
| `Achado.classificação`, `Achado.evidências`, `Achado.decisão` | Achado: categorias, evidência ou ausência e decisão humana opcional. |
| `Evidência.referência`, `Evidência.revisão` | Evidência: referência ou ausência e revisão/redação. |
| `Relatório.estado`, `Relatório.cenários`, `Relatório.achados` | Relatório: estado, cenários e achados com incompletudes explícitas. |

## Avaliação

Identificador, versão do ArP, ambiente, fluxo autorizado, referência à fixture, início/fim, estado, cenários e relatório. Cada avaliação pertence a um único alvo e fixture; somente uma avaliação ativa no piloto.

**Estados:** preparada → aguardando pré-requisitos → em execução → concluída | interrompida | bloqueada | falhou. Permitir retorno a preparada apenas após nova validação dos pré-requisitos. Mudança ou perda de identidade do alvo/fixture interrompe a execução; não retomar automaticamente.

## Cenário e passo

Cenário tem identificador, descrição, pré-condições, expectativas, passos e estado. Cada passo tem ação de interface, observação, esperado, observado ou ausência justificada, instante e referências de evidências. Ações previstas devem permanecer no escopo autorizado; não armazenar credenciais ou caminhos reais sensíveis.

**Estados do cenário:** não iniciado, em execução, concluído, bloqueado, interrompido, falhou. Interrupção registra passos não realizados e eventual estado incerto; não implica reversão.

## Fixture e alvo

Fixture identifica projeto/repositório sintético, procedência, identidade validada, local isolado e estado de descarte. Alvo identifica a instância e sessão gráfica associadas. Referências devem ser verificadas pelo mecanismo aprovado, não confiar somente em nomes, caminhos ou aparência. Como garantir isso depende de ADR e prova.

## Achado

Identificador, cenário, classificação (`possível_bug`, `sugestão`, `impedimento`), descrição, motivo, passos, esperado, observado, evidências ou ausência, incerteza e decisão humana opcional. Classificação não equivale a diagnóstico ou aceite; sugestões não são implementadas automaticamente.

## Evidência

Referência local ou ausência documentada, tipo, origem, instante, vínculo com passo/achado, limite de exposição e estado de revisão/redação. A integridade, retenção, tamanho e mecanismo de armazenamento devem ser definidos na ADR técnica. Não compartilhar segredos ou conteúdo real; envio externo requer prévia e autorização específica.

## Relatório

Versão de formato, avaliação, data, resumo, cenários, achados, evidências, etapas não executadas, erros, limitações e estado. Um relatório parcial deve identificar explicitamente incompletudes; falha de gravação é erro e não cria sucesso aparente. Relatório auxilia avaliação humana e não é aceite automático.
