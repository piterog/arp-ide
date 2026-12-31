# Tarefas 007 · Diagnóstico macOS ARM64

## Fase 1 · Preparação

- [X] T001 Confirmar versões e ações no [research.md](research.md) e contratos em [workflow.md](contracts/workflow.md).

## Fase 2 · Base

- [X] T002 Verificar padrões de ignore e pré-requisitos de execução em `.gitignore`, `.prettierignore` e `eslint.config.js`.

## Fase 3 · US1 · Diagnóstico pelo GitHub

Teste independente: disparo manual em runner ARM64 informa revisão e versões, executa os comandos e preserva falha; não há pacote nem publicação.

- [X] T003 [US1] Implementar o workflow em `.github/workflows/macos-diagnostic.yml` conforme [workflow.md](contracts/workflow.md) e os campos `Run.commit`, `Run.os`, `Run.arch`, `Run.node`, `Run.rust` e `Run.status` em [data-model.md](data-model.md).
- [X] T004 [US1] Validar sintaxe e restrições do workflow em `.github/workflows/macos-diagnostic.yml` e registrar resultado em `docs/evidence/007-diagnostico-macos.md`.
- [X] T005 [US1] Executar o workflow no GitHub e registrar revisão, ambiente e resultado real em `docs/evidence/007-diagnostico-macos.md`; se indisponível, manter a tarefa aberta e explicar o impedimento. Versões exatas das ferramentas e do macOS não estavam no trecho compartilhado e permanecem identificadas como ausentes.

## Fase 4 · US2 · Reproduzir o diagnóstico

Teste independente: o guia identifica condições de execução e distingue evidência local do resultado remoto.

- [X] T006 [US2] Completar guia de execução e limites em `specs/007-diagnostico-macos/quickstart.md` e documentar diagnóstico estático em `docs/evidence/007-diagnostico-macos.md`.
- [X] T007 [US2] Executar build frontend local, registrar resultado e limitações em `docs/evidence/007-diagnostico-macos.md`.

## Fase 5 · Encerramento

- [X] T008 Atualizar `docs/tasks/002-piloto-macos.md`, `docs/ROADMAP.md` e `CHANGELOG.md` com o incremento e seu estado real.
- [X] T009 Conferir formato e mudanças em `specs/007-diagnostico-macos/tasks.md` e executar `git diff --check`.

## Dependências e estratégia

T001 → T002 → T003 → T004; T005 depende de disponibilização e execução no GitHub. T006 e T007 dependem de T003 e podem ser executadas enquanto T005 aguarda. T008 e T009 acompanham o estado real. Não há tarefas paralelas marcadas: a documentação de evidência é compartilhada e as demais dependem do workflow. O primeiro incremento é US1; US2 fornece instruções independentes. A porta para implementar a portabilidade continua na ADR 026.
