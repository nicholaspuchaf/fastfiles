# Rustfiles — funcionalidades e testes

Este checklist complementa a [especificação visual e funcional](ESPECIFICACAO.md). O primeiro alvo é Linux com Wayland. As prioridades e os recursos adicionais são propostas para organizar o desenvolvimento. Os comandos de uso e medição estão no [README](README.md).

**Como acompanhar** — Cada caixa representa uma entrega verificável. Marque-a quando o comportamento estiver implementado e o teste descrito passar. Registre a versão, o ambiente e a evidência ao concluir. **Validar** indica que já há código para o fluxo. **Completar** indica suporte parcial. **Implementar** indica trabalho novo. **Investigar** pede um protótipo e uma decisão de viabilidade.

| Prioridade | Objetivo | Critério para avançar |
| --- | --- | --- |
| P0 | Confiabilidade do MVP | Navegar e alterar arquivos com segurança, inclusive em erros e cancelamentos disponíveis |
| P1 | Uso diário | Trabalhar com vários itens, localizar arquivos e recuperar operações |
| P2 | Produtividade | Trabalhar com painéis, prévias, arquivos compactados e comandos avançados |
| P3 | Integrações e experimentos | Validar cada plataforma e manter experimentos opcionais |

## Etapa 7 — Evolução visual e Liquid Glass

- [x] **Vidro adaptativo** com reflexo ligado ao cursor em Alto, transparência por foco e refração da camada interna com WGSL. Capturas GPUI de 1000 × 640 e 690 × 450 em Linux com `--glass --radial`.
- [x] **Transições** ao entrar e sair de pastas, trocar lista e grade e ordenar itens. O modo Desempenho desliga vidro e movimento sem apagar as preferências.
- [x] **Temas e ícones** com três paletas adicionais, arquivo `theme.json`, seis cores de destaque, biblioteca SVG própria e símbolos por pasta. Testes de leitura parcial, modo Desempenho e persistência.
- [x] **Submenus e menu radial** com ações compartilhadas, teclado e botão do meio. O teste GPUI `radial_folder_icon_and_compression_submenus` confere a troca de ícone e o retorno à lista de ações.
- [x] **Criar e extrair** ZIP, 7Z, RAR, TAR, TAR.GZ, TAR.ZST e ISO. O teste `create_verify_extract_all_formats` verifica bytes, pastas vazias, redução de dados repetitivos nos formatos com compressão e colisões. O menu do pacote oferece **Extrair aqui**.
- [ ] Medir tempos de quadro dos três níveis durante movimentação contínua do cursor e reordenação, em diferentes escalas e GPUs. Conferir o desfoque em compositores reais e validar os efeitos em Windows e macOS nativos.
- [x] Extrair os sete formatos no Linux com `bsdtar` e o RAR também com `unrar`. Comparar uma pasta vazia e `música.txt` com os originais.
- [ ] Repetir a validação com arquivos grandes e nomes Unicode em outras plataformas.

## Menu rápido e idiomas

- [x] **Menu de contexto** com faixa de ações para a seleção, grupos, dicas de atalho, menu de área vazia e acesso à paleta. O teste GPUI `quick_menu_keyboard_and_language_setting` abre com Shift+F10 e verifica Renomear e a confirmação cancelável de Excluir.
- [x] **Português e inglês** com modo automático, preferência persistente e troca em Configurações. Testes de precedência do locale, tradução dos controles, leitura de configurações antigas e troca na interface. As capturas em 960 × 580 escuro e 700 × 520 claro foram revisadas nos dois idiomas, respectivamente inglês e português.
- [ ] Validar outras escalas de tela, mais de uma janela em monitores diferentes e localização das mensagens fornecidas por aplicativos externos.

## Etapas 2 e 3 em 19/12/2026

Base local `894b89f` com alterações sem commit. Ambiente CachyOS, Hyprland, Ryzen 7 7800X3D, tmpfs. Veja o [guia de uso](README.md#operações-no-linux). Os testes abaixo usam pastas descartáveis. A captura de transferências usa dados simulados.

### Operações e segurança

- [x] Painel flutuante de transferências com até quatro lotes por janela, progresso, velocidade, estimativa por item e comandos de pausa, retomada e cancelamento. Verificado em captura com dois lotes e no teste de lotes independentes.
- [x] Conflitos com ignorar, manter ambos e substituir arquivos comuns via lixeira. `conflict_choices_and_undo` cobre as três escolhas e reversão.
- [x] Ctrl+Z e Ctrl+Y na sessão, lixeira pessoal com restauração, histórico local e avisos na interface. Testes de edição após cópia, repetição sem a origem e atalhos em GPUI.
- [x] Movimento real entre sistemas de arquivos e verificação de bytes antes da publicação. Os testes incluem corrupção sem mudança de tamanho, links, conflito tardio e origem modificada.
- [x] Diário com detecção de interrupções, exclusão de lotes ativos da lista e nova cópia quando a origem continua válida. Teste por liberação do lock de um lote incompleto.
- [ ] Validar desligamento abrupto do processo durante todas as fases, disco cheio, falha de USB físico, lixeiras externas, reconciliação de lotes inteiros e limpeza assistida de temporários. A recuperação hoje é por item. Testar fechamento durante transferência e aplicar decisão de conflito ao lote pela UI.

### Produtividade

- [x] Dois painéis, divisor, foco e arraste entre pastas. Abas reordenáveis, destaque em janela e reabertura com Ctrl+Shift+T. Teste `tabs_panes_and_file_drag`.
- [x] Sessão da janela principal com caminhos, divisão e aba ativa. Teste de serialização com caminho fora de UTF-8.
- [x] Busca por digitação e recursiva, extensão, tamanho e data. Teste com arquivo oculto e link circular.
- [x] Paleta Ctrl+Shift+P e prévia de renomeação em lote. Testes GPUI de abertura, filtro recursivo e operações inversas, teste do plano com numeração e colisão.
- [x] Git sob demanda com Ctrl+G, incluindo teste de subpasta, item ignorado e novo.
- [ ] Validar manualmente abertura de VS Code, Zed e editor do ambiente, etiquetas persistentes após reinício, remapeamento de atalhos e sessão com volume desconectado. Implementados na janela, sem teste ponta a ponta desses cenários.
- [ ] Ampliar a edição de atalhos para comandos fora da paleta, permitir renomear e filtrar etiquetas, atualizar Git continuamente e suportar ciclos na renomeação em lote.

### Verificação e desempenho

- [x] Formatação, Clippy, 50 testes Rust incluindo os ignorados e 3 Python passaram. Capturas inspecionadas em 1280 × 720 escuro com dois painéis e transferências e 600 × 440 claro com a paleta.
- [x] O Hyprland variou a geometria da janela. A [primeira medição](docs/performance/etapas-2-3.json) em 991 × 1025 ficou separada da referência antiga em 945 × 1025. A comparação entre a [referência](docs/performance/etapas-2-3-validacao.json) e a [repetição](docs/performance/etapas-2-3-repeticao.json) em 1900 × 508 passou com tolerância de 25%. Mediana para 100 mil entradas de 125,36 ms, P95 de rolagem de 16,71 ms, CPU em repouso de 0,084% de um núcleo e RSS de 96,81 MiB.
- [ ] Os primeiros itens aos 110,72 ms, a mediana da rolagem de 16,67 ms e o P95 do filtro até o próximo quadro de 16,71 ms ainda ultrapassam as metas de 50, 8,33 e 16 ms. Falta comparação pareada com o Windows Explorer.

## Registro das etapas 1 e 5 em 19/12/2026

Versão local baseada em `d02e154`, com alterações ainda sem commit. CachyOS, Wayland com Hyprland, Ryzen 7 7800X3D e armazenamento temporário em RAM. As caixas marcadas registram entregas verificadas. As caixas abertas incluem testes manuais pendentes mesmo quando já existe implementação.

- [x] **Automatizar a verificação local** com [tools/check.sh](tools/check.sh). Passaram 28 testes Rust, três testes Python, formatação e Clippy. O script executa a matriz de leitura em release. Use `--ui` para incluir a janela real.
- [x] **Registrar uma referência de desempenho** com [amostras brutas](docs/performance/etapas-1-5.json). Em 11 rodadas após aquecimento, medianas de 10,65 ms para 10 mil entradas, 56,15 ms para 50 mil e 129,05 ms para 100 mil. A comparação entre duas rodadas posteriores sem janela passou com tolerância de 25% (128,92 e 127,96 ms para 100 mil).
- [x] **Medir a janela real** com 10 mil itens em 945 × 1025. Primeiro callback aos 90,31 ms. Primeiro callback com itens aos 110,04 ms. Na rolagem, mediana de 16,66 ms, P95 de 17,38 ms e máximo de 17,94 ms. No filtro, P95 de 0,265 ms para processar a tecla e 17,36 ms até o próximo quadro. Em repouso, CPU de 0,085% de um núcleo e RSS de 99,10 MiB.
- [ ] **Investigar as metas de fluidez**. A primeira rodada exploratória registrou uma pausa de 983 ms. Repetir com taxas de atualização e foco controlados. As metas de 120 quadros/s, 16 ms até o próximo quadro do filtro e 50 ms para os primeiros itens desde a abertura seguem em aberto. O primeiro lote do leitor mede outro intervalo.
- [ ] **Validar no desktop** a troca de arquivos com outro gerenciador, a conexão e remoção de USB físico e o terminal configurado. Conferir os casos abaixo. A comparação com o Windows Explorer continua dependendo de medições pareadas.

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
- [x] **Isolar o filtro por aba**. O teste GPUI `filter_and_hidden_state_are_per_tab` alterna entre consultas diferentes e verifica os resultados ao voltar.
- [ ] **Validar a lista em detalhes**. Conferir pastas primeiro, nome, extensão, data local, tamanho em unidades legíveis e alinhamento dos cabeçalhos durante a rolagem.
- [ ] **Validar estados visuais** de carregamento, pasta vazia, filtro sem resultado e erro de leitura. Conferir a contagem parcial e final.
- [ ] **Validar a abertura por Enter e duplo clique** com aplicativo associado ausente e falha do xdg-open. O lançador agora informa erros de processo na janela.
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
- [ ] **Validar as dependências externas**. Simular ausência de Git, editores e xdg-open. A fila atual usa Rust para cópias e lixeira. Mostrar o recurso afetado e manter a navegação funcional.
- [ ] **Validar a prioridade dos atalhos**. Enquanto um campo recebe texto, Ctrl+V deve colar texto e Delete deve editar o campo. Nenhuma operação em arquivo deve começar.

## P0 · Desempenho e regressões visuais

- [ ] **Validar o cronômetro do rodapé**. Repetir leitura com F5, voltar, alternar abas e abrir pasta vazia. Verificar reinício e ausência de tempos herdados.
- [x] **Validar o benchmark de leitura** com 0, 100, 10 mil, 50 mil e 100 mil entradas. [Testes de integração](tests/benchmark.rs) conferem o CSV, o aquecimento, as 11 medições, a mediana e a falha explícita em caminho inexistente.
- [ ] **Comparar primeira abertura e reaberturas**. O cenário automatizado já registra abertura e primeiros itens por execução. Repetir com cache frio e quente em disco físico.
- [ ] **Estender a medição de fluidez** à navegação durante o carregamento e à grade com miniaturas. O modo `--ui` já coleta mediana, P95 e máximo de 120 deslocamentos e 24 teclas de filtro.
- [ ] **Estender as medições de recursos** a GPU, leitura ativa e ciclos de abrir e fechar dez abas grandes. CPU e RSS em repouso já constam no relatório.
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

- [x] **Selecionar vários itens** por Ctrl+clique, Shift+clique, Ctrl+A e Escape. O rodapé soma os arquivos selecionados. Testes de intervalos, filtro e itens ocultos em `selection.rs` e `screenshot.rs`.
- [x] **Selecionar por retângulo** a partir da área vazia ou borda da lista. O teste GPUI em `ui/gestures.rs` verifica lista, grade e total em bytes.
- [ ] **Completar navegação pelo teclado** com Page Up/Down e busca por digitação. Setas, Home e End já funcionam.
- [ ] **Validar o menu de contexto** para item, seleção e espaço vazio. Testar clique direito fora da seleção e abertura perto das bordas.
- [x] **Arraste de arquivos locais entre aplicativos** no Wayland. Testes cobrem entrada, cancelamento, metadados de saída e bloqueio de caminhos virtuais. Validar a interoperabilidade com outros programas e a saída em X11.
- [x] **Codificar listas locais para a área de transferência Wayland**. `clipboard::tests::file_uris_round_trip` cobre espaços, acentos, quebras de linha, bytes inválidos e rejeição de URIs remotas.
- [ ] **Validar cópias nos dois sentidos** com outro gerenciador e wl-clipboard. Recortes vindos de fora são recusados. Testar também a alternativa interna sem wl-copy.
- [x] **Ordenar por nome, tamanho, tipo e data**, com direção reversível e pastas primeiro. `order.rs` testa números longos, zeros à esquerda e ordem natural.
- [ ] **Validar a ordem** de metadados indisponíveis e empates de nomes com diferença apenas entre maiúsculas e minúsculas.
- [x] **Redimensionar colunas** arrastando a borda esquerda. Testes GPUI e de preferências verificam ajuste e persistência.
- [ ] **Adicionar ocultação manual e restauração das colunas**. Hoje o layout esconde colunas conforme o espaço disponível.
- [x] **Alternar ocultos com Ctrl+H** na aba ativa, inclusive durante o filtro. Teste GPUI verifica contagem e remoção da seleção que ficou invisível.
- [x] **Persistir favoritos** em ordem no arquivo de preferências. Teste de gravação e leitura em `preferences.rs`.
- [ ] **Validar os botões de favoritos** de fixar, subir e remover após reiniciar. Confirmar que a pasta permanece intacta. Caminhos sem UTF-8 ainda não podem ser salvos.
- [x] **Monitorar pastas por inotify**. Testes em `watch.rs` verificam eventos agrupados, remoção de observadores e preservação da seleção existente.
- [ ] **Validar rolagem e abas** durante alterações externas contínuas, com dois caminhos apontando para o mesmo diretório.
- [x] **Calcular tamanho de pasta sob demanda** com cancelamento. Teste em `folder_size.rs` verifica link circular e cancelamento.
- [ ] **Validar contagem parcial** com pastas inacessíveis e árvores profundas.
- [ ] **Implementar Abrir com** e validar Copiar caminho e Abrir no terminal (F4) com aspas e caracteres especiais.
- [x] **Alternar lista e grade**, com zoom por Ctrl+roda e miniaturas sob demanda. Os testes GPUI verificam zoom e seleção ao trocar de modo.
- [ ] **Validar posição aproximada** ao mudar de modo sem seleção e em monitores com escalas diferentes.

### Operações recuperáveis

- [ ] **Completar o relatório por item nos lotes**. Já há contagem de sucessos e falhas e retomada do recorte parcial. Mostrar todos os erros, ignorados e interrupções.
- [ ] **Validar na janela real progresso e cancelamento** com bytes, itens e ação atual. Cancelar no meio de um arquivo grande e repetir a operação.
- [ ] **Validar na janela real a resolução de conflitos** com ignorar, manter ambos e substituir mediante confirmação. Testar decisões individuais e aplicação ao lote.
- [ ] **Validar movimentação entre discos físicos**. Concluir e verificar a cópia antes de remover a origem. Desconectar o destino e simular falha ao remover a origem.
- [ ] **Implementar histórico e Ctrl+Z** para renomear, copiar, mover, enviar à lixeira e reunir subpastas. Registrar apenas alterações concluídas. Detectar arquivos modificados desde a operação.
- [ ] **Completar a visão da lixeira** com origem, data, restauração e esvaziamento confirmado. Testar pasta original ausente e colisão ao restaurar.
- [x] **Criar arquivo vazio e duplicar** com Ctrl+N e Ctrl+D. O teste em `operations.rs` cobre colisão, extensão, numeração e preservação do conteúdo. O GPUI em `watch.rs` confirma a criação e a duplicação por teclado sem limpar a seleção de outra aba.

### Busca, preferências e acessibilidade

- [ ] **Validar troca rápida durante busca recursiva cancelável** por nome, extensão, tamanho e data. Trocar a consulta durante a execução e descartar resultados antigos.
- [ ] **Estender preferências persistentes** a atalhos e sessão. Já persistem tema, densidade, zoom, colunas, favoritos, efeitos e painéis. Testar arquivo indisponível para escrita.
- [ ] **Implementar restauração de sessão** com abas, pasta ativa e rolagem. Reiniciar após remover uma pasta ou desconectar um disco.
- [ ] **Implementar acessibilidade** com foco visível, ordem de Tab, nomes acessíveis, dicas e alto contraste. Completar uma cópia usando apenas teclado e testar com leitor de tela.
- [x] **Detectar volumes montados** por mountinfo e sinalizar removíveis. Testes com montagens simuladas e nomes com espaços em `volumes.rs`.
- [ ] **Completar volumes** com espaço livre, montagem e ejeção. Remover um dispositivo real enquanto a pasta estiver aberta e verificar a recuperação.

## P2 · Produtividade e recursos da referência

- [ ] **Completar abas arrastáveis e janelas independentes**. Reordenar, destacar, reunir e reabrir abas fechadas mantendo histórico e rolagem.
- [ ] **Completar testes de dois painéis** com divisor ajustável e foco independente. Copiar entre painéis, inverter lados e fechar um deles durante uma leitura.
- [x] **DirectLook de áudio e vídeo** com controles, miniatura de vídeo e reprodução no GPUI. Testar sincronização em vídeos longos e saída em equipamentos de áudio reais antes da distribuição.
- [x] **PDF** com miniatura, paginação e zoom. Testes com duas páginas de proporções distintas.
- [x] **Imagens e fontes** com zoom, arraste, slides, SVG, EXIF e amostra tipográfica. Teste GPUI de atalhos, avanço automático e fechamento.
- [x] **Texto** com destaque de sintaxe e Markdown básico. Testar Unicode e preservação do código.
- [x] **Windows x64 experimental**. Compilação cruzada com shaders Direct3D 11, monitoramento de pastas, unidades, idioma do sistema, lixeira interna e cópia com verificação. Testes de cópia, conflito e restauração executados pelo Wine.
- [ ] **Windows nativo**. Validar janela, atalhos, DPI, áudio e prévias em máquina real. Integrar clipboard de arquivos e lixeira do sistema. Testar transferências entre volumes e preservação de metadados NTFS.
- [ ] **Portabilidade**. Validar em Windows e macOS a descoberta dos leitores opcionais, caminhos Unicode, ausência de ferramentas e encerramento dos processos. Adaptar monitoramento, lixeira, volumes e demais APIs específicas do Linux.
- [ ] **Estender a prévia rápida com Espaço** a arquivos compactados.
- [ ] **Implementar painel lateral de prévia**. Já existe cache limitado de imagens. Validar invalidação após alteração externa e arquivos corrompidos ou muito grandes.
- [x] **Etapa 6 · Navegar e extrair** ZIP, 7Z, RAR, TAR, TAR.GZ, TAR.ZST e ISO 9660. As amostras em `tests/archives.zip` cobrem listagem, leitura e extração parcial dos sete formatos.
- [x] **Extrair a seleção por arraste** para um destino no Rustfiles. Teste GPUI com ZIP e painel duplo.
- [x] **Criar ZIP** com progresso, senha opcional e verificação antes de publicar. Cobrir Unicode, pastas vazias, senha incorreta, colisões e dados corrompidos.
- [x] **Verificar a integridade sob demanda** e rejeitar caminhos absolutos, travessia, links, dispositivos e expansão acima dos limites. Testar limpeza após falhas.
- [ ] **Ampliar compatibilidade** com 7Z e RAR protegidos, volumes múltiplos, outros métodos de compressão e edição de pacotes existentes. Validar o fluxo em Windows e macOS nativos.
- [ ] **Integrar compactados à fila** com cancelamento, histórico e recuperação após interrupção. Medir primeira abertura e navegação em pacotes grandes.
- [ ] **Validar personalização na paleta de comandos** com Ctrl+Shift+P e atalhos configuráveis. Reutilizar as ações da interface e detectar teclas duplicadas.
- [ ] **Implementar etiquetas coloridas** com nomes e filtros. Testar persistência após renomear, mover e reiniciar.
- [ ] **Completar renomeação em lote** com prévia, numeração e substituição. Testar colisões, troca de nomes entre dois arquivos e desfazer parcial.
- [ ] **Implementar coluna Git** para itens modificados, novos, ignorados e em conflito. Testar repositório grande, submódulos e pasta fora do Git.
- [ ] **Implementar reunião de subpastas em um nível** com prévia e mapa de origens. Resolver nomes repetidos e validar restauração da árvore com Ctrl+Z.
- [ ] **Implementar conversão pelo menu de contexto e menu radial** com botão do meio. Definir combinações suportadas para imagens, áudio, vídeo, documentos, planilhas e compactados. Conferir saída e preservação do original.
- [ ] **Validar SMB e SFTP em servidores reais**. Cobrir latência, reconexão, autenticação cancelada e limitações de escrita do GVfs.

## P3 · Integrações por plataforma

- [x] **Gerenciador padrão no Linux**. Associação por usuário e restauração de `inode/directory` verificadas com perfil XDG descartável. [Guia Linux](docs/LINUX.md).
- [x] **Sway e Hyprland**. Identificador de janela e exemplos de Super+E em Sway, Lua e Hyprlang. Validar os atalhos em sessões reais.
- [x] **Dispositivos e rede**. Indicadores de capacidade, montagem e desmontagem USB por UDisks, acesso SMB, SFTP e MTP via GVfs.
- [x] **Abrir com e notificações**. Seletor do desktop via GIO e notificações GPUI configuráveis para transferências e compactados.
- [x] **Empacotamento Linux**. Lançador portátil com perfil próprio, pacote de release e PKGBUILD para a árvore local.
- [ ] **Testar hardware e integração real**. Usar pendrive, dispositivo ocupado, Android bloqueado e desbloqueado, sessão sem agente Polkit e servidor de notificações indisponível.
- [ ] **Investigar portabilidade para Windows**. Isolar cp, gio, xdg-open e operações Unix. Testar unidades, caminhos UNC, nomes reservados e arquivos bloqueados.
- [ ] **Investigar integração com Explorer** para pastas, Este Computador, Lixeira e Win+E. Documentar limites por versão e testar reversão.
- [x] **Portal experimental Abrir e Salvar**. Seletor GPUI e ponte D-Bus para OpenFile, SaveFile e SaveFiles. Testes de protocolo em sessão isolada.
- [ ] **Completar o portal** com filtros, opções, modalidade e validação no navegador e em aplicativos Flatpak.
- [ ] **Investigar alternância GPU/CPU** sob carga. Medir tempo por quadro, consumo e cintilação. Confirmar preservação de foco, rolagem e seleção.
- [ ] **Projetar complementos opcionais** com instalação explícita, permissões e remoção. Testar falha de inicialização, incompatibilidade e recuperação com complementos desativados.
- [ ] **Investigar dock, menu Iniciar e área de trabalho próprios** em ambiente isolado. Manter o recurso experimental desativado por padrão e validar a volta ao desktop original.

## Verificação antes de entregar uma versão

- [ ] Executar os comandos abaixo na raiz. O teste ignorado de diretório grande cria e remove 50 mil entradas temporárias.
- [ ] Revisar os PNGs e executar os fluxos de teclado, mouse, área de transferência e lixeira em sessão gráfica real.
- [ ] Registrar falhas reproduzíveis com versão, passos, resultado esperado e observado. Acrescentar teste de regressão para cada perda de dados ou erro de navegação corrigido.
- [ ] Atualizar README, atalhos, limitações e resultados de desempenho conforme a entrega.

~~~sh
bash tools/check.sh --ui
cargo run --release --features screenshot -- --screenshot 1280x720 .
~~~

Sem sessão gráfica, omita `--ui`. Para comparar execuções, consulte o [guia de desempenho](README.md#testes-automatizados-e-desempenho).
