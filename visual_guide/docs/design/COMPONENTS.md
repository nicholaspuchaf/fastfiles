# Componentes
## Title bar / tabs
panel-left toggle sidebar; folder ícone da aba; x fecha aba; plus nova aba; minus minimizar; square maximizar; copy restore; x fecha janela. Abas 180–220 px, mínimo 96, overflow rolável/menu. Cada aba guarda histórico, seleção, scroll, sort e view. Drag reorder, middle click fecha, mover entre janelas opcional. Menu: New tab Ctrl+T, Duplicate, Pin, Move to new window, Reopen Ctrl+Shift+T, Close Ctrl+W, Close others, Close to right.
## Navegação
arrow-left Alt+Left, arrow-right Alt+Right, arrow-up Alt+Up, refresh-cw F5, house Home, search Ctrl+F, panel-right detalhes. Desabilitar histórico inexistente; botão direito mostra histórico. Breadcrumb: cada segmento navega; chevron abre subdiretórios daquele nível; Ctrl+L/Alt+D edita caminho, autocomplete, caminhos absolutos/relativos, Enter confirma, Esc cancela, copiar caminho, drag/drop sobre segmento, colapsar intermediários. Pesquisa 220–300 px, placeholder Search <folder>, limpar, loading, cancelar, recentes, filtros tipo/data/tamanho/escopo, assíncrona.
## Sidebar
Home recentes/favoritos/discos; Recent; Pinned (Projects, Photos, Documents, Downloads, Music); Devices discos/volumes; Network; Recycle Bin; Settings ancorado. Largura 224, min expandida 160, max 360, recolhida 48; item 32, ícone 18, padding 8, gap 2, indentação 16. Splitter arrastável, persistir largura. Atalhos reordenáveis; árvore opcional lazy-load, chevron expande, nome navega. Estados dark normal transparente/#C8CAD0, hover #25272B/#F1F2F4, selected #35373D/#FFFFFF, pressed #404248/#FFFFFF, disabled transparente/#62646A. Seleção com borda fina.
## Toolbar
New circle-plus dropdown; Cut scissors Ctrl+X; Copy copy Ctrl+C; Paste clipboard-paste Ctrl+V; Rename text-cursor-input F2; Share share-2; Delete trash-2; Permissions key-round (proposta, ícone original incerto); More ellipsis; Filter list-filter; Sort arrow-down-up; View layout-grid; Details panel-right. Separadores entre grupos. Manter posições; desabilitar ações inválidas. Sem seleção cut/copy/rename/delete desabilitados; clipboard vazio paste desabilitado; somente leitura bloqueia escrita; seleção múltipla habilita operações em lote; arquivo compactado habilita Extract; operação ativa mostra progresso/cancelamento.
### New
Folder Ctrl+Shift+N, file, TXT, Markdown, JSON, Rust, shortcut/symlink; templates configuráveis Python, Dockerfile, Terraform etc. Selecionar novo item e iniciar rename.
### Sort
Name, Date modified, Date created, Type, Size; Ascending/Descending; Folders first; Group by. Ordenação natural file2 antes de file10.
### View
Extra large, Large, Medium, Small icons, List, Details, Tiles, Content; Show submenu: hidden files, extensions, selection checkboxes, details, preview, protected system files quando aplicável.
### More
Select all Ctrl+A, Select none, Invert selection; Compress, Extract, Open in terminal, Copy path Ctrl+Shift+C, Properties Alt+Enter, Folder options.
## Área de arquivos
Details padrão: linha 30 (compact 24, confortável 38), ícone 16–18, padding horizontal 12, gap 8. Name mínimo 140; Date modified 160; Type 140; Size 100. Nome prioritário, metadados secundários, Size alinhado à direita com números tabulares. Colunas redimensionáveis, double-click autofit, reorder drag, header click sort com chevron. Menu header: extension, created, owner, permissions, dimensions, duration, full path, attributes. Calculate size sob demanda, loading, resultado, cancelamento, cache invalidado por alterações; não seguir symlinks indiscriminadamente.
Views: List compacta; Grid responsivo; Large icons thumbnails; Tiles ícone grande à esquerda e metadados à direita; Content linhas altas com preview; persistir por diretório.
## Menus contextuais
Arquivo: linha rápida Cut/Copy/Rename/Share/Delete; Open Enter; Open with submenu; Add to favorites; Compress to submenu; Copy as path Ctrl+Shift+C; Properties Alt+Enter. Diretório acrescenta Open in new tab/window, Pin, Calculate size, terminal, editor, copy path, properties. Área vazia: View, Sort by, Group by, Refresh F5, Paste, New, terminal, editor, properties. Menu min 220, item 30–34, padding 4–6, radius 10–12. Submenu direita ou esquerda se não couber; ajustar verticalmente; hover delay 150–200 ms, tolerância diagonal, teclado, clique fora fecha.
## Details / Preview
Painel opcional 300 px, min 240, max 480, splitter, fechar. Preview e Details: nome, tipo, tamanho, localização, criação, modificação, extensão, permissões, Open, More properties. Preview imagens, texto, código, Markdown, PDF, áudio/vídeo conforme suporte; fallback metadados. Quick Look Space opcional.
## Status
Contagem itens, seleção, tamanho conhecido, progresso, atalhos List/Grid, espaço livre opcional.
## Settings
Theme Light/Dark/System, accent, Liquid Glass toggle, transparência, blur/refração, animations, density, hidden files, tamanho fonte, icon theme, radius, thumbnails, datas, comportamento de abertura. Persistir preferências. Preview imediato. Densidades de linha seguem tabela (24/30/38).
