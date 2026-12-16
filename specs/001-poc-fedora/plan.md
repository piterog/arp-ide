# Implementation Plan: PoC do ArP no Fedora

**Branch**: sem Git inicializado; identificador `001-poc-fedora` | **Date**: 2026-12-01 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/001-poc-fedora/spec.md`

**Status**: Estrutura inicial da PoC compilada no Fedora. Próximas tarefas em [tasks.md](tasks.md).
O backlog aprovado posteriormente para terminal, diff e evolução Git, incluindo aceite de
isolamento, está detalhado em [001-terminal-diff-git.md](../../docs/tasks/001-terminal-diff-git.md)
e ligado às tarefas de conclusão da PoC.

## Summary

Construir somente um protótipo local que valide edição segura, inteligência PHP, terminal,
Git, pesquisa, cofre e sugestão IA simulada. Medir a árvore completa de processos no Fedora 45
quando possível; o proprietário dispensou a comparação com PhpStorm em 2026-12-08. PHP sem framework com Composer começa em
7.0; Laravel começa em 6 nas combinações compatíveis. Casos Eloquent/Facades serão avaliados,
com limitações documentadas, sem exigir cobertura completa nesta etapa.

A stack existente é preservada; não implementar a fundação completa, plugins, central de
configurações ou provedores IA reais. A [pesquisa](research.md) fundamenta o desenho e registra
pré-requisitos ausentes. A [ADR 001](../../docs/decisions/001-validation-baseline.md) reúne
as decisões de escopo aprovadas. Nenhuma instalação é autorizada por este documento.

## Technical Context

**Language/Version**: Rust stable compatível com as dependências Tauri 2; Vue 3 e TypeScript
strict com Vite. Consulte o [inventário](../../docs/poc/environment.md) para as versões locais
verificadas de Node, npm e Rust e os hashes dos lockfiles.

**Primary Dependencies**: Tauri 2, Vue/Pinia, Monaco ESM com workers locais, Tokio/Serde,
Phpactor em instalação isolada do projeto, xterm.js/portable-pty, Git CLI, ripgrep, notify e
Secret Service. Integração IA nesta PoC é mock local, sem cliente HTTP de provedor necessário.
Usar o cliente Rust `secret-service` para o cofre, sem implementar criptografia própria;
fixar versão/lockfile e licença na preparação. Phpactor 2026.11.22.0 é candidato pesquisado,
com runtime PHP 8.2+; isso não altera o PHP-alvo dos projetos.

**Storage**: configurações e estado local sob XDG, buffers de recuperação por workspace e
relatórios JSON/Markdown sem segredos. Secret Service para a credencial fictícia da PoC;
nenhum banco externo. Modelos e estados em [data-model.md](data-model.md).

**Testing**: cargo test, integração filesystem/Git/processos, Vitest/Vue Test Utils, WebDriver
com tauri-driver/WebKitWebDriver quando disponível e aceite interativo IME/clipboard/atalhos.
Testes requeridos pela especificação; cenários negativos acompanham cada operação privilegiada.

**Target Platform**: este computador Fedora 45 Workstation x86_64. Outras distribuições Linux
são objetivo futuro; não se presume binário universal. Um projeto por janela, incluindo duas
janelas de demonstração para isolamento e medição.

**Project Type**: protótipo desktop em monólito modular; assets de produção locais. Vite usa
servidor somente no desenvolvimento; não há backend HTTP no produto instalado.

**Performance Goals**: medir PSS quando disponível, RSS, CPU, startup, autocomplete e busca em
três execuções por cenário, com cache frio/quente explicitamente preparado e separado.
Comparação usa mesmo projeto, hardware e condições; não somar RSS como se fosse PSS.
As metas 150/400 MB e 1–2 s continuam hipóteses, não critérios finais de aprovação.

**Constraints**: IPC tipado, validação Rust e permissões por janela; CSP sem fontes remotas,
workers empacotados; não expor shell ou filesystem genéricos. Limites iniciais de trabalho em
[contrato IPC](contracts/ipc.md). Cancelamento inclui coleta de processos, não apenas fechar
um canal. Instalações exigem autorização e código profissional não entra nos testes.

**Scale/Scope**: um proprietário, 20 requisitos funcionais e seis histórias. Projetos PHP
7.0–7.4 e 8.0–8.6; Laravel 6–13 em pares definidos no [contrato de evidências](contracts/validation.md).
Esses alvos ainda não foram testados; versões futuras exigem revisão da matriz.

## Constitution Check

*GATE: verificado antes da pesquisa e reavaliado após o desenho de Fase 1.*

| Princípio | Antes da pesquisa | Após desenho |
|---|---|---|
| I. Escopo incremental | Somente PoC | Mantido; tarefas não entregam o MVP completo |
| II. Arquitetura modular | Stack existente | Serviços mínimos e contratos, sem framework de plugins |
| III. Segurança/integridade | Requisitos explícitos | Validação Rust, permissões próprias, CSP, cofre e testes negativos |
| IV. Controle da IA | Mock sem envio | Preview, revisão do diff e nenhuma ação automática |
| V. Testes/evidências | Fixtures obrigatórias | Resultado por caso, falhas e não executados visíveis |
| VI. Recursos/desempenho | Metas propostas | Orçamentos, teardown e protocolo de comparação completo |
| VII. Transparência | Decisões do proprietário | Cinco esclarecimentos incorporados e ADR atualizada |

Resultado histórico: **desenho conforme**, sem exceção constitucional. A comparação com PhpStorm
foi dispensada pelo proprietário; o relatório mantém os resultados não medidos explícitos. A fundação modular só
poderá começar depois do relatório real da PoC e decisão do proprietário.

## Project Structure

### Documentation (this feature)

```text
specs/001-poc-fedora/
  spec.md
  checklists/requirements.md
  plan.md
  research.md
  data-model.md
  contracts/ipc.md
  contracts/validation.md
  quickstart.md
  tasks.md                       # Gerado pelo fluxo speckit-tasks
```

### Source Code (repository root)

Estrutura prevista para a PoC, incluindo arquivos já criados na preparação.

```text
src/
  App.vue
  shared/contracts/poc.ts
  modules/editor/EditorPanel.vue
  modules/language/lsp.ts
  modules/terminal/TerminalPanel.vue
  modules/git/GitPanel.vue
  modules/search/SearchPanel.vue
  modules/ai/CommitPanel.vue
src-tauri/
  Cargo.toml
  build.rs
  tauri.conf.json
  capabilities/poc.json
  permissions/poc.toml
  src/lib.rs
  src/core/{workspace,operation,error,evidence}.rs
  src/ipc/mod.rs
  src/security/{paths,redaction}.rs
  src/services/{filesystem,language,terminal,git,search,credentials,ai_mock}.rs
  tests/{ipc,filesystem,language,processes,git,search,credentials,ai_mock}.rs
fixtures/
  php/                          # Fontes e expectativas por minor PHP
  laravel/                      # Um projeto mínimo por major da matriz
  security/                     # Sentinelas/segredos fictícios
  git/README.md                 # Receita de repositórios temporários; sem remote externo
  manifest.json                 # Matriz/expectativas, sem resultados inventados
scripts/poc/{inventory,validate,measure}.py
tests/{unit,integration,desktop}/
docs/poc/{environment,results,decision}.md
```

**Structure Decision**: reaproveitar os limites frontend/Rust já aprovados, com painéis mínimos
e serviços tipados para os experimentos. `CommandRegistry`, `ModuleRegistry`, preferências
completas e arquitetura definitiva de eventos ficam para a fundação após a PoC. Contratos aqui
são do protótipo e podem ser revisados com evidências; nenhuma nova plataforma foi escolhida.

## Complexity Tracking

Nenhuma violação constitucional ou serviço extra. Workers Monaco locais, stdio LSP, PTY e
processos CLI são exigências existentes. Não adicionar IDE Helper, stubs gerados, banco,
container obrigatório ou provedor IA para obter aparência de cobertura Laravel.

## Execução e checkpoints

1. Inventário, proposta concreta de instalação e autorização; resolver ferramentas e registrar
   versões/hashes/lockfiles. Falhas de resolução são reportadas, sem ignorar requisitos de plataforma.
2. Base mínima: janela, tipos/erros, autorização de workspace, limites/cancelamento e coleta de
   evidências. Não confundir essa base do protótipo com a etapa 1 do roadmap do produto.
3. Incrementos P1: edição (US1), PHP/Laravel (US2), proteção de acesso/cofre (US4) e instrumentação
   do relatório (US6). A coleta final US6 depende das histórias instrumentadas, inclusive P2.
4. Incrementos P2: terminal/Git/busca (US3) e sugestão IA mock (US5), cada um com testes próprios.
5. Executar toda a matriz e o guia, consolidar relatório/decisão. Casos dinâmicos Laravel são
   exploratórios: devem ser medidos e registrados, sem exigir cobertura completa. Erros do
   protocolo, perda de dados e falhas no PHP convencional continuam bloqueantes.

Versões de dependências são fixadas durante a preparação real, sem trocar a stack. Se alguma
resolução exigir mudança relevante, parar, registrar ADR e obter decisão do proprietário.
