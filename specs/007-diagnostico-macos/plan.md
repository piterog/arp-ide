# Plano 007 · Diagnóstico macOS ARM64

**Branch Git:** `003-melhorias-piloto` · **Data:** 21/12/2026 · **Spec:** [spec.md](spec.md). O identificador retornado pelo setup é `007-diagnostico-macos`; nenhuma branch Git foi criada.

## Resumo

Criar um workflow manual de diagnóstico, sem segredos nem artefato, que executa build frontend e `cargo check` em runner macOS ARM64. O incremento fornece evidência para planejar a portabilidade completa; não muda serviços, permissões da aplicação nem resolve por si os bloqueios observados.

## Contexto técnico

Tauri 2, Rust 1.100.0 conforme ambiente Fedora registrado, Vue 3/TypeScript e Node 24.22.3. Usar `package-lock.json` e `src-tauri/Cargo.lock`; ações GitHub por SHA verificado, com checkout restrito e sem persistir credencial. `macos-15` ARM64 conforme documentação consultada; versão efetiva registrada no job. Testes de análise de workflow e frontend locais; sem validação macOS até execução remota.

## Constituição e portões

- Incremento diagnóstico autorizado e limitado; o pedido de experiência completa permanece em [plano do piloto](../../docs/tasks/002-piloto-macos.md).
- Nenhuma alteração de arquitetura, segurança de arquivos ou operações Git: ADR 026 continua pendente para portabilidade.
- Sem dados reais, credenciais Apple, release ou publicação automática. `contents: read`, checkout sem persistência, sem eventos de PR e execução manual; jobs limitados por tempo.
- Não esconder falhas. Resultado e eventual ausência de execução são documentados. Custos e acesso ao workflow constam no guia.
- Após desenho: os portões para diagnóstico são atendidos; não há autorização implícita para enfraquecer segurança ou declarar paridade.

## Estrutura e desenho

`.github/workflows/macos-diagnostic.yml` contém o workflow; [research.md](research.md) registra alternativas e fontes; [data-model.md](data-model.md) e [contrato](contracts/workflow.md) descrevem entradas e resultados; [quickstart.md](quickstart.md) orienta validação. O workflow chama `npm ci`, `npm run build` e `cargo check --locked --manifest-path src-tauri/Cargo.toml --target aarch64-apple-darwin`. Cada passo falho interrompe a execução e mantém erro no GitHub.

## Riscos

As falhas de compilação identificadas estaticamente são esperadas mas não confirmadas. Disponibilidade e cobrança do runner dependem da conta. GitHub Actions não valida UI ou instalação no Mac do colega. Versões fixas de Node/Rust e imagem podem exigir manutenção futura.
