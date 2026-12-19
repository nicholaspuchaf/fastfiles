# Rustfiles no Linux

O explorador funciona de forma independente das integrações abaixo. A instalação do pacote não altera o aplicativo padrão, os atalhos nem a preferência de portal.

## Arch Linux e CachyOS

Na raiz do repositório, gere o pacote local. O PKGBUILD usa os fontes da árvore atual e o Cargo.lock.

```bash
cd packaging/arch
makepkg -s
sudo pacman -U ./rustfiles-0.1.0-1-x86_64.pkg.tar.zst
```

Instale apenas os complementos que pretende usar. A interface do Rustfiles, incluindo o seletor de arquivos, usa Rust e GPUI. A integração opcional com os serviços do desktop usa Python e GObject.

| Recurso | Pacotes ou serviços |
| --- | --- |
| Associação de pastas | `xdg-utils` |
| Arraste entre programas | Wayland e programas com suporte a URIs locais. Para copiar e colar pelo teclado, use `wl-clipboard`. |
| Abrir com e autenticação gráfica | `python-gobject gtk3` |
| USB | `util-linux udisks2` e uma sessão com agente Polkit para solicitações de permissão |
| SFTP | `gvfs openssh` e a ponte FUSE do GVfs |
| SMB | `gvfs gvfs-smb` |
| Android | `gvfs gvfs-mtp` |
| Notificações | Um serviço de notificações na sessão, como mako ou dunst |
| Portal de arquivos | `xdg-desktop-portal python-gobject` e o portal do seu compositor |

Para habilitar os recursos de dispositivos, rede e escolha de aplicativos no Arch, use

```bash
sudo pacman -S --needed udisks2 gvfs gvfs-mtp gvfs-smb openssh python-gobject gtk3
```

## Versão portátil

Extraia o pacote Linux e execute `./rustfiles-portable` em uma pasta gravável. O diretório `profile/` ao lado do binário guarda preferências, sessão e histórico de operações. A lixeira, as associações de aplicativos, credenciais e montagens pertencem à sessão do sistema. Execute `./rustfiles` para usar o perfil normal. O binário ainda requer bibliotecas gráficas compatíveis.

Para gerar o arquivo local, use `bash tools/linux-release.sh` na raiz do repositório. A saída e o SHA-256 ficam em `dist/`.

## Gerenciador padrão e atalhos

Abra **Configurações → Tornar padrão** ou use `rustfiles --set-default`. O aplicativo salva a associação anterior de `inode/directory` no perfil XDG do usuário e confirma a mudança com `xdg-mime`. Ao executar fora de `/usr/bin`, o lançador local aponta para o caminho atual do binário. Se mover o executável, refaça a associação.

Teste com `xdg-open "$HOME"`. Para voltar, use **Restaurar anterior** ou `rustfiles --restore-default` antes de remover o Rustfiles. A restauração exige uma associação anterior válida e que o Rustfiles ainda seja o padrão. Aplicativos que usam um gerenciador próprio ou a interface D-Bus FileManager1 podem ignorar a preferência.

O identificador da janela é `rustfiles`. Para abrir com **Super+E**, substitua o atalho existente no compositor. Os exemplos pressupõem que `rustfiles` esteja no PATH.

| Configuração | Linha |
| --- | --- |
| Sway | `bindsym $mod+e exec rustfiles` |
| Hyprland em Lua | `hl.bind("SUPER + E", hl.dsp.exec_cmd("rustfiles"))` |
| Hyprland em Hyprlang | `bind = SUPER, E, exec, rustfiles` |

## Dispositivos e rede

Abra **Dispositivos e rede** e use **Atualizar** depois de conectar um dispositivo. A barra mostra a fração ocupada e o texto mostra os bytes livres para o usuário.

- Use **Montar** e **Desmontar** nas partições USB reconhecidas. Aguarde o fim das transferências. UDisks pode recusar a desmontagem de um volume ocupado. A desmontagem não desliga o dispositivo.
- Desbloqueie o Android, selecione transferência de arquivos por USB e clique no dispositivo MTP.
- Clique em **SMB** ou **SFTP** e complete o endereço. Também é possível usar **Ctrl+L**, **Ctrl+U** e digitar `smb://servidor/pasta` ou `sftp://usuario@servidor:2222/pasta`. Deixe a senha para a janela de autenticação do sistema.
- O Rustfiles navega pelos caminhos locais que o GVfs expõe em `$XDG_RUNTIME_DIR/gvfs`. A disponibilidade de permissões, gravação, renomeação e sincronização depende do servidor e do dispositivo. O motor pode recusar operações sem as garantias exigidas. Use F5 se não houver atualizações automáticas.

O arraste para outro programa oferece arquivos reais ao compositor. Ao receber arquivos externos, o Rustfiles solicita uma cópia. Para escolher outro aplicativo, clique com o botão direito em um arquivo e use **Abrir com…**. Em **Configurações**, alterne **Notificações** para os avisos de transferências e compactados.

## Diálogos de abrir e salvar

O pacote Arch instala um provedor experimental de FileChooser. Para optar por ele, preserve as demais preferências do seu portal e adicione a linha abaixo na seção `[preferred]` de `~/.config/xdg-desktop-portal/hyprland-portals.conf` ou `sway-portals.conf`. Se o arquivo ainda não existir, copie primeiro a configuração do compositor instalada em `/usr/share/xdg-desktop-portal/`, quando disponível.

```ini
org.freedesktop.impl.portal.FileChooser=rustfiles
```

Inicie uma nova sessão. Para desfazer, remova a linha e entre novamente. Só programas que usam o portal seguem essa escolha. O provedor aceita OpenFile, SaveFile e SaveFiles, com arquivos, diretórios e seleção múltipla. Ainda faltam os filtros de extensão, opções personalizadas e o vínculo modal com a janela solicitante.

Para testar diretamente, execute um dos comandos a seguir. O seletor imprime uma URI local por linha ao confirmar. Esc cancela. Em **Salvar como**, Ctrl+U limpa o nome. Confirme uma segunda vez para escolher um arquivo existente. O aplicativo solicitante grava os dados.

```bash
rustfiles --pick-open "$HOME"
rustfiles --pick-many "$HOME"
rustfiles --pick-folder "$HOME"
rustfiles --pick-folders "$HOME"
rustfiles --pick-save "$HOME" relatorio.txt
```

## Validação

Depois de compilar em release, execute `bash tools/linux-check.sh`. O teste cria um perfil XDG temporário, associa e restaura pastas e exercita as mensagens do portal em um D-Bus privado com um seletor simulado. Requer desktop-file-utils, xdg-utils, dbus, glib2 e python-gobject. A suíte `bash tools/check.sh --ui` cobre a interface GPUI e o desempenho. A conexão com dispositivos físicos e servidores exige testes adicionais na sessão real.
