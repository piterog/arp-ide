# Estado mínimo proposto

Preferir os tipos em [poc.ts](../../src/shared/contracts/poc.ts). Cada janela tem seu próprio estado. Não criar uma segunda cópia reativa do texto do Monaco.

| Campo | Regra |
| --- | --- |
| Document.key | Workspace atual e caminho relativo validado. Uma aba por chave. |
| Document.revision | Última FileRevision lida ou confirmada pelo backend. Não avançar ao receber notificação de disco. |
| Document.dirty | Derivado do buffer e da versão salva. Concluir um salvamento antigo não limpa uma edição posterior. |
| Document.view | Cursor, rolagem e seleção locais ao documento. O histórico de desfazer fica no modelo vivo. |
| Window.active | Chave de documento aberto ou vazio. Resposta atrasada não rouba foco. |
| Window.dirty | Há pelo menos uma aba alterada. Serializar notificações ao Rust e preservar a proteção se o envio falhar. |
| Entry.path | Caminho relativo UTF-8 devolvido pelo backend. Revalidar no acesso. |
| Entry.kind | Arquivo regular ou diretório permitido. Links e entradas especiais não são navegáveis. |
| Session.layout | Versão do formato, ordem e posições das abas, aba ativa e dimensões dos painéis por identidade local do projeto. Sem texto, confiança, processos ou credenciais. |
| Preferences.editor | Fonte, tamanho e indentação validados, com retorno aos padrões. Separados dos metadados de sessão. |

Abertura → carregamento → edição ou somente leitura. Salvar com revisão divergente mantém o buffer e oferece comparação. Fechar uma aba limpa libera observação, documento LSP e modelos. Aba alterada oferece salvar ou cancelar. Fechar o workspace invalida operações pendentes e libera recursos. Revogar confiança mantém a edição local e encerra ferramentas privilegiadas.
