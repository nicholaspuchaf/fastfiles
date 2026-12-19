# Rustfiles

Explorador de arquivos em Rust com GPUI. O aplicativo usa gpui_platform com Wayland, X11 e font-kit. No Sway, execute em um terminal da sessão gráfica. A abertura de arquivos usa xdg-open.

## Compilar

Consulte o [guia de instalação do GPUI](https://gpui.rs/docs/installation/) para as dependências do Linux. O primeiro build requer acesso ao crates.io.

```sh
cargo check
cargo run --release
```

Para abrir uma pasta específica, use `cargo run --release -- /tmp`.

## Navegação

Use Ctrl+T e Ctrl+W para gerenciar abas, Ctrl+L para editar o caminho, Ctrl+F para filtrar a lista e F5 para atualizar. Alt+← e Alt+→ percorrem o histórico. Alt+↑ sobe um nível. O filtro é compartilhado pelas abas. Duplo clique ou Enter abre o item selecionado. Os campos permitem digitar, apagar no fim e colar com Ctrl+V.

## Como acompanhar o código

1. Em `src/navigation.rs`, cada Tab guarda caminho, histórico e uma Listing.
2. Em `src/listing.rs`, load envia o pedido a uma fila com dois trabalhadores. Cada leitura recebe um canal próprio. Trocar de pasta descarta o canal anterior. poll recolhe os lotes e depois a lista ordenada.
3. Em `src/main.rs`, Explorer::dispatch recebe ações dos botões e atalhos. Page associa cada aba à sua seleção e rolagem.
4. Em `src/ui.rs`, Render monta a interface e uniform_list solicita as linhas visíveis.

Rode `cargo test -- --include-ignored` para incluir o teste que cria e remove 50 mil arquivos temporários.

## Operações no Linux

Selecione um item e use F2 para renomear, Ctrl+C ou Ctrl+X para copiar ou recortar e Ctrl+V para colar em outra pasta do Rustfiles. Ctrl+Shift+N cria uma pasta. Delete pede confirmação para enviar à lixeira. Enter confirma, Esc cancela e Ctrl+U limpa o campo em edição. As operações usam GNU cp, gio e xdg-open. Conflitos de nome interrompem a operação. A movimentação está limitada ao mesmo sistema de arquivos.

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

O aplicativo salva tema, densidade, estado da lateral e do painel em `$XDG_CONFIG_HOME/rustfiles/preferences.json` (normalmente `~/.config/rustfiles/preferences.json`). A variável `RUSTFILES_THEME` aceita `dark` ou `light` para iniciar com um tema específico.

As capturas usam preferências padrão para facilitar comparações. Após a pasta, use `--select NOME`, `--details` e/ou `--menu` para preparar um cenário.

```sh
cargo run --release --features screenshot -- --screenshot 1440x640 . --select README.md --details
```
