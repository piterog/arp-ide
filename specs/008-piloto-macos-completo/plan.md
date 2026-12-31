# Plano 008 · Piloto completo macOS Apple Silicon

**Branch Git:** `003-melhorias-piloto` · **Identificador Spec Kit:** `008-piloto-macos-completo` · **Data:** 22/12/2026 · **Spec:** [spec.md](spec.md). Nenhuma branch Git foi criada.

## Resumo

Portar a experiência Fedora existente para piloto em macOS ARM64, sem preparação manual prévia de Git/PHP/Phpactor. Preservar limites e integridade por capacidade; preparar DMG para pré-release pública no GitHub apenas após implementação e validações, conforme decisão do proprietário de 22/12/2026. O Git XPC reduzido já passou em bundle sintético, mas não suporta HTTPS e não constitui o produto.

## Contexto técnico

Tauri 2, Rust, Vue 3/TypeScript, Monaco, xterm e Git CLI; macOS ARM64 e Fedora existentes. Manter lockfiles e dependências fixas. `src-tauri/src/security/paths.rs`, `src-tauri/src/services/`, `src-tauri/src/ipc/`, `src/modules/`, `src/shared/commands/`, `src-tauri/tauri.conf.json`, `scripts/poc/`, `tests/` e `.github/workflows/` são os pontos previstos. O runner macOS alimenta diagnósticos e fixtures; instalação, UX e processos exigem Mac real. Não assumir equivalência de `openat`, `st_dev`, XPC ou assinatura ao Linux.

## Constituição e portões

- **Identidade/escopo:** plataforma adicional pedida explicitamente; escopo inclui somente a experiência Fedora já disponível, em incrementos rastreáveis.
- **Segurança:** ADR 026 aprovada em direção, porém movimentação de ancestrais, travessia de montagens e isolamento Git ainda exigem solução concreta, evidências e aceite antes de habilitar operações afetadas. `canonicalize`, comparação de dispositivo, snapshot ou XPC isolados não são solução comprovada. Outros sistemas não recebem permissões genéricas.
- **Governança:** projetos técnicos específicos para segurança, empacotamento e dependências relevantes requerem ADR/atualização e aprovação do proprietário conforme `AGENTS.md`. O pedido de plano/tarefas não aprova automaticamente tais projetos. Planejamento e protótipos em fixture podem avançar.
- **Confiabilidade:** testes solicitados na spec, fixtures, casos adversos, cancelamento, ciclo de vida, regressão Fedora e smoke em Mac real. Serviços sem proteção comprovada falham fechados.
- **Desempenho:** preservar limites existentes e medir custos de snapshots, processos e busca no Mac; metas sem medições não são resultados.
- **Distribuição:** pré-release pública no GitHub autorizada pelo proprietário após validação, sem conta Apple Developer. Não alterar credenciais nem enviar dados ou conteúdo externo além do autorizado. Documentar Gatekeeper, acesso e licenças.

**Resultado da revisão após desenho:** planejamento condicionado; portões de segurança e decisões técnicas em [research.md](research.md) ainda não foram demonstrados. Não declarar portabilidade concluída nem iniciar implementação dependente sem resolver/obter aceite. As tarefas de levantamento e protótipo independentes permanecem executáveis.

## Fase 0 · Pesquisa e decisões

[research.md](research.md) registra evidências, alternativas e decisões de processo. Os mecanismos finais de contenção e de montagem permanecem questões técnicas reais, não pressupostos resolvidos. Pesquisa específica e protótipos são tarefas de bloqueio.

## Fase 1 · Desenho

- [Modelo](data-model.md): entidades e restrições de sessão, capacidade, ferramentas e pacote.
- [Contratos](contracts/interface.md): IPC, segurança, arquivos, ferramentas, Git, IA e distribuição.
- [Roteiro de validação](quickstart.md): comandos e condições executáveis quando o código existir, sem resultados inventados.
- [Tarefas](tasks.md): ordem, dependências e cenários por história.

## Sequência proposta

1. Inventário, integração CI e projetos de segurança com portões verificáveis.
2. Raiz segura e arquivos; só depois explorador, sessão, busca e recuperação.
3. Terminal/LSP, ferramentas e cofre; em paralelo apenas tarefas independentes.
4. Git isolado e operações de conta; IA e interface; distribuição de ferramentas e licença.
5. Build, pacote para pré-release, smoke real e feedback; validação Fedora antes de cada integração relevante.

## Riscos e alternativas

Portabilidade pode exigir limites de funcionalidades por falta de equivalência de kernel/sandbox. Não usar ferramentas Apple do runner como dependências presumidas do colega, nem presumir permissão de redistribuí-las. Build próprio de Git com curl/TLS, dependências, SHA e licenças é candidato a avaliar; não é decisão final nem prova de HTTPS/SSH. Keychain e distribuição de PHP/Phpactor exigem escolhas concretas com análise de dependências e integridade. Sem notarização o fluxo Gatekeeper pode exigir interação do usuário e variar conforme políticas do Mac. A licença de distribuição do ArP não está definida; revisão de distribuição precede a pré-release.
