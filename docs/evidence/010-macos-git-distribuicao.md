# Pesquisa · distribuição do Git no piloto macOS

**Estado:** pesquisa inicial, 21/12/2026; nenhuma versão escolhida, compilada, empacotada ou distribuída.

O proprietário quer que o colega teste o ArP sem instalar Git manualmente. Os executáveis das ferramentas Apple funcionaram no experimento XPC, mas não se pode presumir que estejam no Mac do colega ou que sua redistribuição seja permitida. A [Apple](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools) descreve as Command Line Tools como uma instalação separada; a [página oficial do Git](https://git-scm.com/downloads/mac) apresenta distribuições macOS de terceiros.

## Alternativas

1. **Compilar uma versão fixada do Git a partir do código-fonte oficial no runner macOS e empacotar os componentes necessários.** É a direção a investigar para dispensar instalação manual; ainda precisa comprovar construção reproduzível, integridade da origem, licenças, binários auxiliares, bibliotecas dinâmicas, assinatura ad hoc, execução no XPC, TLS/SSH e atualizações. Não está aprovada como decisão final.
2. **Redistribuir um pacote de terceiros.** Exige analisar licença, origem, arquitetura, dependências e viabilidade de realocação. A [fórmula Git do Homebrew](https://formulae.brew.sh/formula/git) informa múltiplas licenças e dependências; não se deve presumir que copiar apenas o executável funcione.
3. **Usar Git já instalado no Mac.** Foi demonstrado no runner com o Git direto das ferramentas Apple, mas não atende sozinho ao requisito de funcionar sem preparação prévia. Pode ser alternativa configurável apenas após definir e validar a política de detecção e confiança.

## Trabalho necessário antes de uma decisão

- Selecionar versão e origem verificável; registrar arquivos, ferramentas, hashes, licenças e textos de licença dos componentes efetivamente incluídos. Avaliar as obrigações de distribuição aplicáveis à configuração escolhida, inclusive disponibilização de fontes quando exigida; este registro não é parecer jurídico.
- Produzir build em runner Apple Silicon isolado e verificar dependências com ferramentas do macOS; testar binário e eventuais auxiliares após realocação e assinatura no bundle, inclusive execução a partir do XPC.
- Em repositórios sintéticos, validar formatos suportados, status, diff, branches, histórico, conflitos e cancelamento; validar remoto local e, separadamente, SSH/HTTPS com autenticação apropriada e autorização. Manter hooks e configuração do usuário sujeitos às políticas atuais do ArP.
- Agrupar provas viáveis no mesmo workflow de diagnóstico, registrar falhas e medir tamanho/tempo. Não presumir que um teste de versão ou de `git bundle list-heads` valida o restante.
- Só integrar a distribuição ao aplicativo após ADR/decisão aplicável, revisão de segurança e evidências; não enviar código ou credenciais do colega aos testes.

## Limite atual

O [experimento XPC](009-macos-xpc.md) usa ferramentas instaladas no runner, não um Git empacotado pelo ArP. Ainda não existe instalador macOS funcional nem validação da experiência completa.
