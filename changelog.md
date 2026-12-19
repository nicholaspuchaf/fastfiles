# Histórico de alterações do Rustfiles

## 2026-12-19

### [20b79e8](https://github.com/nicholaspuchaf/fastfiles/commit/20b79e8c72f7e12808af61e9d856195127780f79) — Distribuição e portal do Linux

- O pacote Linux inclui o lançador portátil, exemplos de Super+E no Sway e Hyprland e o [guia de instalação e reversão](docs/LINUX.md).
- O PKGBUILD gera um pacote Arch a partir dos fontes locais. Ele instala o provedor opcional de diálogos de abrir e salvar para aplicativos que usam o portal XDG.
- A validação da release Linux verifica a associação de pastas em perfil temporário e testa o protocolo do portal com um seletor simulado em D-Bus privado.

### [379bb13](https://github.com/nicholaspuchaf/fastfiles/commit/379bb13ad2bf68e9e8058d1acba47ce57eb31ef4) — Integração com o desktop Linux

- Em Configurações, é possível definir o Rustfiles como aplicativo padrão de pastas, restaurar o anterior e alternar notificações de transferências e compactados.
- O painel Dispositivos e rede mostra o espaço livre, permite montar e desmontar unidades USB e oferece acesso a SMB, SFTP e Android com os complementos do GVfs.
- O menu de contexto ganhou a opção Abrir com. No Wayland, arquivos locais podem ser arrastados entre programas.
- O seletor GPUI aceita arquivos, pastas e seleção múltipla. Ao salvar, solicita confirmação para escolher um arquivo existente. O perfil portátil separa preferências, sessão e histórico.

### [67c0206](https://github.com/nicholaspuchaf/fastfiles/commit/67c0206cf4df3937b4dfdd2bdf3eaf8aaa13b5b6) — Guia de uso e funcionalidades em português

- O [README](README.md) detalha os recursos disponíveis, as limitações por plataforma e o que ainda está em desenvolvimento. Inclui instruções para verificar downloads, compilar, testar e trabalhar com compactados.
- O [backlog](BACKLOG.md) registra as entregas da Etapa 6 e as pendências de compatibilidade, edição e integração com a fila de transferências.

### [a118bf9](https://github.com/nicholaspuchaf/fastfiles/commit/a118bf9f346049c71b9f1ac08f09dc909984d102) — Etapa 6 — Arquivos compactados

- ZIP, 7Z, RAR, TAR, TAR.GZ, TAR.ZST e ISO 9660 podem ser abertos como pastas em modo de leitura. O Rustfiles guarda o índice do último pacote em memória para acelerar a navegação.
- É possível extrair tudo, selecionar itens ou arrastá-los para uma pasta, aba ou painel. A extração valida os caminhos e usa uma pasta temporária antes de publicar o resultado sem sobrescrever itens existentes.
- O menu de contexto permite criar ZIPs com barra de progresso e senha opcional com AES-256. A criação e o uso de senhas estão disponíveis apenas para ZIP.
- A verificação de integridade pode ser iniciada pela interface e é automática na criação de ZIPs.
- Os testes cobrem os sete formatos, arraste entre painéis, senhas incorretas, arquivos corrompidos, colisões, links e caminhos maliciosos.
