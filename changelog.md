# Histórico de alterações do Rustfiles

## 2026-12-19

### [67c0206](https://github.com/nicholaspuchaf/fastfiles/commit/67c0206cf4df3937b4dfdd2bdf3eaf8aaa13b5b6) — Guia de uso e funcionalidades em português

- O [README](README.md) detalha os recursos disponíveis, as limitações por plataforma e o que ainda está em desenvolvimento. Inclui instruções para verificar downloads, compilar, testar e trabalhar com compactados.
- O [backlog](BACKLOG.md) registra as entregas da Etapa 6 e as pendências de compatibilidade, edição e integração com a fila de transferências.

### [a118bf9](https://github.com/nicholaspuchaf/fastfiles/commit/a118bf9f346049c71b9f1ac08f09dc909984d102) — Etapa 6 — Arquivos compactados

- ZIP, 7Z, RAR, TAR, TAR.GZ, TAR.ZST e ISO 9660 podem ser abertos como pastas em modo de leitura. O Rustfiles guarda o índice do último pacote em memória para acelerar a navegação.
- É possível extrair tudo, selecionar itens ou arrastá-los para uma pasta, aba ou painel. A extração valida os caminhos e usa uma pasta temporária antes de publicar o resultado sem sobrescrever itens existentes.
- O menu de contexto permite criar ZIPs com barra de progresso e senha opcional com AES-256. A criação e o uso de senhas estão disponíveis apenas para ZIP.
- A verificação de integridade pode ser iniciada pela interface e é automática na criação de ZIPs.
- Os testes cobrem os sete formatos, arraste entre painéis, senhas incorretas, arquivos corrompidos, colisões, links e caminhos maliciosos.
