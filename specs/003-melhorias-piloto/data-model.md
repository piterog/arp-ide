# Modelo de dados · 003

Campos propostos além dos [contratos existentes](../../src/shared/contracts/poc.ts). Regras do produto compartilhadas entre os adaptadores. Nada novo é persistido além da ampliação do intervalo já salvo.

| Campo | Regra e ciclo de vida |
| --- | --- |
| `Workspace.label` | Texto de exibição da última parte da raiz, sem separadores, controles ou caracteres de direção, de 1 a 128 caracteres. Para raiz sem nome ou texto inválido usar “Projeto”. Exibir junto de um sufixo curto do ID da abertura. Somente leitura e descartado ao fechar. |
| `Workspace.analysis` | União discriminada pendente com motivo e sugestão opcional, ou definido com alvo e origem plataforma, requisito exato, mínimo ou manual. Motivos fechados em ausente, inválido, ambíguo, incompatível, indisponível e limite. Adiar mantém pendente e silencia o aviso até reabrir. |
| `Analysis.target` | Quando definido, par PHP major.minor e Laravel major opcional aceito pelo manifesto. Omitir o par no estado pendente. A mudança manual substitui o alvo só após validação do Rust. |
| `Analysis.generation` | Contador inteiro não negativo por abertura, iniciado em zero. Avançar ao mudar alvo, rejeitar respostas antigas e invalidar diagnósticos antigos. Independente da geração de confiança. |
| `Command.id` | Identificador estável e único do catálogo em [contratos](contracts/interface.md), com disponibilidade por contexto. Menu e teclado chamam a mesma ação. |
| `Command.binding` | Combinação opcional de tecla e modificadores, sem colisão em contextos sobrepostos. Ignorar composição, AltGraph e eventos consumidos. |
| `Edit.selection` | Referência efêmera ao controle, documento, revisão e intervalo anteriores ao foco do menu. Descartar ao mudar alvo, revisão, janela ou fechar o menu. Não armazenar conteúdo da área de transferência. |
| `About.version` | String de versão da configuração Tauri embutida no build. Obrigatória e somente leitura. |
| `Terminal.shell` | Executável absoluto local validado pelo Rust, sem argumentos do usuário. Origem conta, ambiente ou alternativa confirmada. Somente nome e origem chegam à UI. |
| `Terminal.folder` | Último nome do diretório do shell principal, com as regras de texto de Workspace.label. Começa no nome do projeto. Atualização indisponível preserva o nome anterior com aviso. |
| `Terminal.alias` | Opcional, de 1 a 64 caracteres após aparar espaços, sem controles ou caracteres de direção. Vazio remove. Prevalece sobre o nome automático. Descartado ao fechar. |
| `Terminal.state` | Por ID da aba, iniciando → ativa → encerrando → encerrada. Falha de início ou encerramento fica visível e permite nova tentativa. Até quatro sessões ou reservas por projeto. ID de PTY só após abertura. Zero abas é válido. |
| `Dimensions.bottom` | Preferência em pixels CSS finitos de 120 a 16384, sessão v1. Aceita registros anteriores. Limitar a exibição novamente ao restaurar, trocar painel ou redimensionar, sem gravar a redução transitória. |
| `Dock.height` | Para altura central H, terminal chega a ceil(0,90 × H), preservando divisor e controles. Em janela extrema reduzir o mínimo visual antes de cortar controles. Outros painéis conservam o limite anterior. Recalcular ao arrastar ou via teclado e refletir em ARIA. |
| `Brand.asset` | SVG estático local com fundo transparente, sem script nem referência externa. PNG RGBA 128 × 128 derivado da proposta aceita. Preservar nome acessível ArP. |

Um workspace pertence a uma janela e tem uma decisão de análise por vez. O terminal pertence à sessão autorizada da janela. Seu nome nunca é chave de seleção. Reabrir a pasta reavalia Composer e começa sem confiança, processos ou apelidos.
