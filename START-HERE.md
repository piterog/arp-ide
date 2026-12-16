# Retomar o ArP no Fedora

Em 15/12/2026, a entrega [002 — IDE diária](specs/002-ide-diaria/plan.md) está em desenvolvimento. O proprietário [aceitou a PoC em 14/12](docs/poc/decision.md). O objetivo é conseguir passar um dia trabalhando em PHP e Laravel com o ArP.

Leia [AGENTS.md](AGENTS.md), os documentos obrigatórios e as especificações dos módulos afetados. Consulte a [fila atual](specs/002-ide-diaria/tasks.md), a [evidência](docs/evidence/002-ide-diaria.md) e o [roteiro de integração](specs/002-ide-diaria/agentes.md). Confira as caixas antes de iniciar agentes. Os IDs de tarefas são locais a cada especificação.

- ADRs 014 a 017 integradas. Árvore, busca por nome, criação exclusiva e sessão privada disponíveis. No Fedora, instale os atalhos com `bash scripts/install-local.sh` e abra a pasta atual com `arpi .`. O proprietário confirmou a abertura do projeto e dos arquivos.
- A suíte Rust completa passou. Quatro fluxos desktop passaram. A abertura por `arpi .` foi confirmada manualmente pelo proprietário. O piloto de uso começou em 2026-12-16 e aguarda registro dos resultados. G05.5 foi aceita pelo proprietário no escopo documentado.
