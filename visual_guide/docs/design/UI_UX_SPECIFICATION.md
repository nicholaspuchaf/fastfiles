# Especificação UI/UX — Rustyfiles
## Visão e referência
Explorador desktop em Rust, familiar como Windows 11 Explorer, minimalista como Linear, com materiais inspirados em Apple Liquid Glass e Finder; Files App também é referência. Priorizar densidade, velocidade e legibilidade. A imagem reference.png é a fonte visual primária. Ela mostra uma janela escura, reflexos suaves atravessando superfícies, aba Projects, controles de janela, navegação Home > R: > Projects, sidebar Home/Pinned/Projects/Photos/Documents/Downloads/Music/Recycle Bin e Settings no rodapé. Toolbar New, recortar, copiar, colar, renomear (interpretação), compartilhar, excluir, chave (função incerta), reticências, filtro, ordenação, visualização e painel. Tabela Name, Date modified, Type, Size; rodapé 10 items. Não é possível identificar fonte, shader ou função exata de todos os ícones pela captura. Os valores abaixo são propostas, não medições da imagem.

## Layout
Sete regiões: title bar e tabs (40 px), navegação (48), sidebar (224 de largura), toolbar (44), cabeçalho (32), conteúdo flexível e status (28). Todas as dimensões são pixels lógicos. Sidebar e conteúdo rolam independentemente. Settings ancorado no rodapé. Controles de janela nativos, drag em espaço vazio, duplo clique maximiza/restaura, resize nas bordas, Snap Layout quando viável.

## Conteúdo da referência para fixtures
|Name|Date modified|Type|Size|
|---|---|---|---|
|archive|30.09.2026 03:34|File folder|Calculate size|
|brand assets|5 d ago|File folder|Calculate size|
|invoices 2026|31.10.2026 03:34|File folder|Calculate size|
|rustyfiles|2 h ago|File folder|Calculate size|
|website|2 d ago|File folder|Calculate size|
|budget-q4.xlsx|3 d ago|XLSX File|80.1 KB|
|cover-art.psd|4 d ago|PSD File|20.6 MB|
|launch-trailer.mp4|7 h ago|MP4 File|44.0 MB|
|pitch-deck.pdf|1 d ago|PDF Document|2.86 MB|
|roadmap.md|14 h ago|MD File|6.10 KB|

## Documentação normativa
- DESIGN_SYSTEM.md: tokens, tipografia, ícones, acessibilidade.
- COMPONENTS.md: controles, menus, painéis e visualizações.
- RESPONSIVE_LAYOUT.md: resize e prioridades.
- INTERACTION_PATTERNS.md: estados, atalhos, operações e animações.
- LIQUID_GLASS.md: materiais e implementação óptica.
- PERFORMANCE.md: arquitetura, renderização e plataformas.
- ACCEPTANCE_CRITERIA.md: validação e etapas.

## Princípio central
Liquid Glass é material, não conteúdo. A interface deve continuar bonita, rápida e funcional sem efeitos. Não impor WebView ou framework antes de avaliar o código existente.
