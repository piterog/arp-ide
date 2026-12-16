# Configurações
Precedência: defaults → usuário → projeto confiável (somente chaves permitidas). Políticas de segurança e autorização globais não podem ser enfraquecidas pelo projeto. XDG_CONFIG_HOME, XDG_DATA_HOME, XDG_CACHE_HOME com defaults do SO. Estado de sessão local por ID de projeto. JSON versionado, validação, migração, backup e export sem segredos.

```text
projeto/.arp/
  settings.json
  commands.json
  prompts/commit.md
  prompts/review.md
  prompts/assistant.md
```

Preferências por projeto: PHP executável/versão, LSP, formatador (Pint/PHP CS Fixer), shell, ignorados, indentação, comandos e IA. Configurações compartilháveis podem ser versionadas; estado privado fica fora do repositório. Exemplo em examples/project/.arp/. Variáveis de ambiente secretas são referências ao cofre, nunca valores exportados. Histórico IA local com opção de apagar e desativar.
