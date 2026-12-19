# Design System
Inter Variable (https://rsms.me/inter/) principal; Segoe UI Variable alternativa Windows, Geist alternativa estética, SF Pro referência Apple, JetBrains Mono para dados técnicos opcionais. Pesos 400–600.
|Elemento|px|Peso|
|---|---:|---:|
|Título, aba, botão|13|500|
|Arquivo, sidebar, menu|13|400|
|Sidebar selecionada|13|500|
|Cabeçalho|12|500|
|Metadados, tooltip|12|400|
|Settings título|20|600|
|Status|11|400|

|Token|Dark|Light|
|---|---|---|
|Window|#111214|#F5F6F8|
|Surface|#191A1D|#FFFFFF|
|Hover|#232529|#EDEFF2|
|Selection|#303238|#E0E4EA|
|Border|#383A40|#D5D8DE|
|Primary text|#F1F2F4|#202124|
|Secondary|#A0A3AA|#62666E|
|Muted|#70747C|#80848C|
Accent configurável: #6595FF, #A78BFA, #34D399, #F59E0B, #F472B6, #92969F. Azul suave ou neutro padrão. Tema segue SO por padrão. Evitar preto absoluto e cápsulas indiscriminadas.

Escala 4 px: gap mínimo 4, ícone/texto 8, botões 4, padding botão 8, painel 12–16, seção 16–24. Radius botão 6, aba 8, menu 10, popover 12, modal 16, janela 10–12 conforme SO.

## Ícones
Lucide (https://lucide.dev/icons/), SVG viewBox 24, stroke 1.5–1.75, toolbar/sidebar 18, menu 16, pequeno 14. Outline consistente, cor herdada do estado. Ícones de arquivo preenchidos/coloridos, tema próprio ou nativo; referência https://github.com/material-extensions/vscode-material-icon-theme.
|Tipo|Cor|
|---|---|
|Folder|#E8BA60|
|TXT|#A0A7B5|
|PDF|#E45D60|
|XLSX|#35A873|
|DOCX|#5084DE|
|PPTX|#E18C50|
|PNG/JPG|#A78BFA|
|MP4|#8B8BD9|
|MP3|#DB76B3|
|ZIP|#C6A16A|
|Rust|#C77D50|
|Python|#5A9DD5|
|JS|#D7B945|
|JSON|#C8B868|
|Markdown|#8C9BB1|
|Shell|#7ABF92|
|SQL|#62A5CA|
|HTML|#E38B53|
|CSS|#6989DE|
|Unknown|#969CA7|
Overlays: shortcut arrow-up-right #718096; read-only lock #E1AE58; online cloud #6595FF; synced check #35AD76; syncing refresh #6595FF; error alert #E56C6C; git branch #E18B60; favorite star #D8AD53. 30–35% do ícone, canto inferior direito, máximo dois, priorizar erro e estados relevantes; demais no tooltip/detalhes. Não inferir estado sem metadados reais.

## Acessibilidade
Contraste composto 4.5:1 texto comum, 3:1 texto grande e controles essenciais. Foco visível distinto da seleção, navegação por teclado, leitores de tela conforme framework, tooltip para botões sem texto, DPI, escala de fonte, alto contraste, redução de movimento/transparência. Validar cores muted antes de usar em texto essencial.
