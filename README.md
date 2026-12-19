# Rustfiles

Explorador de arquivos em Rust com GPUI. O aplicativo usa gpui_platform com Wayland, X11 e font-kit. No Sway, execute em um terminal da sessão gráfica. A abertura de arquivos usa xdg-open.

## Compilar

Consulte o [guia de instalação do GPUI](https://gpui.rs/docs/installation/) para as dependências do Linux. O primeiro build requer acesso ao crates.io.

```sh
cargo check
cargo run --release
```

Para abrir uma pasta específica, use `cargo run --release -- /tmp`.

## Idioma e menu rápido

Em **Configurações → Idioma** escolha **Sistema**, **Português** ou **English**. Em inglês, abra **Settings → Language**. O padrão segue a primeira variável de ambiente preenchida entre `LC_ALL`, `LC_MESSAGES` e `LANG`. Localidades como `pt_BR.UTF-8` e `pt_PT` usam português. As demais usam inglês. A troca vale imediatamente nas janelas abertas e fica salva. Caminhos, conteúdo dos arquivos, registros anteriores e mensagens de programas externos preservam o texto original.

Clique com o botão direito ou pressione **Shift+F10**. Com uma seleção, a faixa superior oferece Recortar, Copiar, Renomear e Excluir. Excluir pede confirmação antes de enviar à lixeira. Use ↑ e ↓ para percorrer as linhas e ← e → na faixa superior. Enter executa e Esc fecha. **Mais opções** abre a paleta. Na área vazia, o menu oferece ações da pasta.

## Navegação

Use Ctrl+T e Ctrl+W para gerenciar abas, Ctrl+L para editar o caminho, Ctrl+F para filtrar a lista e F5 para atualizar. Alt+← e Alt+→ percorrem o histórico. Alt+↑ sobe um nível. Cada aba tem filtro, ordenação e visibilidade de ocultos próprios. Navegar para outra pasta limpa o filtro daquela aba. Duplo clique ou Enter abre o item selecionado. Os campos permitem digitar, apagar no fim e colar com Ctrl+V.

## Grade, seleção e prévia

| Ação | Como usar |
| --- | --- |
| Alternar visualização | Ctrl+1 para lista e Ctrl+2 para grade. Cada aba mantém a sua visualização. |
| Selecionar vários itens | Ctrl+clique alterna um item. Shift+clique e Shift+setas selecionam um intervalo. Ctrl+A seleciona os itens visíveis pelo filtro. |
| Limpar seleção | Esc ou clique na área vazia. |
| Ver um arquivo | Selecione um item e pressione Espaço. Use ← e → para trocar de arquivo e Esc ou Espaço para fechar. |
| Copiar por arraste | Solte sobre uma pasta, atalho da lateral, aba ou segmento do caminho dentro do Rustfiles. |
| Mover por arraste | Segure Shift ao soltar. Entre volumes, o motor copia e verifica antes de retirar a origem. |

A grade carrega miniaturas de PNG, JPEG, WebP e GIF em segundo plano. A prévia mostra imagens estáticas ou os primeiros 8 KiB de texto UTF-8, incluindo código. Imagens acima de 16 MiB, dimensões acima de 8192 px por lado, links simbólicos e formatos incompatíveis podem ficar sem prévia. Os limites de memória do decodificador também podem impedir a leitura. O cache em memória guarda até 256 miniaturas e três prévias. O Rustfiles acompanha mudanças por inotify em ciclos de cerca de 220 ms. F5 continua disponível para sistemas de arquivos sem notificações.

Em Configurações, o ícone de camadas alterna Liquid Glass e o de brilhos alterna as animações. O efeito combina reflexos vetoriais, gradientes e transparência. O desfoque depende do compositor. O modo opaco desativa os reflexos e a transparência.

## Organização e atalhos

| Ação | Como usar |
| --- | --- |
| Mostrar ou esconder itens que começam por ponto | Ctrl+H, inclusive durante o filtro local |
| Ordenar | Clique em Nome, Data, Tipo ou Tamanho. Outro clique inverte a direção. Pastas ficam primeiro e arquivo2 vem antes de arquivo10. |
| Ajustar colunas | Arraste a divisória à esquerda de uma coluna. Nome usa o espaço restante. |
| Ampliar ou reduzir ícones | Ctrl+roda do mouse sobre a grade |
| Selecionar por área | Arraste a partir de espaço vazio ou dos 10 px laterais da lista. Ctrl mantém os itens já selecionados. |
| Favoritos | Use + na lateral para fixar a pasta atual ou o menu de uma pasta. A seta sobe um favorito e × remove o atalho. Os caminhos salvos precisam ser UTF-8. |
| Abrir terminal na pasta | F4 ou menu de contexto da área vazia. A variável TERMINAL aceita o nome ou caminho do executável, sem argumentos. |
| Criar arquivo vazio | Ctrl+N e Enter para confirmar |
| Duplicar seleção | Ctrl+D cria cópias numeradas na mesma pasta, preservando a extensão |
| Calcular tamanho | Alt+Enter em uma pasta e **Calcular tamanho**. Clique em cancelar ou troque de item para interromper. |

O rodapé soma os arquivos selecionados sem percorrer o conteúdo das pastas. O cálculo manual soma os tamanhos lógicos dos arquivos e ignora links internos. Uma leitura incompleta aparece como parcial. A lateral consulta as montagens do Linux a cada dois segundos. Conecte e monte a unidade para vê-la ali.

## Como acompanhar o código

1. Em `src/navigation.rs`, cada Tab guarda caminho, histórico e uma Listing.
2. Em `src/listing.rs`, load envia o pedido a uma fila com dois trabalhadores. Cada leitura recebe um canal próprio. Trocar de pasta descarta o canal anterior. poll recolhe os lotes e depois a lista ordenada.
3. Em `src/main.rs`, Explorer::dispatch recebe ações dos botões e atalhos. Page associa cada aba à sua seleção e rolagem.
4. Em `src/ui.rs`, Render monta a interface e uniform_list solicita as linhas visíveis. `src/ui/files.rs` distribui os itens nas linhas e `src/ui/media.rs` decodifica imagens e texto.
5. `src/selection.rs` controla intervalos e foco. `src/drag.rs` captura as origens quando o gesto começa e encaminha a transferência para `src/commands.rs`, que também atende aos atalhos.
6. `src/order.rs` ordena e filtra os índices. `src/watch.rs` reúne eventos e troca os dados das abas afetadas quando a nova leitura termina. `src/volumes.rs` descobre montagens e `src/folder_size.rs` calcula tamanhos sob demanda.
7. `src/ui/gestures.rs` trata zoom, redimensionamento e retângulo de seleção. `src/ui/shortcuts.rs` monta favoritos e volumes.

Rode `cargo test -- --include-ignored` para incluir o teste que cria e remove 50 mil arquivos temporários.

## Operações no Linux

Selecione um item e use F2 para renomear, Ctrl+C ou Ctrl+X para copiar ou recortar e Ctrl+V para colar em outra pasta do Rustfiles. Ctrl+Shift+N cria uma pasta. Delete pede confirmação para enviar à lixeira. Enter confirma, Esc cancela e Ctrl+U limpa o campo em edição. Até quatro lotes podem trabalhar em paralelo por janela. Acompanhe cada um no painel flutuante, inclusive pausas, retomadas e cancelamentos. O percentual pondera os itens do lote igualmente. Os bytes, a velocidade e o tempo restante são do item atual. A verificação é uma fase separada. O cancelamento é cooperativo e preserva os itens já concluídos. Para fechar a janela, conclua ou cancele os trabalhos.

O motor em Rust cria a cópia em área privada junto ao destino, compara os bytes, sincroniza e publica sem sobrescrever. Entre volumes, a retirada da origem só começa depois da publicação. Em um conflito, use **Ignorar**, **Manter ambos** ou **Substituir**. A última opção está limitada a arquivos comuns distintos e guarda a versão anterior na lixeira. **Aplicar a todos** vale para os conflitos compatíveis do mesmo lote.

- **Ctrl+Z** e **Ctrl+Y** percorrem até 50 lotes por janela. O Rustfiles confere a identidade e os metadados do item ao desfazer. Desfazer uma criação ou cópia move o resultado para a lixeira. Um lote pode ser concluído parcialmente.
- **Lixeira** na lateral permite restaurar itens da lixeira pessoal em `$XDG_DATA_HOME/Trash`. Quando a pasta original não existir, recrie-a antes de restaurar. Lixeiras separadas dos dispositivos removíveis ficam fora dessa visão.
- **Ctrl+J** abre o histórico local dos 100 últimos lotes. Os registros em `$XDG_STATE_HOME/rustfiles/operations` incluem caminhos e erros. As notificações aparecem na janela.
- Após uma queda, abra o Rustfiles e revise o aviso. Uma cópia interrompida com origem inalterada e destino livre pode ser reiniciada. Se houver um original reservado, confira o destino publicado e o conteúdo reservado antes de restaurá-lo, pois uma retirada interrompida pode ter removido parte da árvore. Dispensar remove o registro e preserva os arquivos temporários. Os demais itens do lote precisam ser conferidos manualmente.

## Produtividade

| Recurso | Como usar |
| --- | --- |
| Painéis | F3 abre ou fecha a divisão. Tab alterna o foco. Arraste o divisor e solte arquivos no outro painel. |
| Abas | Arraste para reordenar. Ctrl+Shift+W destaca em nova janela quando há duas ou mais abas. Ctrl+Shift+T reabre uma das 20 últimas abas fechadas. |
| Sessão | Ao sair, a janela principal grava as pastas, o painel ativo e a divisão em `rustfiles/session.json` no diretório de configuração do usuário. Inicie sem caminho para restaurar. |
| Busca | Digite diretamente ou use Ctrl+F. Ctrl+Shift+F alterna subpastas. Combine termos como `relatório ext:pdf,txt tam:>=1MiB data:>=2026-01-01`. A data usa a última modificação local. Cruzar links de diretório durante a busca é desativado. |
| Comandos | Ctrl+Shift+P, texto, setas e Enter. Clique no atalho à direita e pressione Ctrl+Alt e uma tecla livre para personalizar comandos da paleta. Backspace nesse modo restaura o padrão. |
| Renomear | F2 na seleção múltipla ou Ctrl+Shift+R. Revise a prévia, use Ctrl+U para limpar o padrão e Enter para aplicar. Em `{nome}-{n:03}{ext}`, o contador começa em 001 e a extensão já inclui o ponto. Colisões e trocas cíclicas bloqueiam o plano. |
| Etiquetas | Selecione itens e procure “Etiqueta” na paleta. Há três cores persistentes para caminhos UTF-8. |
| Git | Ctrl+G consulta o status da pasta atual sob demanda. Use em repositórios de confiança. Execute de novo para atualizar. Os símbolos seguem o formato curto do Git, como M, ?? e !!. |
| Editores | Na paleta, procure VS Code, Zed ou editor configurado. O último usa VISUAL ou EDITOR. O executável precisa estar disponível no PATH. |

O código da fila e dos comandos de operação fica em `src/transfers.rs`. O núcleo em `src/transfer/` coordena o diário, a lixeira, os conflitos e as ações inversas. O motor em `src/operations/` executa o I/O. A interface usa `src/ui/activity.rs` e `src/ui/productivity.rs`. Para conferir as capturas, acrescente `--transfers`, `--split PASTA` ou `--palette` ao comando de screenshot. A captura de transferências usa números ilustrativos.

No Wayland, instale o pacote `wl-clipboard` para trocar arquivos locais com outros gerenciadores. O Rustfiles publica cópias em `text/uri-list` e lê também listas GNOME. Só aceita mover com Ctrl+V se o recorte foi iniciado nesta instância. Para trazer arquivos de outro aplicativo use Copiar. Quando a publicação falha ou fora do Wayland, o Rustfiles conserva a transferência internamente. Ctrl+Shift+C copia caminhos como texto.

## Testes automatizados e desempenho

Execute na raiz do projeto. O primeiro comando funciona sem sessão gráfica. O segundo acrescenta uma janela real que rola uma lista, digita no filtro, mede o repouso e fecha sozinha. Não interaja com a janela durante a medição.

```sh
bash tools/check.sh
bash tools/check.sh --ui
```

O script roda formatação, Clippy, testes Rust com GPUI, testes Python dos cálculos e o benchmark em release. O benchmark cria pastas temporárias com 0, 100, 10 mil, 50 mil e 100 mil arquivos e as remove ao terminar. Defina `TMPDIR` para escolher um disco. O relatório JSON com as amostras brutas fica em `target/performance/`. Para medir isoladamente e verificar regressões contra uma referência local, use os comandos abaixo.

```sh
python3 tools/performance.py --ui --output target/performance/base-local.json
python3 tools/performance.py --ui --baseline target/performance/base-local.json
```

A comparação exige o mesmo modo, ambiente e dimensões da janela. Os relatórios existentes são preservados. Por padrão, o comando retorna erro em regressões acima de 25%, respeitando uma margem mínima de 1 ms ou 1 MiB e de 0,25 ponto percentual de CPU. Os máximos isolados são informativos. Ajuste a fração com `--tolerance 0.15` ou use `--strict` para também falhar por metas absolutas. Esses limites são propostas iniciais.

Na janela, os tempos são medidos desde a entrada em main até o primeiro callback de quadro do GPUI e até o primeiro callback com itens disponíveis. A rolagem usa 120 deslocamentos em 10 mil arquivos. Os 24 eventos de filtro alternam o dígito 7 e Backspace. O relatório separa o tempo do manipulador de teclado do intervalo até o próximo quadro, que inclui a cadência do compositor. A CPU em repouso é medida por três segundos, em percentual de um núcleo. A memória é o RSS do processo. [Amostras da primeira rodada em Wayland](docs/performance/etapas-1-5.json).

## Medir desempenho

O rodapé mede da solicitação até a interface receber o primeiro lote e a lista ordenada. A consulta ocorre a cada 10 ms durante o carregamento. O tempo de apresentação dos pixels fica fora dessa medida.

Para isolar leitura, metadados e ordenação, crie uma pasta nova de 50 mil arquivos vazios e execute o benchmark em release. É possível usar uma pasta existente diretamente no segundo comando. A rodada zero aquece o cache. O terminal mostra a mediana das 11 seguintes e o CSV guarda todas as rodadas.

```sh
python3 tools/compare.py --prepare /tmp/amostra-rustfiles
target/release/rustfiles --bench /tmp/amostra-rustfiles > leituras.csv
```

### Comparação visual com o Windows Explorer

1. No mesmo computador, use o mesmo disco e uma pasta de teste equivalente em cada sistema. No Windows, execute `py tools/compare.py --prepare C:\amostra-rustfiles`. Para comparar armazenamento real, escolha no Linux um caminho em disco. O /tmp pode ficar em RAM.
2. Use a mesma resolução, exibição em detalhes, colunas e ordem por nome. Desative miniaturas e prévias. Abra os dois aplicativos antes de medir e aqueça a pasta uma vez em cada sistema.
3. Grave a tela com a mesma taxa de quadros. A partir da pasta pai, meça do acionamento da pasta até o primeiro quadro com a lista ordenada e a contagem final correta. Converta quadros em milissegundos multiplicando por 1000 e dividindo pela taxa de quadros. Repita 11 vezes.
4. Crie um CSV com cabeçalho `rustfiles_ms,explorer_ms` e uma linha por par, com tempos em milissegundos e ponto decimal. Execute `python3 tools/compare.py --compare visual.csv`. A razão é mediana do Explorer dividida pela mediana do Rustfiles. Acima de 1, o Rustfiles levou menos tempo. O resultado inclui diferenças de sistema operacional, cache e sistema de arquivos. Use os tempos visuais dos dois aplicativos para essa comparação.

## Captura da interface

```sh
cargo run --release --features screenshot -- --screenshot 1280x720 .
```

O GPUI renderiza a pasta indicada em uma janela virtual com escala 1:1. O padrão é 1280x720 e a pasta atual. Cada execução substitui o PNG correspondente em `.preview/rustfiles-1280x720.png`. A captura usa a GPU e as fontes locais, sem incluir o desktop ou as decorações do compositor. A pasta .preview é ignorada pelo Git.

## Detalhes e preferências

Use ↑, ↓, Home e End para selecionar uma linha, Alt+Enter para exibir propriedades e Ctrl+Shift+C para copiar o caminho. O botão de painel na barra de ações alterna Detalhes. Em janelas com menos de 1000 px, o painel se sobrepõe à lista. Clique com o botão direito em um item ou na área vazia para abrir o menu. Use as setas, Enter e Esc para percorrê-lo.

O aplicativo salva idioma, tema, densidade, última visualização escolhida, efeitos, favoritos, zoom, larguras das colunas, estado da lateral e do painel em `$XDG_CONFIG_HOME/rustfiles/preferences.json` (normalmente `~/.config/rustfiles/preferences.json`). A variável `RUSTFILES_THEME` aceita `dark` ou `light` para iniciar com um tema específico.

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
