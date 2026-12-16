# ADR 001 — Base de validação Linux e PHP

**Status**: Aceita pelo proprietário nas respostas desta sessão.
**Data**: 2026-12-01

## Contexto

A documentação priorizava Fedora e PHP, mas ainda não fixava a máquina de referência,
a versão PHP mínima nem os frameworks dos primeiros testes. Essas escolhas afetam
a especificação e a matriz de validação da PoC, sem alterar a stack aprovada.

## Alternativas

- Usar este computador ou outro ambiente como referência da PoC.
- Incluir PHP 7 ou restringir a faixa-alvo a PHP 8 em diante.
- Validar somente PHP sem framework, Laravel, Symfony ou mais de uma família.

As opções acima foram apresentadas ao proprietário; nenhuma troca de stack foi proposta.

## Decisão

- Usar este computador com Fedora 45 Workstation como referência inicial.
- Preservar o objetivo futuro de compatibilidade com outras distribuições Linux,
  validando suporte gradualmente; Windows/macOS continuam possibilidades posteriores.
- Aceitar projetos PHP 7.0 em diante, incluindo a família PHP 7.
- Validar inicialmente PHP sem framework com Composer e Laravel 6 em diante.
  Symfony não faz parte dos primeiros testes.
- Registrar separadamente a versão PHP-alvo, a versão usada pelas ferramentas e as
  combinações PHP/Laravel efetivamente verificadas.
- Testar casos dinâmicos Eloquent/Facades e registrar limitações, sem exigir cobertura
  completa para aprovar a PoC; classes e métodos PHP convencionais mantêm aceite obrigatório.

## Consequências

O limite inferior PHP 7.0 não deve ser elevado por conveniência da ferramenta de análise.
A matriz de projetos Laravel deve respeitar os requisitos do framework; não é o produto
cartesiano de todas as versões. A PoC deve registrar limitações reais e não comprova suporte
universal a Linux ou a versões futuras ainda não avaliadas. Versões exatas das dependências
do protótipo serão fixadas após resolução e validação, sem inventar resultados.

## Evidências e aprovação

Respostas do proprietário na conversa de definição do fluxo Spec Kit:

1. Confirmou este computador como referência e acrescentou o objetivo futuro de Linux em geral.
2. Esclareceu: PHP 7 em diante, incluindo PHP 7.
3. Escolheu A e B: PHP sem framework com Composer e Laravel.
4. Informou Laravel 6 como a versão mínima requerida.
5. Escolheu a opção A para inteligência Laravel: avaliar Eloquent/Facades e registrar limites.

A decisão registra requisitos aprovados; não afirma que testes da aplicação foram executados.
Ver [especificação da PoC](../../specs/001-poc-fedora/spec.md).
