# Demonstração no Fedora

Consultar a [evidência da rodada](../../docs/evidence/002-ide-diaria.md) para distinguir o que já funciona dos critérios que ainda faltam. Usar o ambiente Fedora já preparado conforme o [guia da PoC](../001-poc-fedora/quickstart.md), com dependências locais, Git e Phpactor de demonstração.

Na execução, criar um repositório novo com `python3 scripts/poc/prepare-manual-demo.py` e abrir a pasta indicada por `repo` no ArP iniciado com `npm run tauri -- dev`. Usar dados locais temporários para sessão e recuperação. A demonstração inclui arquivos já staged e um segredo fictício. Conferir o índice, retirar do stage o que não integra o exemplo e nunca enviar a um remoto externo.

| Entrega | Demonstração curta | Resultado esperado |
| --- | --- | --- |
| 1 | Abrir src/demo.php, editar, achar src/change.php pela busca e salvá-lo. Voltar à primeira aba e tentar fechar. | As duas abas mantêm seus estados. O fechamento é protegido. Salvar preserva BOM e CRLF do primeiro arquivo. |
| 2 · PHP | Em uma amostra Composer da [matriz](../../fixtures/README.md), autorizar o workspace, buscar uma classe pelo nome, navegar até definição e referências, voltar e editar. | Posição correta entre arquivos e diagnóstico útil. Sem analisador, a edição permanece disponível. |
| 2 · Terminal e Git | Em repositório descartável confiável, abrir duas sessões, executar `php -v`, recolher e voltar. Comparar dois arquivos e revisar uma mudança salva antes do commit local. | Saída e sessões preservadas. Diff identifica os lados. O commit contém somente a seleção revisada. |
| 3 | Criar pasta e arquivo, tentar repetir o nome, ajustar editor e painel, salvar e reabrir o projeto. | Arquivo anterior intacto. Preferências e abas restauradas conforme decisões aprovadas. Confiança e processos não são restaurados. |

Cada agente verifica apenas o comportamento que mudou antes da integração. Exemplos incluem `npm run test:unit -- tests/unit/editor.spec.ts` ou `cargo test --manifest-path src-tauri/Cargo.toml --test workspace -- --test-threads=1`. O coordenador reúne as verificações comuns uma vez por entrega e registra o cenário observado, falhas e limites. Para a candidata privada, gerar o binário com `npm run tauri -- build --no-bundle -- --locked` e repetir o percurso integrado no Fedora. RPM tem entrega própria posterior.
