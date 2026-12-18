# ADR 016 — sessão e preferências locais do editor

**Aprovada pelo proprietário em 15/12/2026 · D3**

A confiança no projeto passou a ser lembrada pela [ADR 023](023-confianca-lembrada.md).

## Uso e decisão

Ao reabrir manualmente a mesma pasta, restaurar abas, posição do cursor e dos painéis.
Persistir tamanho de fonte, indentação e uso de espaços como preferências do usuário.
Somente dados tipados e versionados nos dados privados da aplicação, fora do projeto.
Comandos restritos à janela dona e ao workspace ativo. O Rust determina a identidade
local por dispositivo e inode da raiz e controla nomes, diretório 0700, arquivos 0600,
escrita atômica e limites de 128 KiB por registro e 32 abas. Oferecer opção de esquecer
a sessão. Revalidar os caminhos na leitura. Não restaurar confiança, processos, comandos,
credenciais ou texto. A recuperação de buffers segue a ADR 004.

## Alternativa e riscos

Em memória, ajustes e abas são perdidos ao sair. Com persistência, nomes relativos podem
revelar metadados do projeto a processos da mesma conta. Uma pasta removida pode ter o
inode reutilizado. Não guardar caminhos absolutos e não abrir projeto sem seleção.
Validar em duas pastas descartáveis, com arquivo ausente e estado inválido.
Ver [configuração](../CONFIGURATION.md) e [contrato](../../specs/002-ide-diaria/contracts/integracao.md).
