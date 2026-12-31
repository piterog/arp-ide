# 007 · Diagnóstico de compilação macOS Apple Silicon

**Data:** 21/12/2026. **Estado:** incremento inicial do [piloto completo](../../docs/tasks/002-piloto-macos.md).

## US1 · P1 · Diagnosticar compilação pelo GitHub

Como responsável pelo ArP, quero executar manualmente uma verificação de compilação macOS ARM64 no GitHub, para identificar os impedimentos reais antes de adaptar os módulos.

**Aceite:** um workflow manual, em runner macOS ARM64, registra commit, sistema e versões, instala as dependências pelos lockfiles, prepara o frontend e executa `cargo check --locked` para `aarch64-apple-darwin`. Falhas aparecem no job e não são convertidas em sucesso. Não publica aplicativo, release, artefato ou segredo. Execução remota só é comprovada quando há resultado do GitHub; revisão local não a substitui.

## US2 · P2 · Reproduzir e preservar o diagnóstico

Como responsável, quero instruções para executar e interpretar o diagnóstico sem confundir compilação com suporte ou instalação no Mac.

**Aceite:** documentação registra pré-requisitos, comandos, acesso aos logs, possíveis custos e análise estática de bloqueios. Estado não executado e falhas permanecem explícitos. Regressões locais pertinentes e inspeção do workflow são documentadas.

## Limites

Sem adaptação de segurança, novos IPCs, DMG, distribuição, mudanças em serviços ou promessas de paridade. As adaptações de portabilidade exigem desenho concreto e aprovação da ADR 026 antes das mudanças relevantes. Nenhuma credencial Apple é necessária. Validar alterações em repositório de demonstração; a execução remota depende de disponibilizar o workflow no GitHub.
