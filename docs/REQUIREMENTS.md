# Requisitos
## Catálogo original R01–R10

O proprietário encerrou o marco MVP em 22/12/2026 ([ADR 027](decisions/027-encerramento-marco-mvp.md)). Esta lista preserva os requisitos originais como referência de produto; sua presença não indica implementação ou validação. Os itens ainda não demonstrados continuam pendentes para priorização futura. A 1.0 Fedora é planejada no [escopo 009](../specs/009-fedora-git-ia-1-0/spec.md).

- R01: abrir diretório como projeto; recentes/favoritos, árvore hierárquica, menu de contexto, criar/copiar/mover/excluir com confirmação, arquivos ignorados, status Git, atualização externa.
- R02: Monaco com abas, múltiplos cursores, syntax highlighting, minimap, divisão de editor, salvar/autosave configurável, indentação, busca/substituição, restauração de sessão, cursor, rolagem e layout; recuperação de não salvos e tratamento de conflitos externos.
- R03: PHP LSP: autocomplete de classes/métodos, Ctrl+Click, definição, referências/usos, hover, diagnósticos, símbolos, estrutura do arquivo, implementações e formatação quando suportadas.
- R04: pesquisa global textual e por arquivo, regex, extensão, gitignore, ir à linha, busca de símbolos.
- R05: terminal real, múltiplas abas, shell configurável, cwd do projeto, copiar/colar, resize e comandos personalizados.
- R06: Git status, diff visual, stage/unstage, commit, commit & push, pull/push/fetch, branches, histórico básico, conflitos e descarte confirmado.
- R07: IA para resumo de alterações, mensagem de commit personalizada por projeto, chat contextual, explicação de código; múltiplos provedores por interface, streaming, cancelamento, seleção de contexto, limites e registro de consumo.
- R08: central de configurações globais e por projeto, temas, atalhos editáveis, detecção de conflitos, perfis, importação/exportação sem segredos.
- R09: módulos internos ativáveis/desativáveis, registro de comandos, menus e atalhos; ferramentas externas detectáveis/configuráveis.
- R10: instalação Fedora, funcionamento offline para recursos locais, múltiplas janelas (um projeto por janela), persistência e diagnóstico.
## Não funcionais
Segurança e integridade de arquivos, baixo consumo, UI responsiva, acessibilidade, portabilidade futura para outras distribuições Linux e possibilidade posterior de Windows/macOS, manutenção por IA, sem serviço HTTP local ou banco externo.
## Base de validação confirmada — 2026-12-01
- Este computador com Fedora 45 Workstation é a referência da PoC; outras distribuições Linux são objetivo futuro, sem promessa de suporte universal antes de testes.
- Projetos PHP 7.0 em diante, incluindo PHP 7; começar por PHP sem framework com Composer e Laravel 6 em diante. Cada versão de Laravel exige uma combinação PHP compatível; os mínimos não implicam Laravel 6 com PHP 7.0.
- A versão necessária para executar a ferramenta de análise é independente da versão PHP do projeto. Versões e combinações efetivamente testadas devem constar na matriz de resultados.
- Na PoC, testar Eloquent/Facades e registrar limitações sem exigir cobertura completa; o aceite básico de PHP convencional permanece obrigatório.
- Decisão e evidências de aprovação: [001-validation-baseline.md](decisions/001-validation-baseline.md). Especificação corrente: [PoC Fedora](../specs/001-poc-fedora/spec.md).
## Pendentes de validação
Compatibilidade efetiva por versão PHP/Laravel, linguagens adicionais com LSP, perfis de hardware adicionais e compatibilidade de WebKitGTK. A base de versões definida acima é um requisito, não um resultado de teste. PHP, HTML, CSS, JS, JSON e SQL com destaque de sintaxe são escopo inicial proposto, não promessa de inteligência semântica para todos. Ver ROADMAP para itens posteriores.
