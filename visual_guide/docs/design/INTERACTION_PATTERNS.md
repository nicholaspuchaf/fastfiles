# Interações e feedback
Clique simples seleciona; duplo abre; Ctrl+click alterna; Shift+click intervalo; Ctrl+A todos; clique vazio limpa; drag vazio retângulo; setas movem foco; Shift+setas expande; Enter abre; F2 renomeia; Esc cancela. Foco distinto da seleção. Drag/drop arquivos com feedback de destino e operação; não executar ação inválida. Menus navegáveis por setas/Enter/Esc, tooltip em controles sem texto. Estados normal, hover, pressed, selected, focused, disabled. Operações de arquivo assíncronas continuam entre abas e diretórios. Gerenciador global: origem/destino, percentual, bytes, velocidade, restantes, ETA, pausa/cancelamento quando suportados. Exemplo ilustrativo: Projects → Backup, 64%, 1.28/2 GB, 84 MB/s, 24 restantes, 9 s. Exclusão permanente exige confirmação; conflitos substituir/ignorar/manter ambos/aplicar a todos. Erros claros e recuperação possível.
|Animação|ms|
|---|---|
|Hover|80–120|
|Pressed|60–90|
|Seleção|80–120|
|Menu abrir|120–160|
|Menu fechar|80–120|
|Submenu|100–140|
|Sidebar|180–220|
|Preview|180–240|
|Nova aba|140–180|
|Tema|200–300|
|Modal|160–220|
|Tooltip delay|500–700|
Curva cubic-bezier(0.2,0.8,0.2,1); menu fade + escala 0.98→1.0. Não bloquear input nem animar navegação demoradamente. Respeitar reduced motion. Atalhos específicos adicionais em COMPONENTS.md.
