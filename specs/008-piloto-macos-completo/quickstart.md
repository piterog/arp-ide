# Validação planejada · piloto macOS

Este guia descreve o que executar após cada implementação; não são resultados.

## Preparação e limites de execução

O workflow atual `macos-path-probe.yml` tem dois jobs manuais e independentes, com limites de 25 e 10 minutos; usa `contents: read`, não persiste credenciais do checkout, não publica artefatos e mantém falhas visíveis. O código-fonte Git experimental 2.56.1 tem hash fixado em `build-fixture-git.sh`; a assinatura da lista de hashes ainda não foi verificada. `npm ls --depth=0` e `cargo metadata --offline --locked --no-deps --manifest-path src-tauri/Cargo.toml` passaram no Fedora em 22/12/2026; não substituem instalação limpa nem auditorias. O build experimental sem curl não valida HTTPS.

O repositório `piterog/arp-ide` estava **público** na consulta à API do GitHub em 22/12/2026; o proprietário escolheu pré-release pública quando o pacote estiver validado. Não presumir que um artefato nesse repositório seja privado. GitHub exige acesso de leitura para baixar artefatos e, em repositório público, esse acesso não restringe a distribuição ao colega. Em repositórios privados, o runner pode consumir franquia ou gerar cobrança; a referência consultada indica US$ 0,062/min por job macOS padrão após aplicação das regras do plano, com arredondamento e cotas. O limite total teórico dos dois jobs atuais é 35 minutos, cerca de US$ 2,17 de uso calculado se ambos atingirem o limite; a cobrança efetiva depende da visibilidade, franquia e plano. [Acesso](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts) · [Cobrança](https://docs.github.com/en/billing/concepts/product-billing/github-actions).

1. No Fedora, preparar dependências conforme [guia da PoC](../001-poc-fedora/quickstart.md); executar `npm run build`, `npm run test:unit`, `cargo test --locked --manifest-path src-tauri/Cargo.toml` e os testes específicos afetados. Registrar falhas e versões.
2. No runner macOS ARM64 e, para interface/instalação, no Mac real, usar somente fixtures e pastas temporárias; registrar SO, arquitetura, commit e ferramentas. Executar `python3 -m unittest discover -s tests/integration -p 'macos_path_probe_test.py' -v` e `bash scripts/poc/macos-xpc/run.sh` conforme configuração da prova e suas limitações.
3. Executar as regressões macOS implementadas para caminhos, symlinks, montagens, concorrência, recuperação, autorização, busca e duas janelas; interromper a liberação da capacidade em qualquer garantia não comprovada.
4. Exercitar terminal, diagnósticos/navegação PHP, Git local, IA mock e encerramento, inclusive revogação e cancelamento. Para testes SSH/HTTPS ou IA real, usar apenas dados sintéticos e obter autorização para envio antes de executar.
5. Quando o empacotamento estiver implementado, gerar DMG em runner macOS ARM64, verificar versões, hashes, licenças, assinatura e conteúdo. Instalar, abrir e remover no Mac real; verificar Gatekeeper, ferramentas incluídas e fluxo offline local.
6. Registrar comando, resultado, ambiente, custos observados, falhas e limitações em evidência específica; só solicitar feedback ao colega após aceite dos portões aplicáveis.
