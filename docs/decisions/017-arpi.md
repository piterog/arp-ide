# ADR 017 — abertura de projeto com arpi no Fedora

**Aprovada e verificada manualmente pelo proprietário em 16/12/2026**

O proprietário escolheu `arpi` para abrir o ArP no terminal. O nome `arp` pertence
ao net-tools no Fedora. A sugestão anterior era `arp-ide`. Um alias simples abriria
apenas a tela inicial, exigindo nova escolha da pasta.

## Decisão

Aceitar uma pasta explícita do processo como seleção para a janela principal.
Resolver a entrada relativa ao diretório de execução e passar pela mesma abertura
por descritor do seletor nativo antes de iniciar a interface. Recusar links
simbólicos e caminhos inválidos. O frontend consulta a seleção inicial via
`workspace_open` sem fornecer ou receber caminhos absolutos. A raiz permanece
privada no Rust. Aplicar a ADR 016 com confiança inicialmente desativada.
Usar o primeiro alvo de análise do seletor. Para outro alvo, abrir pelo seletor.

Sem argumento, inclusive pelo menu, manter as boas-vindas. Instalar apenas para
o usuário. Manter a identidade local do aplicativo e o supervisor interno do PHP.

## Consequências e verificação

Cada chamada inicia uma instância. A pasta digitada pode ficar no histórico do shell
e nos argumentos do processo. A instalação local precisa acompanhar novos builds.
O proprietário confirmou que `arpi .` abriu o projeto de demonstração com os arquivos. A abertura automatizada pela janela permaneceu sem validação neste ambiente. Ver [registro da entrega](../evidence/002-ide-diaria.md).
