# Plano de interface do Rustfiles

Base de trabalho — [guia visual](../../visual_guide/docs/design/UI_UX_SPECIFICATION.md), imagens e documentos complementares. A solicitação de iniciar a melhoria autoriza a primeira etapa.

## Arquitetura atual

Rust e GPUI 0.3. Explorer mantém abas, foco, comandos e filtro. Tab controla histórico e Listing entrega lotes fora da thread gráfica. A tabela usa uniform_list. A captura GPUI usa uma janela virtual com escala 1. A interface já contém abas, barra de caminho, busca, atalhos, operações, tabela e status. Há cores locais, dimensões fixas, ícones genéricos e pouco espaço para nomes em janelas estreitas.

## Entregas e validação

1. Centralizar paletas, ícones e métricas. Aplicar superfícies opacas, tipografia compacta e sete regiões. Usar os mesmos recursos na captura e na janela real. Verificar tema escuro, claro e sistema, estados indisponíveis e navegação por teclado.
2. Ajustar abas, caminho, pesquisa, barra de ações, lista e lateral à largura real. Comparar PNGs em 480, 600, 760, 1000, 1200, 1440 e 1920 px. Verificar alinhamento, nomes longos, alturas pequenas, acesso às configurações e seleção.
3. Completar menus, multisseleção, ordenação, redimensionamento, arrastar e soltar, painéis e persistência. Usar os cenários do [backlog](../../BACKLOG.md). Validar foco, teclado e permissões em sessão real.
4. Prototipar materiais compartilhados e transparência conforme o compositor. Testar modos de qualidade, sem desfoque por linha. Comparar tempo por quadro e CPU em repouso com o modo opaco antes de habilitar efeitos.
5. Testar 100 mil itens, DPI 100/150/200%, contraste, acessibilidade, miniaturas, cancelamento e redução de movimento. Registrar ambiente e evidências.

## Dependências e limites

SVGs Lucide empacotados localmente, fontes do sistema com Inter preferida. Preservar controles nativos do compositor, caminhos reais, idioma português e cronômetros do rodapé. Usar a amostra Projects apenas em testes. O modo opaco funciona independentemente de suporte a blur. A captura virtual não cobre decorações, foco do compositor ou escala física.

## Primeira revisão

Capturas inspecionadas em 1280×720 escuro e 480×420 claro. O GPUI exige cor explícita nos SVGs. A barra lateral recolhida usa ícones distintos por destino. O sistema fornece a fonte alternativa quando Inter está ausente. O lilás segue a biblioteca visual anexada. O tema acompanha o sistema inicialmente e pode ser forçado por RUSTFILES_THEME=dark ou RUSTFILES_THEME=light. As opções de tema e densidade valem durante a sessão.

Ainda pendentes os demais tamanhos, DPI real, menus avançados, persistência, materiais translúcidos e testes de interação com o compositor. A ordenação atual inverte o nome dentro dos grupos de pastas e arquivos. A busca filtra o diretório atual. As ações disponíveis refletem as operações já implementadas.

## Segunda revisão

A biblioteca de ícones orientou as máscaras vetoriais em camadas e as etiquetas de formatos. O menu de contexto reutiliza comandos da janela e o painel exibe metadados já carregados. Abaixo de 1000 px, o painel sobrepõe a lista. O tema, a densidade e a visibilidade dos painéis agora persistem. O gradiente compartilhado continua opaco. Prévia do conteúdo, seleção múltipla, submenus e efeitos ópticos continuam pendentes.

## Terceira revisão

A grade virtualiza linhas de 132 px e reserva uma área de até 118 × 84 px para cada miniatura. A tabela continua usando os ícones de formato. Lista e grade compartilham seleção por caminho e arraste interno. A prévia lê imagens e texto em tarefas separadas das duas tarefas de miniaturas. O painel de detalhes continua exibindo os metadados do item em foco.

O material usa transparência nativa solicitada ao GPUI, uma máscara vetorial de reflexo e gradientes. O modo opaco dispensa o desfoque. As transições de abertura duram entre 130 e 200 ms e podem ser desligadas. As capturas virtuais usam o quadro final. Conferimos a grade escura em 1080 × 620, a prévia clara em 760 × 480 e a lista opaca com o menu em 600 × 440.

Ainda falta validar o desfoque em um compositor real e medir o custo de cada efeito. O [backlog](../../BACKLOG.md) acompanha os recursos implementados desde essa revisão.

## Etapa 7

A janela GPUI já tem superfícies translúcidas, lista virtualizada, ícones vetoriais em camadas e menus de ações. A API pública não fornece o framebuffer do compositor. A Etapa 7 usa um material interno com refração WGSL pré-calculada fora da thread gráfica e reflexo posicionado pelo cursor. O modo equilibrado preserva o comportamento inicial. O modo desempenho dispensa os efeitos. Manter os temas originais, oferecer variações e salvar cores e ícones por caminho.

1. Reaproveitar a validação e a publicação exclusiva dos ZIPs nos demais formatos. Conferir conteúdo após criar e extrair cada formato.
2. Integrar os materiais e transições sem animar toda a árvore de arquivos. Verificar inatividade, redução de movimento e troca de temas.
3. Reutilizar ações no menu radial e nos submenus. Testar teclado, capturas de janelas pequenas e grandes e preferências salvas.
4. Comparar os tempos da janela e de listagem com a referência local e verificar a compilação cruzada.
