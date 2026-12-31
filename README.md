# ArP — Artisan PHP

IDE pessoal, leve, modular e segura, inicialmente para Fedora Linux, com objetivo futuro de compatibilidade com outras distribuições Linux e possibilidade posterior de Windows e macOS. Objetivo: substituir o PhpStorm no trabalho cotidiano, sem reproduzir todas as suas funções.

## Abrir no Fedora

Na pasta do projeto, execute `arpi .`. Para escolher outra pasta, use `arpi ~/dev/loja`
ou `arpi "Minha loja"`. O comando `arpi` sozinho e o item **ArP — Artisan PHP** no menu
abrem a tela inicial. Cada chamada cria uma instância. Ao iniciar pelo terminal,
o comando devolve o prompt e o ArP continua aberto quando o terminal é fechado.
Erros de argumentos e de abertura inicial da pasta aparecem no terminal.

O ArP lê o `composer.json` da raiz e mostra o alvo PHP/Laravel no rodapé. Se a
versão for ambígua, use **Depois** para editar ou **Escolher versão** para defini-la.
O rodapé identifica a pasta pelo nome e pelo sufixo da abertura. A confiança
precisa ser concedida a cada abertura. Caminhos
com links simbólicos são recusados. Para nomes iniciados por hífen, use `./-nome`.

### Instalar os atalhos locais

Com o [ambiente Fedora](specs/001-poc-fedora/quickstart.md) preparado e
`desktop-file-validate` disponível, execute na raiz do ArP.

```bash
npm run tauri -- build --no-bundle -- --locked
bash scripts/install-local.sh
```

O script cria `~/.local/bin/arpi` como link para o executável de release e
`local.arp.poc.desktop` em `$XDG_DATA_HOME/applications` (por padrão,
`~/.local/share/applications`). Mantenha `~/.local/bin` no PATH. Os atalhos dependem
desta pasta de trabalho e acompanham novas compilações no mesmo local. Para desinstalar,
remova apenas esses dois atalhos. Consulte a [ADR 017](docs/decisions/017-arpi.md).

## Como continuar em outro computador

1. Extraia este pacote para uma pasta de trabalho.
2. Abra a pasta na ferramenta de desenvolvimento assistido por IA de sua preferência.
3. Entregue à IA o arquivo `START-HERE.md` e instrua-a a ler `AGENTS.md` e `docs/`.
4. Confira a [fila da IDE diária](specs/002-ide-diaria/tasks.md) e o [roteiro do piloto](docs/evidence/002-ide-diaria.md). Consulte o [guia da PoC](specs/001-poc-fedora/quickstart.md) para preparar o ambiente.
5. Opcionalmente inicialize um repositório privado com `git init` e registre a documentação como primeiro commit.

## Documentação

- VISION, REQUIREMENTS, ARCHITECTURE, TECH-STACK: produto e decisões técnicas.
- SECURITY, PERFORMANCE, CONFIGURATION, UI-UX: requisitos transversais.
- TESTING, CODING-STANDARDS, ROADMAP: execução e qualidade.
- modules/: especificações dos módulos.
- decisions/: decisões e questões abertas.

Nome oficial: ArP (Artisan PHP). Nome de repositório sugerido: `arp-ide`; Comando local no Fedora: `arpi`. O utilitário de rede `arp` permanece disponível. Configuração de projeto: `.arp/`. Uso privado, sem licença de distribuição definida.

## Spec Kit com Codex

Spec Kit `1.4.5` configurado neste diretório, com scripts Bash em `.specify/` e nove skills em `.agents/skills/`. A base aprovada usa o binário `arp-poc`, em Tauri 2, Vue 3, TypeScript e Pinia.

Para reproduzir a instalação da CLI no ambiente do usuário:

```bash
uv tool install specify-cli --from git+https://github.com/github/spec-kit.git@v1.4.5
specify version
specify check
specify integration status
```

Para investigar código ou documentação extensa com delegação seletiva de leitura, use
`$economizar-contexto` seguido da pergunta. A skill depende da disponibilidade de
subagentes e de um modelo econômico; a economia de tokens não é garantida.

Abra uma nova sessão do Codex nesta pasta para carregar as skills. O histórico de planejamento inclui os seguintes comandos.

1. `$speckit-constitution`: princípios consolidados na constituição `1.0.0`; usar para futuras emendas.
2. `$speckit-specify`: a PoC de `docs/tasks/000-poc.md` está especificada em `specs/001-poc-fedora/spec.md`.
3. `$speckit-plan` e `$speckit-tasks`: plano, contratos, guia e 50 tarefas da PoC gerados em `specs/001-poc-fedora/`; revisar/atualizar quando novas evidências exigirem.
4. `$speckit-analyze`: verificar consistência entre especificação, plano e tarefas antes da implementação.
5. `$speckit-implement`: consultar a [entrega atual](specs/002-ide-diaria/plan.md) e a [evidência](docs/evidence/002-ide-diaria.md) antes de iniciar outra tarefa.

As novas especificações ficam em `specs/`; a documentação existente continua sendo a referência. Git não foi inicializado, e a extensão Git não foi instalada. Sem Git, use `SPECIFY_FEATURE_DIRECTORY` com o caminho da feature ao executar scripts de planejamento, por exemplo:

```bash
SPECIFY_FEATURE_DIRECTORY="$PWD/specs/002-ide-diaria" SPECIFY_FEATURE_NO_PERSIST=1 bash .specify/scripts/bash/check-prerequisites.sh --json
```

O seletor persistente ainda aponta para a PoC. Documentação oficial: [instalação](https://github.com/github/spec-kit/blob/v1.4.5/docs/installation.md) e [integração Codex](https://github.github.com/spec-kit/integrations/codex.html).

Referência da PoC confirmada pelo proprietário: este computador com Fedora 45 Workstation,
projetos PHP 7.0 em diante sem framework com Composer e Laravel 6 em diante em combinações
PHP compatíveis. Eloquent/Facades serão testados e suas limitações registradas; cobertura
completa não é exigência desta PoC. Ver [decisão de escopo](docs/decisions/001-validation-baseline.md),
[plano](specs/001-poc-fedora/plan.md) e [tarefas](specs/001-poc-fedora/tasks.md).
