# Rascunho de qualificação · codex · 31/12/2026

**Estado:** preparação parcial T097/T098, sem autorização G3. Não executar este
roteiro nem marcar como qualificado. G2 usa ferramentas falsas; T099 ainda precisa
entregar o harness opt-in/dry-run antes de solicitar a execução concreta.

## Candidato identificado por leitura local

- Descoberta: `/home/piterortiz/.local/bin/codex`.
- Arquivo resolvido: `/home/piterortiz/.codex/packages/standalone/releases/0.180.0-x86_64-unknown-linux-musl/bin/codex`.
- Tamanho: 317412152 bytes; UID 1000, modo 0o755.
- SHA-256 observado: `046cfe6da4cb02263537141873d63f8a7b457062aabc4a47d99a08c37ccec51b`.
- --version/--help não executados; versão no pathname não comprova versão ou origem.
- Origem upstream ainda não autenticada. Registro e runtime não foram aprovados.

[Inventário](../../../../docs/evidence/assets/us5-desktop/real-candidates-metadata.json)
contém resultado de readelf, sem executar o candidato. Bibliotecas/loader do SO
seguem hipótese explícita G1; bundles/recursos/configurações mutáveis externos ao
artefato exigem cobertura própria ou recusa. Não inferir contenção só por ELF nativo.

## Perfil candidato a conferir antes de qualquer envio

`exec --sandbox read-only --skip-git-repo-check --ephemeral --ignore-rules --ignore-user-config --color never -c web_search="disabled" -c model_reasoning_effort="low" --output-schema <arquivo privado> -o <arquivo privado>`; desabilitações da lista fechada CODEX_DISABLED em ai_tools.rs; prompt por stdin `-`

Flags são a proposta herdada do backend atual, não prova de compatibilidade deste
artefato. Opção desconhecida, tool/hook/plugin ou contexto adicional não demonstrado
impede a chamada e mantém produção bloqueada. Não remover controles para fazer passar.
Modelo proposto: padrão da ferramenta (sem flag de modelo), a exibir na prévia; destino
OpenAI. Conta é a já configurada na CLI do proprietário, sem ler/alterar/exportar
credenciais. Login/disponibilidade/custo não foram verificados.

## Conteúdo e orçamento a fechar no dry-run T099

Somente repositório novo de demonstração, um arquivo src/InvoiceTotals.php, diff
staged alterando retorno de centavos para `max(0, $centavos)`, sem arquivos reais,
histórico, prompt de projeto, remoto ou segredos. Idioma pt-BR, título até 72 caracteres,
corpo até seis linhas. T099 deve materializar a fixture e publicar os bytes exatos do
prompt/diff e seus hashes para revisão; este resumo não é autorização de conteúdo.

Propor no máximo uma geração real por provedor, sem retry automático, mais consultas
locais de versão/ajuda estritamente listadas no dry-run. Preparo/versão 5 s, geração
120 s, streams até 256 KiB cada e orçamento G1 384/400 MiB, uma imagem por processo.
Cota/custo dependem da conta/modelo e permanecem desconhecidos; não estimar preço
ou supor inclusão em assinatura. G3 deve informar e autorizar esse alcance concreto.

## Portões e encerramento

1. Fechar origem/runtime, argumentos, comandos de inspeção e conteúdo/modelo/conta
   exatos; implementar e testar T099 somente com fixtures, sem mudar release.
2. Exibir dry-run completo e solicitar G3 específico antes de qualquer execução do
   candidato. Autorização da US1/T093/G1 não serve para esta etapa.
3. Se autorizado, executar pelo mesmo recurso preservado, registrar versão/identidade,
   flags efetivas, ferramentas expostas, latência/recursos e cancelamento permitido.
   Resultado insuficiente ou alteração de bytes interrompe sem fallback.
4. Coletar grupo/FDs, limpar somente dados da avaliação e registrar erro de cleanup
   se não confirmado. Nenhuma alteração Git no projeto real, credencial ou instalação.
5. Submeter registro/evidência a G4; só aceite explícito pode promover a política.
   Nem G3 nem o êxito de outro provedor equivalem a G4 ou encerram G5/US5.
