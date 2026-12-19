# Liquid Glass
Referência mostra reflexos suaves em fundo escuro; não comprova refração real. Glassmorphism = blur/transparência; Liquid Glass acrescenta profundidade, bordas ópticas, refração e highlights. Camadas conceituais: backdrop, blur do fundo, tint, refração, specular, conteúdo nítido. Na implementação amostrar backdrop original/filtrado com coordenadas refratadas antes de compor tint e texto. Não aplicar blur ao conteúdo.
|Material|Aplicação|Blur px|Tint opacity|
|---|---|---|---|
|Window|Janela|32–48|75–90%|
|Navigation|Sidebar/nav|20–32|60–80%|
|Control|Botões/abas|12–20|15–30%|
|Floating|Menus/popovers|24–40|80–95%|
|Modal|Diálogos|32–48|85–95%|
|Selection|Linha selecionada|0–8|10–20%|
|Content|Lista|0/compartilhado|85–100%|
Valores iniciais para ajuste; evitar blur por linha. Tint escuro no dark, branco/cinza no light. Borda gradiente discreta, sombra e highlight especular nas curvas. Refração por shader SDF de rounded rectangle: UV' = UV + N*S*E(d), normal N, intensidade S, distância à borda d, E decai para o centro; converter deslocamento em pixels para UV pela dimensão da textura. Deslocamento máximo 2–6 px em superfícies grandes, 1–2 em botões. Centro estável; clamp sampling; texto desenhado depois. Reflexo radial acompanha cursor suavemente apenas em controles importantes, abas ativas e menus, não por linha. Normal discreto, hover mais luminoso, pressed escurecido/comprimido, selected borda iluminada, focus contorno acessível, disabled sem reflexo, janela inativa reduz efeito, maximizada sem cantos externos artificiais.
## Controles de demonstração convertidos
Preview dark/light sobre fundo com formas suaves; blur 0–48 (demo 24), opacidade 0–100 (demo 55), edge highlight 0–100 (demo 45), reset; são valores do protótipo, não defaults obrigatórios de todos os materiais. Settings transparência 0–80 (demo 35), toggle e qualidade. Reflexo acompanha posição 0–100%. Fallback opaco preserva layout.
## Qualidade
Performance: sem transparência/blur/refração/reflexos, animações/sombras básicas. Balanced padrão: transparência, blur compartilhado, sem refração/reflexos dinâmicos. High: blur/refração, reflexos limitados. Ultra: todos os efeitos. Cache, texturas compartilhadas, blur em resolução reduzida, invalidar somente quando backdrop mudar, suspender dinâmica em idle/inativo. Não capturar desktop arbitrariamente; APIs nativas quando disponíveis. Windows DWM Acrylic/Mica (não equivalem a refração real), macOS materiais nativos, Linux Wayland/X11 dependem do compositor. Fallback interno universal.
