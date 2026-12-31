# Plano 006 · Git visual e acesso rápido

**Estado:** preliminar para discussão; não autorizado para implementação. **Data:** 21/12/2026. **Branch Git atual:** `003-melhorias-piloto`. **Spec:** [spec.md](spec.md). O setup retornou `006-git-visual-atalhos` como identificador da feature, sem criar branch Git.

## Resumo e contexto técnico

Investigar uma visão Git compreensível e acessos rápidos visíveis e por teclado, aproveitando a entrega 005. Fedora, Tauri 2/Rust, Vue 3/TypeScript, Monaco e Git CLI existentes. Nenhuma dependência nova ou serviço adicional proposto. O desenho depende da preferência do proprietário e da identificação da versão da captura.

## Constituição: verificação inicial e após desenho

- Escopo incremental: proposta limitada à apresentação e ao acesso aos fluxos existentes; priorização pendente.
- Segurança: manter autorização por workspace, geração de confiança, validação de caminhos e contratos existentes; atalhos não contornam prévia nem confirmação. Nenhuma nova operação ou acesso genérico ao Git foi aprovado.
- Confiabilidade: regressões de teclado, foco, modo restrito, estado obsoleto e fluxos existentes; smoke desktop em repositório descartável, em janela larga e estreita.
- Desempenho e acessibilidade: paginação, cancelamento e limites existentes; foco e rótulos acessíveis, sem prometer metas sem medição.
- Governança: layout, teclas e eventual alteração relevante de arquitetura ou contrato estão em discussão. Preparar ADR com alternativas e riscos e obter aprovação antes de mudança relevante.

**Portão de implementação: NÃO APROVADO.** A fase de desenho é proposta; escolhas do proprietário, diagnóstico da captura e avaliação de ADR continuam pendentes. Não declarar o planejamento concluído enquanto decisões essenciais estiverem em aberto.

## Fase 0 · Pesquisa

Veja [research.md](research.md) para comparação e distinção entre capacidades existentes e futuras. Confirmar se a captura é da versão instalada e comparar com o código atual antes de definir migração ou correção.

## Fase 1 · Desenho proposto

- [Modelo](data-model.md): estado de navegação e vínculo ao workspace, sem alterar os contratos Git existentes.
- [Contrato de interface](contracts/interface.md): ações, foco e segurança, com teclas e arranjo sujeitos a escolha.
- [Validação](quickstart.md): cenários em demonstração após implementação, não resultados de testes.

## Estrutura prevista

`src/modules/git/`, `src/layouts/`, `src/shared/commands/`, `src/App.vue`, testes Vitest e desktop em `tests/`; backend Rust somente se requisito aprovado demonstrar necessidade. Não criar `tasks.md` antes da definição do escopo e do fluxo apropriado.

## Riscos e alternativas

Área central pode esconder o editor; painel estreito limita o grafo. Atalhos globais podem conflitar com Monaco, IME ou terminal. Grafo limitado ao HEAD pode parecer completo sem indicação. Cancelamento não implica rollback. O desenho será documentado antes de codificar.
