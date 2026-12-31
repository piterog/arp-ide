# Pesquisa · piloto macOS

## Evidências existentes

- Diagnóstico ARM64 falhou com 67 erros de compilação: [007](../../docs/evidence/007-diagnostico-macos.md).
- `openat`/descritores recusaram links nos exemplos, mas pastas abertas podem ser movidas e a contagem de hardlinks muda: [008](../../docs/evidence/008-macos-descritores.md).
- XPC assinado ad hoc respondeu, negou alguns acessos externos e leu um bundle sintético: [009](../../docs/evidence/009-macos-xpc.md). Provas específicas não validam contenção universal.
- Git próprio ARM64 no XPC passou em `--version` e bundle, porém foi compilado com `NO_CURL`: [011](../../docs/evidence/011-macos-git-empacotado.md). SSH/HTTPS, helpers e repositórios reais seguem abertos.

## Decisões de planejamento

| Tema | Direção | Alternativas e motivo |
| --- | --- | --- |
| Raiz e arquivos | Investigar descritores relativos conforme ADR 026, prototipar e falhar fechado até comprovar os casos concorrentes. | `canonicalize` sozinho e `st_dev` como garantia de montagem foram rejeitados; não há substituto de `openat2` já demonstrado. [Apple](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html). |
| Leitura Git | Avaliar XPC e snapshot sanitizado, preservar ADR 010, com portão de contenção. | Git direto no workspace ou apenas snapshot não comprovam isolamento. [Apple: sandbox](https://developer.apple.com/library/archive/documentation/Miscellaneous/Reference/EntitlementKeyReference/Chapters/EnablingAppSandbox.html). |
| Git distribuído | Investigar build fixado com curl/TLS e dependências rastreadas, mantendo a prova reduzida separada. | Git de Xcode não está garantido no Mac do colega; Homebrew tem dependências e licenças próprias. [Homebrew](https://formulae.brew.sh/formula/git). |
| PHP/Phpactor e Keychain | Avaliar componentes maduros e suporte Apple Silicon, versões, licenças, integridade, integração e atualização antes de selecionar. | Não instalar silenciosamente nem tratar ferramentas preexistentes como requisito. |
| Pacote | App bundle + DMG em pré-release pública, quando validado, gerado no macOS sem Developer ID/notarização nesta rodada. | Escolha do proprietário em 22/12/2026. Tauri suporta DMG; Gatekeeper e políticas do equipamento podem impedir abertura. [Tauri](https://v2.tauri.app/distribute/dmg/) · [Apple](https://support.apple.com/en-us/102445). |
| Testes e custo | Agrupar cenários viáveis em uma execução manual, jobs independentes e falhas visíveis. | Evita rodadas por verificação e preserva logs; CI não substitui teste no Mac real. |

## Bloqueios que a pesquisa não resolveu

Garantia concreta para diretório movido e montagens no Darwin; acesso mínimo do XPC a snapshot preservando negação a dados externos; distribuição e atualização verificável de Git/PHP/Phpactor e suas licenças; comportamento Gatekeeper no Mac de destino; disponibilidade de credenciais/autorização para testes reais de rede/IA. Esses são portões para tarefas dependentes, não perguntas que precisem ser respondidas para executar pesquisas independentes. Revisar ADR específica e obter aceite quando um mecanismo concreto estiver pronto.
