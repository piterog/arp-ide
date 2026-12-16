# Contrato de validação e evidências

**Data**: 2026-12-01. Resultado por cenário e versão, sem inferir suporte por ausência de falha.
Fontes das combinações e ressalvas: [pesquisa](../research.md).

## Matriz inicial congelada para esta PoC

| Identificação | Alvo PHP da fonte | Framework |
|---|---|---|
| php-7.0 a php-7.4 | cada minor 7.0, 7.1, 7.2, 7.3, 7.4 | sem framework, com Composer |
| php-8.0 a php-8.6 | cada minor 8.0, 8.1, 8.2, 8.3, 8.4, 8.5, 8.6 | sem framework, com Composer |
| laravel-6 / laravel-7 / laravel-8 | 7.4 | cada major Laravel 6, 7 e 8 separadamente |
| laravel-9 | 8.2 | Laravel 9 |
| laravel-10 | 8.3 | Laravel 10 |
| laravel-11 | 8.4 | Laravel 11 |
| laravel-12 / laravel-13 | 8.5 | cada major Laravel 12 e 13 separadamente |

São 20 linhas lógicas (12 PHP + 8 Laravel), não o produto cartesiano das versões. Cada linha
tem quatro casos required: completion de classe/método, destino de definição, conjunto de
referências e diagnósticos conhecidos. Laravel acrescenta exemplos exploratory de Eloquent e
Facades com conclusão por caso. Não é necessário executar banco ou subir servidor web.

Fixar patch exato e lockfile das dependências de cada fixture no preparo. Dependências Laravel
devem ser legítimas do framework; stubs inventados não comprovam suporte real. Configurar
PHP-alvo explicitamente no analisador. PHP 8.6 é candidato de análise, sem alegação de suporte
até o teste. Novas versões após esta data exigem ampliar a matriz antes de declarar suporte.

Esta matriz valida análise de código, não a execução de todos esses runtimes no host. Resolução
Composer com platform.php pode preparar dependências, mas não simula execução. Usar Composer
com scripts/plugins desabilitados em fixtures e registrar erros de plataforma/auditoria;
nunca usar ignore-platform-reqs nem desligar auditoria global para forçar sucesso. Se uma fixture
legada não resolver de forma segura, registrar impedimento e alternativa local isolada proposta,
obtendo decisão antes de instalar runtime/container ou mudar políticas. Não executar Artisan
nem instalar IDE Helper automaticamente.

## Resultados e trilha de execução

[O manifesto da matriz](../../../fixtures/manifest.json) declara IDs, versões, classes de aceite e
expectativas sem conter resultados preenchidos. `docs/poc/results.json` contém registros reais do modelo
[ValidationResult](../data-model.md), com ambiente, cenário, recurso, esperado, observado,
estado e evidência redigida. `docs/poc/results.md` apresenta a mesma informação para revisão.
Medições brutas redigidas ficam em `docs/poc/evidence/`; não armazenar segredos nem buffers reais.

Casos required falhos ou não executados não permitem recomendar seguir sem uma decisão explícita
de revisão do proprietário; registrar relatório incompleto é permitido, chamá-lo aprovado não.
Casos exploratory falhos não bloqueiam por falta de cobertura completa, mas precisam constar no
relatório. Falha de segurança ou integridade ocorrida num caso exploratory continua bloqueante.
Cada resultado marca explicitamente `securityIncident`; esse sinal bloqueia a recomendação em
qualquer classificação.
O proprietário decide seguir ou revisar em `docs/poc/decision.md`; não presumir sua aprovação.

## Protocolo de comparação

**Decisão do proprietário em 2026-12-08:** comparação com PhpStorm dispensada. O protocolo
abaixo é referência histórica opcional e não bloqueia a PoC. Medições parciais não comprovam
que um aplicativo consome menos que outro.

Usar os mesmos arquivos/fixture, hardware e sessão. Registrar versão/build/configuração de
ArP e PhpStorm, indexação concluída, processos incluídos, condição de cache e coleta.
Medir binário de build sem servidor Vite, não comparar debug do ArP com release do outro editor.

Executar três repetições independentes de cada cenário: sem projeto; projeto carregado frio e
quente; repouso após indexação; edição/autocomplete; busca; duas janelas; fechamento. Medir
startup até interface utilizável, CPU em janela declarada, latências e memória da árvore inteira
(app, WebKitGTK, LSP e filhos). Informar PSS quando acessível e RSS separado. Registrar método de
preparação do cache; não limpar caches globais do SO nem encerrar aplicativos do usuário.

Em cada execução, capturar inventário de processos antes/depois, distinguir PIDs existentes dos
criados pela sessão e verificar teardown dentro do limite do contrato IPC. Se permissões impedirem
PSS, registrar motivo e o dado alternativo; não apresentar RSS como PSS nem dupla soma como total.
Métricas impossíveis de medir permanecem nulas, com impedimento. Resultados não são preenchidos
durante planejamento.

## Segurança, confiabilidade e operação offline

Usar sentinelas externas ao workspace, caminhos Unicode/espaços, symlinks trocados durante a
operação, arquivos sem permissão, arquivo grande, conflitos de escrita e crash recovery.
Testar cofre normal/indisponível sem valores reais; filas/saída intensa, ferramenta ausente,
timeout, cancelamento e fechamento de sessão. Git usa repo e bare local descartáveis.

Offline é um cenário do build empacotado após dependências/fixtures preparadas: edição, linguagem,
pesquisa, terminal e Git remoto local devem continuar. IA usa mock e não abre conexão externa.
Registrar observação de rede do processo sem mudar a conectividade global do computador.
