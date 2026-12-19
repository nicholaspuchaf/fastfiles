# Rustfiles — funcionalidades e testes

Este checklist complementa a [especificação visual e funcional](ESPECIFICACAO.md). O primeiro alvo é Linux com Wayland. As prioridades e os recursos adicionais são propostas para organizar o desenvolvimento. Os comandos de uso e medição estão no [README](README.md).

**Como acompanhar** — Cada caixa representa uma entrega verificável. Marque-a quando o comportamento estiver implementado e o teste descrito passar. Registre a versão, o ambiente e a evidência ao concluir. **Validar** indica que já há código para o fluxo. **Completar** indica suporte parcial. **Implementar** indica trabalho novo. **Investigar** pede um protótipo e uma decisão de viabilidade.

| Prioridade | Objetivo | Critério para avançar |
| --- | --- | --- |
| P0 | Confiabilidade do MVP | Navegar e alterar arquivos com segurança, inclusive em erros e cancelamentos disponíveis |
| P1 | Uso diário | Trabalhar com vários itens, localizar arquivos e recuperar operações |
| P2 | Produtividade | Trabalhar com painéis, prévias, arquivos compactados e comandos avançados |
| P3 | Integrações e experimentos | Validar cada plataforma e manter experimentos opcionais |

## P0 · Navegação e interface

- [ ] **Validar a abertura** pela pasta pessoal e por argumento absoluto ou relativo. Abrir um caminho com espaços e acentos e conferir a pasta exibida.
- [ ] **Completar o tratamento de caminhos inválidos**. Tentar abrir um arquivo como pasta, uma pasta removida e outra sem permissão. Mostrar o motivo e permitir voltar.
- [ ] **Validar o histórico** com Voltar, Avançar, Subir e os atalhos Alt+setas. Na raiz, Subir deve manter a localização. Abrir uma nova pasta após voltar deve descartar o histórico adiante.
- [ ] **Validar os segmentos clicáveis** em caminhos com mais de quatro níveis. Conferir o destino de cada segmento, inclusive com nomes repetidos.
- [ ] **Completar a edição de caminho** com Ctrl+L, seleção, cursor, Home, End, colagem e Escape. Testar edição no meio de uma palavra acentuada e cancelamento sem navegar.
- [ ] **Validar a barra lateral** com pastas XDG personalizadas, ausentes ou localizadas em outro disco. Conferir o destaque da localização ativa.
- [ ] **Validar as abas** com Ctrl+T, Ctrl+W e cliques. Fechar uma aba à esquerda da ativa e a última aba. Conferir histórico, seleção e rolagem nas restantes.
- [ ] **Validar a leitura concorrente**. Abrir uma pasta grande, trocar de pasta e fechar a aba durante a leitura. Conferir que nenhum lote antigo reaparece.
- [ ] **Validar F5** após criar, remover e renomear arquivos externamente. Impedir ações sobre uma seleção que deixou de existir.
- [ ] **Validar o filtro local** com Ctrl+F, maiúsculas, acentos, zero resultados e limpeza. Abrir uma linha filtrada e conferir o arquivo real.
- [ ] **Completar o isolamento do filtro por aba**. Manter buscas diferentes em duas abas e restaurá-las ao alternar. Hoje o filtro é compartilhado.
- [ ] **Validar a lista em detalhes**. Conferir pastas primeiro, nome, extensão, data local, tamanho em unidades legíveis e alinhamento dos cabeçalhos durante a rolagem.
- [ ] **Validar estados visuais** de carregamento, pasta vazia, filtro sem resultado e erro de leitura. Conferir a contagem parcial e final.
- [ ] **Completar a abertura de arquivos** por Enter e duplo clique. Testar aplicativo associado ausente e falha de xdg-open com mensagem visível na janela.
- [ ] **Validar nomes especiais** em Linux. Criar nomes com emoji, hífen inicial, espaços, caracteres combinados e bytes inválidos em UTF-8. Confirmar que a ação usa o caminho original mesmo quando dois nomes parecem iguais.

## P0 · Operações e integridade dos dados

Usar diretórios temporários e arquivos descartáveis. Antes e depois de cada teste, comparar nomes, conteúdo e destinos dos links. Simular falta de espaço em volume de teste com tamanho limitado.

- [ ] **Validar criação de pasta** com Ctrl+Shift+N. Testar nome válido, vazio, repetido, ponto, dois pontos consecutivos e barra. A criação deve ficar dentro da pasta atual.
- [ ] **Validar renomeação** com F2. Cobrir arquivo, pasta, mudança só de maiúsculas, extensão, nome ocupado e Escape. Em conflito, preservar ambos os itens.
- [ ] **Validar cópia** entre abas com Ctrl+C e Ctrl+V. Comparar conteúdo de arquivos vazios, binários, ocultos e árvores com subpastas.
- [ ] **Validar recorte** com Ctrl+X e Ctrl+V no mesmo sistema de arquivos. Manter a origem até a colagem ter sucesso. Conferir origem e destino após a movimentação.
- [ ] **Validar conflitos na colagem**. Testar destino existente, arquivo copiado sobre si mesmo e pasta copiada para uma descendente direta ou via link.
- [ ] **Validar links simbólicos** válidos, quebrados e circulares. Copiar o link e verificar que o destino apontado permanece intacto.
- [ ] **Validar a lixeira** com Delete. Cancelar, confirmar e restaurar pelo sistema. Repetir em um volume sem lixeira e verificar que a falha preserva o original.
- [ ] **Validar operações em segundo plano**. Iniciar uma cópia grande, navegar e alternar abas. Conferir que o destino original continua correto e que um segundo clique não duplica a operação.
- [ ] **Completar a recuperação de falhas**. Simular disco cheio, permissão negada, origem removida e destino criado durante a cópia. Conferir limpeza dos temporários e ausência de resultados incompletos publicados.
- [ ] **Completar o fechamento durante uma cópia**. Oferecer espera ou cancelamento seguro. Testar encerramento inesperado e recuperação de temporários na próxima abertura.
- [ ] **Validar as dependências externas**. Simular ausência de cp, gio e xdg-open. Mostrar o recurso afetado e manter a navegação funcional.
- [ ] **Validar a prioridade dos atalhos**. Enquanto um campo recebe texto, Ctrl+V deve colar texto e Delete deve editar o campo. Nenhuma operação em arquivo deve começar.

## P0 · Desempenho e regressões visuais

- [ ] **Validar o cronômetro do rodapé**. Repetir leitura com F5, voltar, alternar abas e abrir pasta vazia. Verificar reinício e ausência de tempos herdados.
- [ ] **Validar o benchmark de leitura** com 0, 100, 10 mil e 50 mil entradas. Conferir o CSV, a rodada de aquecimento, as 11 medições e a mediana. Uma leitura com erro deve falhar explicitamente.
- [ ] **Medir abertura do aplicativo** até a primeira janela utilizável, distinguindo primeira execução e reaberturas. Registrar também o tempo até a primeira linha visível.
- [ ] **Medir fluidez** durante rolagem, filtro e navegação com carregamento ativo. Registrar mediana e percentil 95 do tempo por quadro, além da maior pausa.
- [ ] **Medir recursos** em repouso, durante leitura e após fechar dez abas grandes. Registrar CPU, memória residente e GPU. Repetir o ciclo para identificar crescimento contínuo.
- [ ] **Validar capturas GPUI** em 1060×680, 1280×720, 1920×1080, 2560×1440 e 3840×2160. Conferir dimensões reais, alinhamento, contraste, truncamento e botões acessíveis.
- [ ] **Implementar cenários visuais repetíveis** com dados fixos para pasta vazia, nomes longos, seleção, erro, confirmação e muitas abas. Fixar fontes, escala, datas e tempos dinâmicos ao comparar PNGs.
- [ ] **Validar a sessão real** em Wayland com escala de 100%, 125% e 200%. Redimensionar a janela e mover entre monitores. Conferir foco, teclado, mouse e área de transferência.

### Comparação com o Windows Explorer

- [ ] **Preparar a amostra** com tools/compare.py nos dois sistemas. Usar o mesmo equipamento, disco, quantidade de itens, resolução, colunas, ordenação e configuração de miniaturas. Registrar versões, sistema de arquivos e taxa de captura.
- [ ] **Medir a mesma tarefa visual** do acionamento da pasta até o primeiro quadro com lista ordenada e contagem final correta. Repetir 11 vezes por aplicativo após aquecimento. Registrar a primeira abertura separadamente.
- [ ] **Calcular o fator** com as colunas rustfiles_ms e explorer_ms. Dividir a mediana do Explorer pela do Rustfiles. Acima de 1 favorece Rustfiles, abaixo de 1 favorece Explorer. Publicar os tempos brutos junto com a razão.
- [ ] **Validar o comparador** com amostras conhecidas de empate, vantagem e desvantagem, além de CSV incompleto, valores negativos e número insuficiente de medições.
- [ ] **Guardar uma referência por versão** com commit, hardware, perfil release, dados, cache e resultados. Comparar o benchmark interno apenas com execuções equivalentes do próprio Rustfiles. Comparações Linux/Windows incluem diferenças entre sistemas.

## P1 · Uso diário

### Seleção, navegação e organização

- [ ] **Implementar seleção múltipla** com Ctrl+clique, Shift+clique, Ctrl+A e Escape. Conferir contagem e tamanho total após filtrar e reordenar.
- [ ] **Implementar navegação pelo teclado** com setas, Page Up/Down, Home, End e busca por digitação. Manter a seleção visível ao sair da área renderizada.
- [ ] **Implementar menu de contexto** para item, seleção e espaço vazio. Testar clique direito sobre item fora da seleção e abertura perto das bordas.
- [ ] **Implementar arrastar e soltar** entre pastas, abas e aplicativos. Indicar se vai copiar ou mover. Testar Escape, destino inválido e modificadores.
- [ ] **Integrar a área de transferência do sistema**. Copiar entre Rustfiles e outro gerenciador nos dois sentidos. Testar vários caminhos com espaços, acentos e quebras de linha.
- [ ] **Implementar ordenação por coluna** com direção reversível e ordem natural. Conferir arquivo2 antes de arquivo10, empates e valores indisponíveis.
- [ ] **Implementar colunas ajustáveis** com redimensionamento, ocultação e restauração. Conferir alinhamento após reiniciar o aplicativo.
- [ ] **Implementar Ctrl+H** para ocultos. Alternar durante a busca e conferir contagem e seleção.
- [ ] **Implementar favoritos** com fixação, reordenação, remoção e persistência. Remover o atalho sem alterar a pasta de origem.
- [ ] **Implementar monitoramento da pasta**. Criar e remover arquivos externamente em rajadas. Atualizar apenas as abas afetadas e preservar rolagem.
- [ ] **Implementar propriedades e cálculo de tamanho** sob demanda. Cancelar uma varredura profunda e testar links circulares, arquivos inacessíveis e contagem parcial.
- [ ] **Implementar Abrir com, Copiar caminho e Abrir terminal aqui**. Conferir caminhos com aspas e caracteres especiais.
- [ ] **Implementar visualizações em lista e grade** com zoom e miniaturas sob demanda. Alternar mantendo seleção e posição aproximada.

### Operações recuperáveis

- [ ] **Implementar lotes** com resultado por item. Interromper uma transferência após algumas cópias e conferir o resumo de sucessos, falhas e itens ignorados.
- [ ] **Implementar progresso e cancelamento** com bytes, itens e ação atual. Cancelar no meio de um arquivo grande e repetir a operação.
- [ ] **Implementar resolução de conflitos** com ignorar, manter ambos e substituir mediante confirmação. Testar decisões individuais e aplicação ao lote.
- [ ] **Implementar movimentação entre discos**. Concluir e verificar a cópia antes de remover a origem. Desconectar o destino e simular falha ao remover a origem.
- [ ] **Implementar histórico e Ctrl+Z** para renomear, copiar, mover, enviar à lixeira e reunir subpastas. Registrar apenas alterações concluídas. Detectar arquivos modificados desde a operação.
- [ ] **Implementar a visão da lixeira** com origem, data, restauração e esvaziamento confirmado. Testar pasta original ausente e colisão ao restaurar.
- [ ] **Implementar criação de arquivo vazio e duplicação**. Gerar nomes livres e testar colisões em sequência.

### Busca, preferências e acessibilidade

- [ ] **Implementar busca recursiva cancelável** por nome, extensão, tamanho e data. Trocar a consulta durante a execução e descartar resultados antigos.
- [ ] **Implementar configurações persistentes** de aparência, densidade, atalhos e sessão. Testar configuração antiga, inválida e indisponível para escrita.
- [ ] **Implementar restauração de sessão** com abas, pasta ativa e rolagem. Reiniciar após remover uma pasta ou desconectar um disco.
- [ ] **Implementar acessibilidade** com foco visível, ordem de Tab, nomes acessíveis, dicas e alto contraste. Completar uma cópia usando apenas teclado e testar com leitor de tela.
- [ ] **Implementar detecção de volumes** com espaço livre, montagem e ejeção. Remover um dispositivo enquanto sua pasta está aberta e conferir a recuperação.

## P2 · Produtividade e recursos da referência

- [ ] **Implementar abas arrastáveis e janelas independentes**. Reordenar, destacar, reunir e reabrir abas fechadas mantendo histórico e rolagem.
- [ ] **Implementar dois painéis** com divisor ajustável e foco independente. Copiar entre painéis, inverter lados e fechar um deles durante uma leitura.
- [ ] **Implementar prévia rápida com Espaço** para imagem, áudio, vídeo, PDF, texto, código e compactados. Alternar rapidamente entre itens, fechar com Escape e verificar liberação de memória e áudio.
- [ ] **Implementar painel lateral de prévia** e cache limitado de miniaturas. Invalidar a prévia após alteração externa e testar arquivo corrompido ou muito grande.
- [ ] **Implementar navegação em ZIP, 7z, RAR, tar, tar.zst e ISO**. Documentar leitura, extração, edição e senha por formato. Testar arquivo criptografado, senha incorreta e formato somente leitura.
- [ ] **Implementar extração segura**. Testar caminhos absolutos, segmentos ascendentes, links externos e expansão excessiva. Garantir que nenhum arquivo saia do destino escolhido.
- [ ] **Implementar criação e edição de compactados** nos formatos compatíveis. Reabrir e verificar o conteúdo. Interromper a gravação e conferir o original.
- [ ] **Implementar paleta de comandos** com Ctrl+Shift+P e atalhos configuráveis. Reutilizar as ações da interface e detectar teclas duplicadas.
- [ ] **Implementar etiquetas coloridas** com nomes e filtros. Testar persistência após renomear, mover e reiniciar.
- [ ] **Implementar renomeação em lote** com prévia, numeração e substituição. Testar colisões, troca de nomes entre dois arquivos e desfazer parcial.
- [ ] **Implementar coluna Git** para itens modificados, novos, ignorados e em conflito. Testar repositório grande, submódulos e pasta fora do Git.
- [ ] **Implementar reunião de subpastas em um nível** com prévia e mapa de origens. Resolver nomes repetidos e validar restauração da árvore com Ctrl+Z.
- [ ] **Implementar conversão pelo menu de contexto e menu radial** com botão do meio. Definir combinações suportadas para imagens, áudio, vídeo, documentos, planilhas e compactados. Conferir saída e preservação do original.
- [ ] **Implementar acesso a compartilhamentos de rede**. Testar latência alta, reconexão, autenticação cancelada e navegação local simultânea.

## P3 · Integrações por plataforma

- [ ] **Investigar gerenciador padrão no Linux**. Abrir diretórios a partir de outros programas e restaurar a associação anterior.
- [ ] **Investigar portabilidade para Windows**. Isolar cp, gio, xdg-open e operações Unix. Testar unidades, caminhos UNC, nomes reservados e arquivos bloqueados.
- [ ] **Investigar integração com Explorer** para pastas, Este Computador, Lixeira e Win+E. Documentar limites por versão e testar reversão.
- [ ] **Investigar diálogos Abrir e Salvar** em aplicativos compatíveis, incluindo Chrome. Validar seleção múltipla, extensão, cancelamento e retorno ao diálogo padrão.
- [ ] **Investigar alternância GPU/CPU** sob carga. Medir tempo por quadro, consumo e cintilação. Confirmar preservação de foco, rolagem e seleção.
- [ ] **Projetar complementos opcionais** com instalação explícita, permissões e remoção. Testar falha de inicialização, incompatibilidade e recuperação com complementos desativados.
- [ ] **Investigar dock, menu Iniciar e área de trabalho próprios** em ambiente isolado. Manter o recurso experimental desativado por padrão e validar a volta ao desktop original.

## Verificação antes de entregar uma versão

- [ ] Executar os comandos abaixo na raiz. O teste ignorado de diretório grande cria e remove 50 mil entradas temporárias.
- [ ] Revisar os PNGs e executar os fluxos de teclado, mouse, área de transferência e lixeira em sessão gráfica real.
- [ ] Registrar falhas reproduzíveis com versão, passos, resultado esperado e observado. Acrescentar teste de regressão para cada perda de dados ou erro de navegação corrigido.
- [ ] Atualizar README, atalhos, limitações e resultados de desempenho conforme a entrega.

~~~sh
cargo fmt --check
cargo clippy --release --all-targets --features screenshot -- -D warnings
cargo test --release -- --include-ignored
cargo build --release
cargo run --release --features screenshot -- --screenshot 1280x720 .
~~~
