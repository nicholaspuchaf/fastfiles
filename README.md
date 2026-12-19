# Rustfiles

O Rustfiles é um explorador de arquivos para computador, desenvolvido em Rust com interface gráfica em GPUI. Você pode abrir duas pastas lado a lado, pesquisar em subpastas, conferir arquivos sem sair da janela e acompanhar cópias enquanto continua navegando.

**Linux é a plataforma principal. Windows x64 está em fase experimental. A versão para macOS ainda está em planejamento.**

[Funcionalidades disponíveis](#funcionalidades-disponíveis) · [O que ainda falta](#o-que-ainda-falta) · [Baixar e verificar](#como-baixar-e-verificar) · [Guia de uso](#guia-de-uso) · [Compilação e testes](#desenvolvimento)

## Compatibilidade

| Plataforma | O que funciona hoje | Limitações e cuidados |
| --- | --- | --- |
| Linux x64 | Interface em Wayland e X11, abertura pelo aplicativo associado via `xdg-open`, acompanhamento de pastas por `inotify`, lixeira pessoal e movimentação entre volumes. | No Sway, inicie o programa dentro da sessão gráfica. Para copiar e colar pelo teclado no Wayland, instale `wl-clipboard`. O arraste nativo é independente desse utilitário. |
| Windows x64 | Executável com Direct3D 11, unidades na barra lateral, cópia verificada, movimentação na mesma unidade e lixeira interna com restauração. | Use cópias de teste. A área de transferência de arquivos e a lixeira são próprias do Rustfiles. A cópia recusa links e junções e não preserva todos os metadados NTFS. Consulte o [guia do Windows](docs/WINDOWS.md). |
| macOS | Ainda sem pacote de instalação. | Faltam adaptar as integrações do sistema, compilar e testar em equipamento com macOS. |

## Funcionalidades disponíveis

| Área | O que você pode fazer |
| --- | --- |
| Navegação | Abrir pastas pelo caminho, pelos segmentos da barra de endereço ou pela lateral. Voltar, avançar, subir um nível e manter histórico, filtro e ordenação independentes em cada aba. |
| Abas e janelas | Reordenar abas por arraste, destacar uma aba em outra janela e recuperar até 20 abas fechadas. Ao iniciar sem indicar uma pasta, restaurar as abas e a divisão da janela principal. |
| Dois painéis | Visualizar duas pastas ao mesmo tempo, ajustar a largura pelo divisor, alternar o foco e arrastar arquivos de um painel para o outro. |
| Lista e grade | Alternar entre detalhes e ícones grandes, ajustar colunas e zoom, exibir itens que começam por ponto e ordenar por nome, tipo, tamanho ou modificação. A ordem natural coloca `foto2` antes de `foto10`. |
| Seleção e propriedades | Marcar itens isolados, intervalos ou uma área retangular. Conferir a soma dos arquivos selecionados e calcular o tamanho de uma pasta sob demanda, com opção de cancelar. |
| Busca | Filtrar enquanto digita, incluir subpastas e combinar nome, extensão, tamanho e data. Por exemplo, `relatório ext:pdf tam:>=1MiB data:>=2026-01-01` procura PDFs de pelo menos 1 MiB modificados a partir dessa data. |
| Organização | Fixar e ordenar favoritos, aplicar as etiquetas Trabalho, Revisar ou Concluído e consultar o estado dos arquivos no Git sob demanda. |
| Operações | Criar arquivos e pastas, copiar, recortar, colar, duplicar, mover, renomear e enviar à lixeira. A renomeação em lote mostra os nomes propostos, permite numeração e detecta colisões antes da confirmação. |
| Transferências | Acompanhar até quatro lotes simultâneos por janela. Ver progresso, velocidade e tempo estimado, pausar, retomar ou cancelar. Em conflitos, ignorar, manter ambos ou substituir arquivos compatíveis. |
| Proteção dos dados | Conferir os bytes copiados, desfazer e refazer até 50 lotes por janela, consultar os 100 lotes mais recentes e revisar operações interrompidas. A recuperação depende da fase em que ocorreu a falha. |
| Compactados | [Navegar e extrair](#arquivos-compactados) em sete formatos, criar pacotes nos mesmos formatos e verificar a integridade. ZIP admite senha. |
| Prévia rápida | Pressionar Espaço para ver imagens, SVG, dados EXIF, apresentações de slides, PDF paginado, vídeo, áudio, texto, código, Markdown e amostras de fontes. Consulte os [formatos, controles e leitores opcionais](#directlook). |
| Aparência e idioma | Usar [temas e ícones personalizados](#aparência-e-liquid-glass), ajustar o destaque, a densidade, a transparência e as animações, escolher português ou inglês ou acompanhar o idioma do sistema. As preferências ficam salvas. |
| Desktop Linux | [Configurar o Linux](docs/LINUX.md) para abrir pastas no Rustfiles, usar atalhos no Sway e Hyprland, arrastar arquivos entre aplicativos, escolher **Abrir com…** e receber notificações. Há um seletor experimental para o portal de arquivos. |
| Dispositivos e rede | Ver espaço disponível, montar e desmontar dispositivos USB via UDisks e navegar por SMB, SFTP e Android via GVfs. |
| Comandos e integrações | Usar o menu de contexto, pesquisar ações na paleta, personalizar atalhos da paleta e abrir a pasta no terminal, no VS Code, no Zed ou no editor configurado. |

### Linux, Arch e CachyOS

O [guia Linux](docs/LINUX.md) explica como instalar o pacote Arch, configurar Super+E, ativar ou reverter o gerenciador padrão e usar o portal de abrir e salvar. Para testar a versão portátil, extraia o pacote Linux e execute `./rustfiles-portable`. O lançador guarda o perfil ao lado do executável.

Abra **Dispositivos e rede** para consultar o espaço livre, acessar um pendrive ou selecionar um Android. Use **Ctrl+L**, **Ctrl+U** e informe `smb://servidor/pasta` ou `sftp://usuario@servidor/pasta`. A autenticação é feita pelo sistema. O aplicativo continua funcionando quando os complementos de rede estão ausentes.

### Experimente em um minuto

1. Abra uma pasta de teste, pressione **Ctrl+T** e navegue até outra pasta na nova aba.
2. Pressione **F3** para dividir a janela. Use **Tab** para alternar o painel ativo.
3. Selecione uma imagem e pressione **Espaço**. Use a roda para ampliar e **Esc** para voltar.
4. Arraste um arquivo para o outro painel. O gesto padrão copia o arquivo. Abra o histórico com **Ctrl+J**.
5. Pressione **Ctrl+Shift+P** e digite parte do nome de uma ação para encontrá-la na paleta.

### Arquivos compactados

Use **Enter** ou um duplo clique para abrir o pacote. Navegue pelas subpastas, filtre os nomes e selecione itens como em uma pasta comum. Use **Alt+↑** para subir um nível. O Rustfiles mantém o índice do último pacote em memória, sem extrair o conteúdo para navegar.

| Formato | Navegar, extrair e verificar | Criar | Senha |
| --- | --- | --- | --- |
| ZIP | Sim | Sim | Leitura e criação com AES-256 |
| 7Z e RAR | Sim, para as variantes compatíveis com os leitores | Sim | Não |
| TAR, TAR.GZ e TAR.ZST | Sim, inclusive .tgz e .tzst | Sim | Não |
| ISO 9660 | Sim | Sim | Não |

- **Extrair tudo** cria uma pasta ao lado do pacote. Para extrair apenas parte dele, marque arquivos ou pastas e use **Extrair seleção**. Se o nome já existir, o Rustfiles tenta o sufixo `.extracted`. Se ambos estiverem ocupados, a operação para.
- **Arrastar** para uma pasta real, outra aba ou o segundo painel extrai uma cópia. Um item mantém seu nome. Vários itens ficam agrupados em uma nova pasta. O original permanece intacto mesmo com Shift.
- **Compactar em…** aparece ao clicar com o botão direito na seleção em uma pasta real. Escolha a extensão. O novo pacote recebe o nome do primeiro item seguido da extensão. O Rustfiles preserva os originais e recusa sobrescrever o destino. TAR simples e ISO agrupam os arquivos sem reduzir o tamanho.
- **Criar ZIP com senha** protege o conteúdo dos arquivos. Os nomes continuam visíveis. Ao extrair um ZIP protegido, informe a senha na barra de ações.
- **Extrair aqui** no menu do pacote cria uma pasta ao lado dele sem precisar abri-lo. A criação usa progresso por bytes, atualizado por arquivo no RAR. Antes de publicar, o Rustfiles relê o pacote com o leitor do próprio aplicativo.
- **Verificar integridade** lê o conteúdo e confere os tamanhos e as somas disponíveis no formato. Em TAR simples e ISO, a leitura pode deixar de detectar alterações nos dados. A verificação não comprova a origem do pacote.

A extração usa uma pasta temporária no destino e recusa caminhos absolutos, segmentos `..`, nomes de dispositivos, links e arquivos especiais. O limite é de 100 mil entradas e 16 GiB declarados após descompactação, inclusive para extrações parciais. Os leitores podem impor limites menores. Não há edição interna, pausa ou desfazer para essas operações. Extraia os itens antes de abri-los em outros aplicativos.

## O que ainda falta

Os itens abaixo distinguem melhorias de funções existentes, recursos novos e testes pendentes. A [lista detalhada de tarefas e testes](BACKLOG.md) acompanha o desenvolvimento. A [especificação](ESPECIFICACAO.md) registra a visão do projeto.

### Recursos que precisam ser completados

| Área | Próximas melhorias |
| --- | --- |
| Navegação e acessibilidade | Completar a edição de caminhos com cursor e seleção, navegar pela lista com Page Up e Page Down, permitir ocultar e restaurar colunas manualmente e melhorar foco, nomes acessíveis e alto contraste. |
| Abas e sessão | Reunir abas destacadas, recuperar a posição de rolagem e tratar melhor pastas que desapareceram desde a última sessão. |
| Busca, etiquetas e Git | Permitir renomear e filtrar etiquetas, acompanhar mudanças de caminho, adicionar uma coluna Git dedicada e atualizar o estado automaticamente. Ampliar a personalização de atalhos para além da paleta. |
| Operações e recuperação | Detalhar resultados por arquivo nos lotes, ampliar a recuperação após falhas e oferecer mais opções ao fechar uma janela com operações ativas. A restauração pela lixeira já existe. Faltam esvaziamento com confirmação e cobertura de lixeiras de dispositivos removíveis. |
| Integração com o sistema | No Linux, validar o portal com mais programas, implementar filtros de extensão, ampliar o arraste de saída para X11 e oferecer desligamento seguro do dispositivo após desmontar. No Windows, integrar a área de transferência e a lixeira nativas e implementar movimentação segura entre unidades. |
| Pré-visualização | Exibir a prévia em um painel lateral permanente e usar Espaço nos itens de arquivos compactados. O painel **Detalhes** atual mostra propriedades. |

### Recursos planejados

- **Arquivos compactados** — editar pacotes existentes, lidar com múltiplos volumes e ampliar o suporte a senhas para 7Z e RAR.
- **Organização de pastas** — reunir arquivos de várias subpastas em um nível, com prévia de conflitos, registro das origens e opção de desfazer.
- **Conversão de arquivos** — oferecer conversões nos menus de contexto e radial.
- **Rede** — permitir reconexão após quedas e ampliar as operações de escrita em sistemas remotos.

Há também propostas em estudo, sem compromisso de entrega. Entre elas estão alternar a renderização entre GPU e CPU, oferecer complementos opcionais e experimentar uma área de trabalho própria com barra de aplicativos e menu Iniciar.

### Validações pendentes

- **Integridade dos arquivos** — simular disco cheio, perda de permissão, retirada de dispositivos USB e encerramento inesperado em diferentes fases da transferência.
- **Interface e mídia** — testar vários monitores e escalas, sincronização de vídeos longos, saída de áudio real e funcionamento sem os leitores opcionais. Validar a janela e os atalhos em Windows nativo.
- **Desempenho** — medir a grade durante a geração de miniaturas, o uso da GPU e a abertura repetida de abas grandes. A [comparação com o Explorador de Arquivos do Windows](#comparação-visual-com-o-explorador-de-arquivos-do-windows) ainda precisa de medições equivalentes para estabelecer a diferença de velocidade.

## Como baixar e verificar

Na [página de versões](https://github.com/nicholaspuchaf/fastfiles/releases), baixe o pacote do seu sistema e o arquivo `SHA256SUMS.txt` da mesma versão. Verifique o pacote antes de extrair.

No Linux x64, na pasta dos downloads, execute

```bash
sha256sum --check --ignore-missing SHA256SUMS.txt
```

Confira se o resultado indica `OK` para `Rustfiles-Linux-x64.tar.gz`. O binário é compilado no Ubuntu 24.04 e usa as bibliotecas gráficas do sistema.

No Windows x64, execute no PowerShell

```powershell
$arquivo = 'Rustfiles-Windows-x64.zip'
$hash = (Get-FileHash $arquivo -Algorithm SHA256 -ErrorAction Stop).Hash
if ((Get-Content SHA256SUMS.txt -ErrorAction Stop) -notcontains "$hash  $arquivo") {
    throw 'SHA-256 ausente ou diferente. Não extraia o pacote.'
}
'OK'
```

O arquivo `SHA256SUMS.txt` anexado à versão cobre os dois pacotes. O arquivo dentro do ZIP verifica o executável extraído.

## Guia de uso

### Idioma e menu rápido

Em **Configurações → Idioma** escolha **Sistema**, **Português** ou **English**. Em inglês, abra **Settings → Language**. No Windows, o modo automático consulta o idioma da interface do sistema. No Linux, segue a primeira variável de ambiente preenchida entre `LC_ALL`, `LC_MESSAGES` e `LANG`. Localidades como `pt_BR.UTF-8` e `pt_PT` usam português. As demais usam inglês. A troca vale imediatamente nas janelas abertas e fica salva. Caminhos, conteúdo dos arquivos, registros anteriores e mensagens de programas externos preservam o texto original.

Clique com o botão direito ou pressione **Shift+F10**. Com uma seleção, a faixa superior oferece Recortar, Copiar, Renomear e Excluir. Excluir pede confirmação antes de enviar à lixeira. Use ↑ e ↓ para percorrer as linhas e ← e → na faixa superior. Enter executa e Esc fecha. **Mais opções** abre a paleta. Na área vazia, o menu oferece ações da pasta.

### Navegação

Use Ctrl+T e Ctrl+W para gerenciar abas, Ctrl+L para editar o caminho, Ctrl+F para filtrar a lista e F5 para atualizar. Alt+← e Alt+→ percorrem o histórico. Alt+↑ sobe um nível. Cada aba tem filtro, ordenação e visibilidade de ocultos próprios. Navegar para outra pasta limpa o filtro daquela aba. Duplo clique ou Enter abre o item selecionado. Os campos permitem digitar, apagar no fim e colar com Ctrl+V.

### Grade, seleção e prévia

| Ação | Como usar |
| --- | --- |
| Alternar visualização | Ctrl+1 para lista e Ctrl+2 para grade. Cada aba mantém a sua visualização. |
| Selecionar vários itens | Ctrl+clique alterna um item. Shift+clique e Shift+setas selecionam um intervalo. Ctrl+A seleciona os itens visíveis pelo filtro. |
| Limpar seleção | Esc ou clique na área vazia. |
| Ver um arquivo | Selecione um item e pressione Espaço. Use ← e → para trocar de arquivo e Esc ou Espaço para fechar. |
| Copiar por arraste | Solte sobre uma pasta, atalho da lateral, aba ou segmento do caminho dentro do Rustfiles. |
| Mover por arraste | Segure Shift ao soltar. No Linux, entre volumes, o motor copia e verifica antes de retirar a origem. |

### DirectLook

A grade gera miniaturas de PNG, JPEG, WebP, GIF, SVG, vídeos e da primeira página de PDFs em segundo plano. Abra a prévia com Espaço.

| Formato | Controles e limites |
| --- | --- |
| Fotos e SVG | Use a roda ou + e − para aproximar e afastar. Arraste a imagem ampliada. Pressione 0 ou clique na porcentagem para ajustar. Fotos com EXIF podem mostrar câmera, data e exposição. O SVG aceita até 2 MiB e ignora referências a outras imagens. |
| Slides | S inicia ou para a apresentação. A cada quatro segundos a seleção avança para outra imagem na ordem visível. |
| PDF | Use Page Up e Page Down ou os botões de página. O zoom funciona como nas fotos. |
| Vídeo e áudio | Enter inicia ou pausa. Os botões avançam ou recuam 10 segundos e ajustam o volume. A reprodução começa somente sob comando. O vídeo usa até 854 × 480 a 24 quadros por segundo. |
| Texto | Até 8 KiB de UTF-8. Há realce de sintaxe para linguagens reconhecidas pelo Syntect e formatação básica de Markdown, sem carregar recursos externos. |
| Fontes | Uma amostra de letras, números e acentos para TTF e OTF compatíveis com fontdue, até 16 MiB. |

Os leitores externos são opcionais e precisam estar no `PATH`. O Poppler fornece `pdftoppm` e `pdfinfo`. A mídia usa `ffprobe` para duração, `ffmpeg` para vídeo e `ffplay` para som. A falta de um leitor pode limitar a prévia correspondente. No CachyOS os pacotes são `ffmpeg` e `poppler`. A implementação foi testada em Linux. A versão Windows é experimental. A adaptação para macOS continua pendente.

Imagens acima de 16 MiB, dimensões acima de 8192 px por lado, links simbólicos e formatos incompatíveis podem ficar sem prévia. Os limites de memória do decodificador também podem impedir a leitura. O cache em memória guarda até 256 miniaturas e três prévias. No Linux, o Rustfiles acompanha mudanças por `inotify` em ciclos de cerca de 220 ms. No Windows, verifica a data de modificação das pastas. F5 continua disponível para sistemas de arquivos sem notificações.

### Aparência e Liquid Glass

Em **Configurações**, escolha o tema do sistema, claro, escuro, Oceano, Floresta ou Ameixa. Selecione uma das seis cores de destaque ou use **Padrão** para acompanhar o tema. O ícone de camadas alterna o vidro e o de brilhos controla o movimento.

| Efeitos | Resultado |
| --- | --- |
| Desempenho | Superfícies opacas, sem reflexos nem animações. Ao sair deste modo, os controles anteriores voltam a valer. |
| Equilibrado | Padrão inicial. Reflexo estático e transparência que diminui quando a janela perde o foco. |
| Alto | Com o vidro e as animações habilitados, o reflexo acompanha o ponteiro. Um shader WGSL calcula a refração sobre um fundo interno uma vez por processo. A textura é opcional e o desfoque depende do compositor. |

A navegação para dentro e para fora de pastas, a troca entre lista e grade e a reordenação por coluna usam transições de 160 ms. O botão do meio sobre um item ou área vazia abre o **menu radial**. Passe o ponteiro sobre um símbolo para ver a ação e clique para executar. No menu convencional, use → ou Enter para entrar em um submenu e ← ou Esc para retornar.

Para personalizar uma pasta, abra **Ícone da pasta** no menu do botão direito. Escolha Código, Imagens, Música, Vídeo ou Padrão. Os ícones vetoriais ficam em `assets/rustfiles/`. A escolha fica no perfil, associada ao caminho da pasta.

Para criar uma paleta própria, salve `theme.json` ao lado de `preferences.json` e reinicie o Rustfiles. Em **Configurações**, selecione **Meu tema** e restaure **Padrão** em Destaque. Cada cor é um inteiro RGB decimal de 0 a 16777215. Campos ausentes herdam o tema escuro. Um exemplo mínimo é `{"window": 660510, "surface": 1120298, "accent": 7650047}`. Também é possível definir `hover`, `selected`, `border`, `text`, `secondary` e `muted`.

### Organização e atalhos

| Ação | Como usar |
| --- | --- |
| Mostrar ou esconder itens que começam por ponto | Ctrl+H, inclusive durante o filtro local |
| Ordenar | Clique em Nome, Data, Tipo ou Tamanho. Outro clique inverte a direção. Pastas ficam primeiro e arquivo2 vem antes de arquivo10. |
| Ajustar colunas | Arraste a divisória à esquerda de uma coluna. Nome usa o espaço restante. |
| Ampliar ou reduzir ícones | Ctrl+roda do mouse sobre a grade |
| Selecionar por área | Arraste a partir de espaço vazio ou dos 10 px laterais da lista. Ctrl mantém os itens já selecionados. |
| Favoritos | Use + na lateral para fixar a pasta atual ou o menu de uma pasta. A seta sobe um favorito e × remove o atalho. Os caminhos salvos precisam ser UTF-8. |
| Abrir terminal na pasta | F4 ou menu de contexto da área vazia. A variável `TERMINAL` aceita o nome ou caminho do executável, sem argumentos. |
| Criar arquivo vazio | Ctrl+N e Enter para confirmar |
| Duplicar seleção | Ctrl+D cria cópias numeradas na mesma pasta, preservando a extensão |
| Calcular tamanho | Alt+Enter em uma pasta e **Calcular tamanho**. Clique em cancelar ou troque de item para interromper. |

O rodapé soma os arquivos selecionados sem percorrer o conteúdo das pastas. O cálculo manual soma os tamanhos lógicos dos arquivos e ignora links internos. Uma leitura incompleta aparece como parcial. A lateral consulta as montagens do Linux a cada dois segundos. Conecte e monte a unidade para vê-la ali.

### Detalhes e preferências

Use ↑, ↓, Home e End para selecionar uma linha, Alt+Enter para exibir propriedades e Ctrl+Shift+C para copiar o caminho. O botão de painel na barra de ações alterna Detalhes. Em janelas com menos de 1000 px, o painel se sobrepõe à lista. Clique com o botão direito em um item ou na área vazia para abrir o menu. Use as setas, Enter e Esc para percorrê-lo.

No Linux, o aplicativo salva idioma, tema, densidade, última visualização escolhida, efeitos, favoritos, zoom, larguras das colunas, estado da lateral e do painel em `$XDG_CONFIG_HOME/rustfiles/preferences.json` (normalmente `~/.config/rustfiles/preferences.json`). A variável `RUSTFILES_THEME` aceita `dark` ou `light` para iniciar com um tema específico.

### Produtividade

| Recurso | Como usar |
| --- | --- |
| Painéis | F3 abre ou fecha a divisão. Tab alterna o foco. Arraste o divisor e solte arquivos no outro painel. |
| Abas | Arraste para reordenar. Ctrl+Shift+W destaca em nova janela quando há duas ou mais abas. Ctrl+Shift+T reabre uma das 20 últimas abas fechadas. |
| Sessão | Ao sair, a janela principal grava as pastas, o painel ativo e a divisão em `rustfiles/session.json` no diretório de configuração do usuário. Inicie sem caminho para restaurar. |
| Busca | Digite diretamente ou use Ctrl+F. Ctrl+Shift+F alterna subpastas. Combine termos como `relatório ext:pdf,txt tam:>=1MiB data:>=2026-01-01`. A data usa a última modificação local. Cruzar links de diretório durante a busca é desativado. |
| Comandos | Ctrl+Shift+P, texto, setas e Enter. Clique no atalho à direita e pressione Ctrl+Alt e uma tecla livre para personalizar comandos da paleta. Backspace nesse modo restaura o padrão. |
| Renomear | F2 na seleção múltipla ou Ctrl+Shift+R. Revise a prévia, use Ctrl+U para limpar o padrão e Enter para aplicar. Em `{nome}-{n:03}{ext}`, o contador começa em 001 e a extensão já inclui o ponto. Colisões e trocas cíclicas bloqueiam o plano. |
| Etiquetas | Selecione itens e procure “Etiqueta” na paleta. Há três cores persistentes para caminhos UTF-8. |
| Git | Ctrl+G consulta o estado da pasta atual sob demanda. Use em repositórios de confiança. Execute de novo para atualizar. Os símbolos seguem o formato curto do Git, como M, ?? e !!. |
| Editores | Na paleta, procure VS Code, Zed ou editor configurado. O último usa `VISUAL` ou `EDITOR`. O executável precisa estar disponível no `PATH`. |

### Operações no Linux

Selecione um item e use F2 para renomear, Ctrl+C ou Ctrl+X para copiar ou recortar e Ctrl+V para colar em outra pasta do Rustfiles. Ctrl+Shift+N cria uma pasta. Delete pede confirmação para enviar à lixeira. Enter confirma, Esc cancela e Ctrl+U limpa o campo em edição. Até quatro lotes podem trabalhar em paralelo por janela. Acompanhe cada um no painel flutuante, inclusive pausas, retomadas e cancelamentos. O percentual pondera os itens do lote igualmente. Os bytes, a velocidade e o tempo restante são do item atual. A verificação é uma fase separada. O cancelamento é cooperativo e preserva os itens já concluídos. Para fechar a janela, conclua ou cancele os trabalhos.

O motor em Rust cria a cópia em área privada junto ao destino, compara os bytes, sincroniza e publica sem sobrescrever. Entre volumes, a retirada da origem só começa depois da publicação. Em um conflito, use **Ignorar**, **Manter ambos** ou **Substituir**. A última opção está limitada a arquivos comuns distintos e guarda a versão anterior na lixeira. **Aplicar a todos** vale para os conflitos compatíveis do mesmo lote.

- **Ctrl+Z** e **Ctrl+Y** percorrem até 50 lotes por janela. O Rustfiles confere a identidade e os metadados do item ao desfazer. Desfazer uma criação ou cópia move o resultado para a lixeira. Um lote pode ser concluído parcialmente.
- **Lixeira** na lateral permite restaurar itens da lixeira pessoal em `$XDG_DATA_HOME/Trash`. Quando a pasta original não existir, recrie-a antes de restaurar. Lixeiras separadas dos dispositivos removíveis ficam fora dessa visão.
- **Ctrl+J** abre o histórico local dos 100 últimos lotes. Os registros em `$XDG_STATE_HOME/rustfiles/operations` incluem caminhos e erros. As notificações aparecem na janela.
- Após uma queda, abra o Rustfiles e revise o aviso. Uma cópia interrompida com origem inalterada e destino livre pode ser reiniciada. Se houver um original reservado, confira o destino publicado e o conteúdo reservado antes de restaurá-lo, pois uma retirada interrompida pode ter removido parte da árvore. Dispensar remove o registro e preserva os arquivos temporários. Os demais itens do lote precisam ser conferidos manualmente.

### Área de transferência no Linux

No Wayland, instale o pacote `wl-clipboard` para trocar arquivos locais com outros gerenciadores. O Rustfiles publica cópias em `text/uri-list` e lê também listas GNOME. Só aceita mover com Ctrl+V se o recorte foi iniciado nesta instância. Para trazer arquivos de outro aplicativo use Copiar. Quando a publicação falha ou fora do Wayland, o Rustfiles conserva a transferência internamente. Ctrl+Shift+C copia caminhos como texto.

## Desenvolvimento

### Compilar no Linux

Consulte o [guia de instalação do GPUI](https://gpui.rs/docs/installation/) para as dependências do Linux. A primeira compilação requer acesso ao crates.io.

```sh
cargo check
cargo run --release
```

Para abrir uma pasta específica, use `cargo run --release -- /tmp`.

### Compilar para Windows x64

Na compilação cruzada pelo script abaixo, o pacote de teste fica em `target/Rustfiles-Windows-x64.zip`. Veja [instruções e limitações](docs/WINDOWS.md).

No Windows com Rust MSVC x64, Visual Studio Build Tools para C++ e Windows SDK com `fxc.exe`, use `cargo build --locked --release`. Para executar os testes específicos, use `cargo test --locked --release --test windows`.

No Linux, `bash tools/windows-release.sh` usa o alvo `x86_64-pc-windows-gnu`, MinGW-w64 e Python 3. O GPUI exige 16 programas gráficos (`.cso`) compilados com `fxc.exe` para a mesma versão de `gpui_renderer_d3d11`. Configure `GPUI_SHADERS_DIR` ou coloque os arquivos em `target/wintools/shaders`. A pasta `target` é local e pode ser removida por `cargo clean`.

### Como acompanhar o código

1. Em `src/navigation.rs`, cada `Tab` guarda caminho, histórico e uma listagem (`Listing`).
2. Em `src/listing.rs`, `load` envia o pedido a uma fila com duas tarefas de leitura em segundo plano. Cada leitura recebe um canal próprio. Trocar de pasta descarta o canal anterior. `poll` recolhe os lotes e depois a lista ordenada.
3. Em `src/main.rs`, `Explorer::dispatch` recebe ações dos botões e atalhos. `Page` associa cada aba à sua seleção e rolagem.
4. Em `src/ui.rs`, `Render` monta a interface e `uniform_list` solicita as linhas visíveis. `src/ui/files.rs` distribui os itens nas linhas e `src/ui/media.rs` decodifica imagens e texto.
5. `src/selection.rs` controla intervalos e foco. `src/drag.rs` captura as origens quando o gesto começa e encaminha a transferência para `src/commands.rs`, que também atende aos atalhos.
6. `src/order.rs` ordena e filtra os índices. `src/watch.rs` reúne eventos e troca os dados das abas afetadas quando a nova leitura termina. `src/volumes.rs` descobre montagens e `src/folder_size.rs` calcula tamanhos sob demanda.
7. `src/ui/gestures.rs` trata zoom, redimensionamento e retângulo de seleção. `src/ui/shortcuts.rs` monta favoritos e volumes.

Rode `cargo test -- --include-ignored` para incluir o teste que cria e remove 50 mil arquivos temporários.

A fila e os comandos de operação ficam em `src/transfers.rs`. O núcleo em `src/transfer/` coordena o diário, a lixeira, os conflitos e as ações inversas. O motor em `src/operations/` executa as operações de leitura e escrita. A interface usa `src/ui/activity.rs` e `src/ui/productivity.rs`. Para conferir as capturas, acrescente `--transfers`, `--split PASTA` ou `--palette` ao comando de captura de tela. A captura de transferências usa números ilustrativos.

### Testes automatizados e desempenho

No Linux, execute na raiz do projeto. O primeiro comando funciona sem sessão gráfica. O segundo acrescenta uma janela real que rola uma lista, digita no filtro, mede o repouso e fecha sozinha. Não interaja com a janela durante a medição.

```sh
bash tools/check.sh
bash tools/check.sh --ui
```

O script roda formatação, Clippy, testes Rust com GPUI, testes Python dos cálculos e a medição de desempenho com a versão otimizada. O teste cria pastas temporárias com 0, 100, 10 mil, 50 mil e 100 mil arquivos e as remove ao terminar. Defina `TMPDIR` para escolher um disco. O relatório JSON com as amostras brutas fica em `target/performance/`. Para medir isoladamente e verificar regressões contra uma referência local, use os comandos abaixo.

```sh
python3 tools/performance.py --ui --output target/performance/base-local.json
python3 tools/performance.py --ui --baseline target/performance/base-local.json
```

Para medir os efeitos, acrescente `--quality fast`, `--quality balanced` ou `--quality high` a `python3 tools/performance.py --ui`. O campo `ui.shader_ready` registra se a textura de refração ficou pronta até o fim da rolagem e filtragem. A comparação exige a mesma qualidade, ambiente e dimensões da janela. Os relatórios existentes são preservados. Por padrão, o comando retorna erro em regressões acima de 25%, respeitando uma margem mínima de 1 ms ou 1 MiB e de 0,25 ponto percentual de CPU. Os máximos isolados são informativos. Ajuste a fração com `--tolerance 0.15` ou use `--strict` para também falhar por metas absolutas. Esses limites são propostas iniciais.

Na janela, os tempos são medidos desde a entrada em `main` até o primeiro quadro informado pelo GPUI e até o primeiro quadro com itens disponíveis. A rolagem usa 120 deslocamentos em 10 mil arquivos. Os 24 eventos de filtro alternam o dígito 7 e Backspace. O relatório separa o tempo do manipulador de teclado do intervalo até o próximo quadro, que inclui a cadência do compositor. A CPU em repouso é medida por três segundos, em percentual de um núcleo. A memória é o RSS do processo. [Amostras da primeira rodada em Wayland](docs/performance/etapas-1-5.json).

### Medir a leitura de uma pasta

O rodapé mede da solicitação até a interface receber o primeiro lote e a lista ordenada. A consulta ocorre a cada 10 ms durante o carregamento. O tempo de apresentação dos pixels fica fora dessa medida.

Para isolar leitura, metadados e ordenação, crie uma pasta nova de 50 mil arquivos vazios e execute a medição de desempenho com a versão otimizada. É possível usar uma pasta existente diretamente no segundo comando. A rodada zero aquece o cache. O terminal mostra a mediana das 11 seguintes e o CSV guarda todas as rodadas.

```sh
python3 tools/compare.py --prepare /tmp/amostra-rustfiles
target/release/rustfiles --bench /tmp/amostra-rustfiles > leituras.csv
```

### Comparação visual com o Explorador de Arquivos do Windows

1. No mesmo computador, use o mesmo disco e uma pasta de teste equivalente em cada sistema. No Windows, execute `py tools/compare.py --prepare C:\amostra-rustfiles`. Para comparar armazenamento real, escolha no Linux um caminho em disco. O `/tmp` pode ficar em RAM.
2. Use a mesma resolução, exibição em detalhes, colunas e ordem por nome. Desative miniaturas e prévias. Abra os dois aplicativos antes de medir e aqueça a pasta uma vez em cada sistema.
3. Grave a tela com a mesma taxa de quadros. A partir da pasta pai, meça do acionamento da pasta até o primeiro quadro com a lista ordenada e a contagem final correta. Converta quadros em milissegundos multiplicando por 1000 e dividindo pela taxa de quadros. Repita 11 vezes.
4. Crie um CSV com cabeçalho `rustfiles_ms,explorer_ms` e uma linha por par, com tempos em milissegundos e ponto decimal. Execute `python3 tools/compare.py --compare visual.csv`. A razão é mediana do Explorer dividida pela mediana do Rustfiles. Acima de 1, o Rustfiles levou menos tempo. O resultado inclui diferenças de sistema operacional, cache e sistema de arquivos. Use os tempos visuais dos dois aplicativos para essa comparação.

### Captura da interface

```sh
cargo run --release --features screenshot -- --screenshot 1280x720 .
```

O GPUI renderiza a pasta indicada em uma janela virtual com escala 1:1. O padrão é 1280x720 e a pasta atual. Cada execução substitui o PNG correspondente em `.preview/rustfiles-1280x720.png`. A captura usa a GPU e as fontes locais, sem incluir a área de trabalho ou as decorações do compositor. A pasta `.preview` é ignorada pelo Git.

As capturas usam preferências padrão para facilitar comparações. Após a pasta, use `--select NOME`, `--details` e/ou `--menu` para preparar um cenário.

```sh
cargo run --release --features screenshot -- --screenshot 1440x640 . --select README.md --details
```

Para conferir a grade e o painel de prévia, use os comandos abaixo. Repita `--select` com nomes diferentes para capturar uma seleção múltipla. Use `--opaque` para desativar o efeito de vidro na captura.

```sh
cargo run --release --features screenshot -- --screenshot 1080x620 visual_guide --grid --select rustyfiles.png --select docs
cargo run --release --features screenshot -- --screenshot 760x480 visual_guide --grid --select rustyfiles.png --preview
cargo test --release --features screenshot -- --include-ignored
```

Com a opção `screenshot`, os testes do GPUI simulam cliques, atalhos e arraste de dois arquivos em pastas temporárias. Eles verificam separadamente a cópia padrão e a movimentação com Shift.

### Publicar uma versão

O [fluxo de publicação](.github/workflows/release.yml) só começa ao publicar uma versão ou pré-versão no GitHub. Salvar um rascunho, enviar commits ou tags e abrir uma solicitação de alteração não disparam a compilação. A versão marcada pela etiqueta do Git deve conter o fluxo de publicação, a ação local, o código e o `Cargo.lock` correspondentes.

O GitHub Actions executa os testes em Linux e Windows. Após a aprovação das duas suítes, gera os pacotes em paralelo e anexa os dois arquivos e os hashes à versão publicada. Acompanhe o fluxo em Actions. Apenas a etapa de publicação recebe permissão de escrita. Reexecutar o fluxo substitui os anexos de mesmo nome.
