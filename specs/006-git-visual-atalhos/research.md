# Pesquisa · Git visual e acesso rápido

| Ferramenta | Padrões observados | Possível aplicação no ArP |
| --- | --- | --- |
| [GitKraken](https://www.gitkraken.com/gitkon/gitkraken-client-demo) | Grafo central, alterações atuais, diff por arquivo e painel de commit. | Tornar grafo, alterações e diff acessíveis; não copiar marca ou arte. |
| [GitKraken: teclado](https://help.gitkraken.com/gitkraken-desktop/keyboard-shortcuts/) | Navegação contextual por setas, stage/unstage, foco na mensagem e lista de atalhos. | Considerar atalhos com foco explícito e ajuda; não copiar teclas sem verificar conflitos. |
| [VS Code](https://code.visualstudio.com/docs/sourcecontrol/quickstart) | Alterações agrupadas, diff por arquivo, seleção explícita e grafo. | Manter distinção entre índice e disco e acesso direto à comparação. |
| [GitHub Desktop](https://docs.github.com/en/desktop/overview/keyboard-shortcuts) | Atalhos para alterações, histórico, branches e foco da mensagem. | Considerar alternância direta entre vistas sem depender só do botão lateral. |
| [Fork](https://www.git-fork.com/) | Grafo, diff, seleção por linha e histórico de commits. | Stage parcial é referência futura, não parte deste plano preliminar. |

## Base atual e decisões provisórias

- [Git atual](../../docs/modules/GIT.md) descreve painel direito, barra de ícones, histórico, branches e alterações; [comandos](../../src/shared/commands/registry.ts) definem `Ctrl+Shift+G` para alternar Git e `Ctrl+K` para revisão no contexto aplicável. O rodapé oferece branch, Pull e Push.
- A imagem mostra botões de texto e remoto local exposto, diferentes do painel 005 presente no código. Pode refletir outro build ou versão; isso não foi confirmado. Diagnóstico precede qualquer conclusão.
- A proposta inicial reutiliza serviços existentes, sem ampliar histórico além dos ancestrais do HEAD nem adicionar comandos destrutivos. Visão maior e comandos contextuais são alternativas para debate, não decisões aprovadas.
- Atalhos de exemplos externos podem conflitar com editor, terminal e sistema. Decidir combinações apenas após mapear contextos e verificar conflitos no Fedora.
