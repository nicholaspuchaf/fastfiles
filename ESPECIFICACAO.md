# Explorador de arquivos em Rust

Aplicativo desktop para navegar e gerenciar arquivos locais, com tema escuro desde a primeira abertura. A organização segue a referência visual do Rustyfiles e o fluxo familiar do Windows Explorer. A implementação e a identidade visual serão próprias. O ambiente inicial previsto no plano é Linux. Os recursos de integração com o sistema terão escopo definido por plataforma.

## Especificação visual

### Janela e tema escuro

- Fundo grafite quase preto, com superfícies ligeiramente mais claras para a aba ativa, os campos e as linhas selecionadas.
- Bordas finas e divisórias discretas entre o topo, a barra lateral e a área de arquivos. Cantos levemente arredondados nas abas, nos botões e nos campos de entrada.
- Texto principal claro para nomes e ações. Cinza mais suave para datas, tamanhos, cabeçalhos secundários e informações de status.
- Como proposta de identidade visual, usar lilás suave para foco, aba ativa e seleção. Usar ícones próprios, simples e reconhecíveis. Pastas podem ter ícone amarelo e arquivos podem ter ícones conforme o tipo.
- A referência tem um fundo com reflexos suaves. O acabamento pode ser reproduzido com um gradiente discreto, mantendo o contraste da lista e a leitura dos nomes.
- Manter a interface compacta, com espaçamento regular e indicação distinta para passar o mouse, selecionar e focar pelo teclado.

### Abas e barra de navegação

- Abas no topo, à esquerda. Cada aba mostra o ícone e o nome da pasta, com um botão de fechar. Um botão `+` ao lado abre outra aba.
- Evidenciar a aba ativa com contraste de fundo e um detalhe de cor. Cada aba preserva o caminho, o histórico e a posição de rolagem ao alternar.
- Na linha abaixo, colocar os botões Voltar, Avançar, Subir e Atualizar nessa ordem.
- A barra de endereço ocupa o espaço central e exibe os segmentos clicáveis do caminho. Ao ativar a edição, permite digitar ou colar um caminho completo. A busca fica acessível à direita.

### Barra lateral

- Exibir Início no topo, seguido das pastas fixadas. A referência mostra Projetos, Fotos, Documentos, Downloads e Música.
- Cada item tem ícone à esquerda e rótulo curto. Destacar a localização ativa com um fundo arredondado.
- Posicionar Lixeira abaixo das pastas fixadas e Configurações no pé da barra lateral.
- Quando houver dois painéis, indicar com clareza qual está ativo. Cada painel mostra seu próprio caminho e sua própria seleção.

### Barra de ações e listagem

- Posicionar a barra de ações acima da lista. À esquerda, botão **Novo** com menu, seguido de ações como recortar, copiar, colar, renomear e enviar à lixeira. À direita, controles de filtro, ordenação, modo de exibição e painel de prévia.
- Usar exibição em detalhes como padrão, com as colunas **Nome**, **Data de modificação**, **Tipo** e **Tamanho**. O nome ocupa a maior parte da largura. Alinhar tamanhos à direita e marcar a coluna usada na ordenação.
- Mostrar o ícone do item antes do nome. Em pastas, oferecer **Calcular tamanho** sob demanda para evitar a leitura recursiva durante a navegação normal.
- Manter cabeçalho e ações acessíveis durante a rolagem. Exibir estados de carregamento, pasta vazia e erro de acesso na área da lista.
- Mostrar a contagem de itens no rodapé e, quando houver seleção, a quantidade selecionada.

## Recursos da referência

A lista abaixo reúne os 12 recursos mostrados na imagem, com os nomes e atalhos da referência preservados quando identificam uma função específica.

| Recurso | Comportamento previsto |
| --- | --- |
| **Abas e dois painéis** | Arrastar abas para reordená-las, destacar uma aba para abrir em outra janela e dividir a área de arquivos em dois painéis. |
| **Arquivos compactados abertos como pastas** | Navegar, extrair e editar conteúdo, inclusive de arquivos protegidos por senha, conforme o suporte de cada formato. Formatos listados: ZIP, 7z, RAR, tar, tar.zst e ISO. |
| **DirectLook** | Pressionar `Espaço` para abrir uma prévia rápida de vídeos, áudios, imagens, PDFs, código e arquivos compactados. |
| **Gerenciador de arquivos padrão** | Abrir pastas, Este Computador e Lixeira no aplicativo. No Windows, incluir o atalho `Win+E` no escopo da integração. |
| **Diálogos Abrir e Salvar** | Integrar o explorador aos diálogos de seleção e salvamento de arquivos de outros aplicativos, incluindo o Chrome, por meio de uma opção em **Configurações → Avançado**. |
| **Paleta de comandos** | Pressionar `Ctrl+Shift+P` para pesquisar comandos pelo nome. Permitir a personalização de todos os atalhos. |
| **Desfazer operações** | Usar `Ctrl+Z` para desfazer renomeações, cópias, movimentações, envios à lixeira e operações que movem o conteúdo de subpastas para um único nível. |
| **Etiquetas, renomeação e Git** | Aplicar etiquetas coloridas, como Trabalho, Revisão e Modificado, renomear arquivos em lote e exibir uma coluna de status do Git. |
| **Renderização por GPU ou CPU** | Alternar para renderização por CPU quando um jogo ou render saturar a GPU e retornar à GPU quando houver capacidade, com a meta de evitar cintilação na transição. |
| **Conversão pelo menu de contexto** | Converter imagens, áudios, vídeos, documentos, planilhas e arquivos compactados. Oferecer um menu radial de formatos no clique do botão do meio. Exemplos: JPEG, PNG, WebP, MP3, MP4, PDF, DOCX e XLSX. |
| **Complementos** | Instalar e remover complementos em **Configurações → Complementos** mediante ação do usuário. A referência cita HyperDownload, HyperTask e inalterm. Esses nomes registram os exemplos da imagem. |
| **Dock, menu Iniciar e área de trabalho** | Oferecer, como modo experimental desativado por padrão, um dock, um menu Iniciar e uma área de trabalho próprios, com a possibilidade de substituir o Explorer no Windows. |

## Ordem de entrega

1. **Navegação.** Tema escuro, abas funcionais, caminhos reais, painel lateral e lista em detalhes. Validar a navegação e a rolagem em diretórios grandes.
2. **Gerenciamento.** Implementar operações de arquivos e lixeira. Registrar as operações desde essa etapa para permitir desfazer e tratar conflitos com segurança.
3. **Produtividade.** Entregar reorganização de abas, janelas destacáveis, dois painéis, paleta de comandos, prévias, compactados, etiquetas, renomeação em lote e coluna Git.
4. **Integrações.** Avaliar e implementar conversores, complementos, alternância de renderização e integração com o sistema por plataforma. Validar o gerenciador padrão, os diálogos de outros aplicativos e o modo de área de trabalho com protótipos próprios.

O desempenho será avaliado pelo tempo até a janela ficar utilizável, pelo tempo até os primeiros itens aparecerem e pela fluidez de rolagem enquanto as pastas carregam. A leitura de diretórios ocorre em segundo plano e a lista renderiza apenas as linhas visíveis. A comparação será feita com o gerenciador de arquivos da plataforma, usando o mesmo computador e as mesmas pastas.
