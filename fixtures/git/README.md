# Fixture Git local da PoC

`project/src/message.txt` é a única fonte de demonstração versionada nesta fixture. Os testes
copiam esse conteúdo para diretórios únicos em `std::env::temp_dir()`, criam um repositório bare
local e inicializam clones temporários. Nenhum arquivo do projeto de trabalho é usado e nenhum
remoto de rede ou autenticação externa é necessário.

O setup reproduzível é equivalente a:

```bash
git init --bare --initial-branch=main /tmp/arp-demo-remote.git
git init --initial-branch=main /tmp/arp-demo
git -C /tmp/arp-demo config user.name 'ArP Demo'
git -C /tmp/arp-demo config user.email 'arp-demo@example.invalid'
git -C /tmp/arp-demo add src/message.txt
git -C /tmp/arp-demo commit -m 'fixture inicial'
git -C /tmp/arp-demo remote add origin /tmp/arp-demo-remote.git
git -C /tmp/arp-demo push --set-upstream origin main
```

Os testes cobrem status porcelain, diff staged/unstaged, stage/unstage, commit, pull/push local,
conflito de merge e falha de push após commit local. O último caso exige que o commit permaneça
presente e reporta sucesso local parcial; não pressupõe rollback. Todos os comandos são chamados
com argv separados, sem shell, e com prompts Git desativados.
