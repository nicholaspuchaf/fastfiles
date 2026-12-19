# Layout adaptativo
|Largura lógica|Comportamento|
|---|---|
|>=1440|Completo, espaço para preview|
|1200–1439|Quatro colunas principais|
|1000–1199|Colunas secundárias compactadas|
|760–999|Sidebar ~176, pesquisa vira ícone|
|600–759|Sidebar 48, apenas ícones|
|480–599|Toolbar compacta, overflow|
|<480|Limite mínimo recomendado|
Breakpoints são sugestões; usar largura real do componente, especialmente quando painel direito aberto. Sidebar padrão 224. Prioridade: reduzir gaps; reduzir pesquisa; colapsar breadcrumb intermediário; ações secundárias em More; reduzir/recolher sidebar; ocultar colunas secundárias ou scroll horizontal; recolher preview (antecipar se necessário para manter Name); aplicar mínimo. Preservar nome, navegação e controles da janela. Em largura estreita manter Name e Size quando couber, Date a partir de ~760 e Type a partir de ~1200. Pesquisa recolhida abre campo/popover acessível. Abas diminuem até 96 e entram em overflow. Não sobrepor controles. Alturas fixas de chrome; conteúdo flexível; sidebar e lista scroll independente. Settings ancorado. Scrollbar visual 6–8 px, hit area maior, contraste no hover/scroll, opção permanente. Grid recalcula colunas pelo espaço real, preservando seleção e âncora de scroll. Resize não reinicia navegação. Respeitar DPI e tamanho de fonte.
