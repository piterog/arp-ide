# Pesquisa · Decisões propostas para a rodada 003

Leitura do código e das evidências em 16/12/2026. Os exemplos abaixo orientam a implementação futura. Nenhum foi executado nesta rodada.

## 1. A pasta determina o alvo

**Decisão.** Fixar a raiz no Rust e ler somente `composer.json` da raiz via `WorkspaceRoot`, sem seguir links, até 256 KiB + um byte para detectar excesso. Leitura fora da UI com prazo de 2 s, descarte de resposta atrasada e cancelamento no fechamento. Tratar os dados como não confiáveis. Não rodar scripts, PHP ou Composer para detectar a versão.

**Motivo.** Hoje `src/App.vue` envia um alvo antes do diálogo e `WorkspaceRegistry::open_initial` escolhe a primeira entrada. A [ADR 017](../../docs/decisions/017-arpi.md) precisa de revisão explícita nessa regra. A [plataforma do Composer](https://getcomposer.org/doc/06-config.md#platform) pode representar produção. As [restrições de versão](https://getcomposer.org/doc/articles/versions.md#writing-version-constraints) podem admitir várias versões. A decisão proposta é usar o piso declarado das faixas simples como **alvo de análise**, indicando a origem no rodapé.

| Entrada | Resultado proposto |
| --- | --- |
| `config.platform.php` numérico em string, compatível com `require.php` se presente | Preferir a plataforma, por exemplo `8.3.2` com `^8.1` dá 8.3 |
| Sem plataforma, `require.php` exato ou `8.2.*` | Usar major.minor, aqui 8.2 |
| Sem plataforma, `^8.1`, `~8.1.3` ou `>=8.1` isolado | Usar o piso 8.1 se suportado, identificado como mínimo |
| Ausente, formato inválido, plataforma conflitante, união complexa ou alvo fora da matriz | Exibir o motivo e permitir escolher ou adiar |
| `require.laravel/framework` presente | Extrair major única de exata, curinga de major ou faixa ^ de uma major. Conferir o par na [matriz](../../fixtures/manifest.json). Se inconclusivo, preservar a sugestão PHP e pedir só a informação faltante |

Interpretar a expressão inteira no subconjunto acima, comparar patches antes de reduzir a major.minor e recusar formas desconhecidas. Testar a fixture PHP 8.2 e Laravel 11 com PHP 8.4. Reavaliar na próxima abertura. Escolha manual vale na sessão atual.

**Alternativas.** PHP instalado pode divergir do projeto. `composer.lock` pode estar obsoleto. Um resolvedor completo, leitura de `vendor` e instalação de pacotes estão fora desta rodada. A versão usada para iniciar o Phpactor continua independente.

## 2. Identidade da pasta e comandos

**Decisão.** Mostrar no rodapé o nome da raiz selecionada, com identificador curto da janela de projeto para distinguir homônimos. Manter a raiz absoluta privada conforme ADRs 016/017. O rótulo do projeto é estável mesmo após `cd`. Alternativa de caminho completo requer outra decisão de privacidade.

**Decisão.** Menu Vue no cabeçalho existente, inclusive nas boas-vindas. Unificar disponibilidade e execução em `src/shared/commands/registry.ts`, separando comandos das teclas opcionais. Reaproveitar QuickOpen, recentes, proteção de fechamento, preferências e comandos do editor. Propor Ctrl+Shift+G para Git. Alt+F12 e Ctrl+K já existem.

**Motivo e alternativas.** Um menu nativo duplicaria estado entre Rust e Vue. Validar no WebKit a edição da seleção anterior ao foco do menu. Priorizar ações do editor e da área de transferência suportadas por gesto explícito. Se colar não funcionar, explicar como usar o atalho nativo e manter o critério aberto até solução. Uma permissão adicional exige análise de escopo e ADR. Obter a versão de `src-tauri/tauri.conf.json` durante o build evita outra permissão e duplicação de versão.

## 3. Terminal

**Decisão.** Hoje `terminal_open` fixa `/bin/sh`. Consultar a conta do usuário no Rust pelo UID, preferindo o shell de login validado. Se indisponível, considerar `SHELL` herdado válido da sessão e, por último, oferecer `/bin/sh` mediante confirmação explícita. Exibir a alternativa usada. Preservar a PTY interativa, diretório fixado e limites atuais. Não ler configuração do projeto para selecionar executável.

**Motivo e alternativas.** O menu e o terminal de origem podem herdar ambientes diferentes. Um shell escolhido pelo frontend ampliaria permissões. O shell interativo pode carregar a configuração pessoal, por isso apenas `+` ou a ação explícita de iniciar pode abrir sessão confiável.

**Decisão.** Aproveitar `TerminalService::next_output`, inclusive sua espera de 500 ms. Amostrar o diretório do líder da sessão Linux por `/proc/<pid>/cwd` com PID e início do processo revalidados, no máximo duas vezes por segundo por sessão. Transmitir somente o nome final sanitizado quando mudar, sem atrasar saída contínua. Sem acesso, conservar o último nome válido e indicar indisponibilidade. Duplo clique ou F2 fixa nome local. Limpar restaura o nome automático.

**Alternativas.** Ler o prompt ou confiar em sequências de título permite nomes forjados. Uma consulta periódica separada criaria trabalho extra. A pasta observada é a do shell principal. Comandos remotos e shells aninhados não determinam esse nome.

## 4. Altura do painel

**Decisão.** Calcular o limite a partir da área central medida. Hoje há um máximo de 500 px no componente e na sessão Rust, além de `55vh` no CSS. Separar altura desejada de altura visível e preservar o formato em pixels da sessão v1. Aplicar a expansão ao terminal e limitar os outros painéis conforme o comportamento atual.

**Alternativas.** Só trocar o CSS manteria os demais limites. Uma migração para porcentagem exigiria nova versão do registro. A dimensão visual independe da grade da PTY.

## 5. Marca

**Decisão.** Propor uma cabeça de harpia brasileira com crista, contorno neon e versão simplificada para ícones. Confirmar a interpretação de “arpia” com uma prova antes da adoção. Usar SVG local estático e PNG derivado para o ícone usado pelo Tauri e pelo instalador.

**Motivo e alternativas.** Um desenho detalhado com brilho intenso perde legibilidade a 16 px. A alternativa mitológica pode ser avaliada na revisão visual. Sem animação, fontes externas ou ativos remotos.
