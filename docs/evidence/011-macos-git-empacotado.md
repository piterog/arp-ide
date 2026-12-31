# Experimento · Git compilado e incluído no XPC

**Estado:** a [execução 50914569725](https://github.com/piterog/arp-ide/actions/runs/50914569725), do commit `3c1c50f` na branch `003-melhorias-piloto`, passou nos dois jobs no runner macOS ARM64. Este experimento não gera instalador nem distribui Git ao colega.

## Desenho

O [script experimental](../../scripts/poc/macos-xpc/build-fixture-git.sh) obtém o código-fonte Git 2.56.1 de kernel.org e verifica o SHA-256 fixado `f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f`, conferido em `sha256sums.asc` obtido do mesmo domínio. Essa comparação verifica correspondência com o valor fixado; a assinatura da lista não foi verificada nesta rodada. O runner compilará somente o binário `git`, com HTTP/HTTPS, Perl, Tcl/Tk, Rust, gettext e expat desativados. Esses parâmetros são apenas para a prova local e não são uma proposta de distribuição completa.

O binário resultante é incluído no bundle XPC temporário, assinado ad hoc e verificado antes do início. O serviço tenta `--version` e `bundle list-heads` no Git incluído, além de registrar caminhos do sistema para comparação. Para o job passar, **o Git incluído** deve funcionar nos dois cenários, e as verificações existentes de restrição a arquivos e rede também devem passar. O Git bundle contém apenas um commit sintético gerado no runner. O workflow registra arquitetura, tamanho e dependências reportadas por `otool -L`.

O bundle de teste copia `COPYING`, `reftable/LICENSE`, `sha1dc/LICENSE.txt` e registro da origem. Isso não é um inventário completo de licenças nem comprovação de cumprimento das condições para distribuição; outras licenças, fontes, bibliotecas e obrigações devem ser verificadas antes de entregar ao colega. Git HTTP/HTTPS, SSH, helpers, operações reais do ArP, repositórios adversos e experiência de instalação não fazem parte da prova.

## Verificação local no Fedora

O tarball baixado correspondeu ao SHA-256 fixado. A compilação local com as mesmas opções genéricas concluiu e o binário relatou `git version 2.56.1`; em repositório sintético, `git bundle list-heads` listou `refs/heads/main`. Esse teste local valida somente o build e a fixture no Fedora. Nenhum programa foi instalado no sistema.

## Resultado no runner macOS

O job XPC e seu passo de compilação/execução passaram. Pelo contrato do script, isso confirma nessa execução: verificação da soma fixada, compilação do Git para o runner, inclusão e assinatura ad hoc do binário no XPC, versão 2.56.1, leitura da referência `main` de um bundle sintético com o Git incluído e os cenários já existentes de recusa de acesso por caminho e rede local. O job separado de descritores também passou. Os metadados públicos não exibem o tamanho nem a lista concreta de bibliotecas impressos em `otool`; esses detalhes permanecem no log autenticado e não foram presumidos.

## Fonte e limitações

[Git: build a partir do código-fonte](https://git-scm.com/install/source) · [Instruções de build do Git](https://github.com/git/git/blob/master/INSTALL) · [Índice de fontes e somas em kernel.org](https://www.kernel.org/pub/software/scm/git/).

O teste macOS usa o runner do GitHub, não o Mac do colega. Um sucesso não comprova o funcionamento do pacote em uma máquina sem ferramentas de desenvolvimento, nem libera o Git para uso em produção. Em falhas, manter o erro e o diagnóstico visíveis, sem recorrer automaticamente ao Git do sistema para declarar a prova aprovada.
