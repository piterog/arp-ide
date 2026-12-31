# Guia · diagnóstico macOS

Depois de disponibilizar o workflow no repositório privado, execute-o manualmente na aba Actions, selecionando a revisão desejada, ou por ferramenta GitHub autorizada. GitHub exige que o arquivo do workflow exista na branch padrão para `workflow_dispatch`; confirme as regras e permissões do repositório. [Eventos GitHub](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch).

Leia os logs do job `macos-arm64` e registre commit, versão do sistema, arquitetura, toolchain e o primeiro erro real. O código atual contém dependências específicas de Linux; não presumir falha específica antes de executar. Não há artefato de aplicativo. Repositórios privados podem consumir franquia ou gerar custo.

Para validar localmente a forma do workflow, use um validador de GitHub Actions e execute `npm run build` quando as dependências estiverem instaladas. Essas verificações não substituem o runner. Para rastrear o estado de execução veja [evidência](../../docs/evidence/007-diagnostico-macos.md).
