# Critérios de aceitação e plano incremental
1. Fundação: tokens centralizados, fontes/ícones consistentes, dark/light/system e fallback opaco; nenhuma cor hardcoded em componentes de negócio.
2. Estrutura: sete regiões, abas independentes, breadcrumb editável, sidebar, toolbar, tabela com fixture da referência, seleção e status.
3. Interações: atalhos, menus/submenus sem clipping, drag/drop, resize, operações assíncronas, conflitos e erros.
4. Liquid Glass: materiais compartilhados, blur apenas no backdrop, refração sutil, highlights, controles de intensidade e qualidade; texto sempre nítido.
5. Polimento: virtualização, thumbnails, acessibilidade, compatibilidade, animações e profiling.

## Checklist verificável
- [ ] Capturas dark/light e sem vidro comparadas à referência; diferenças justificadas.
- [ ] Testar larguras 480, 600, 760, 1000, 1200, 1440, 1920 e alturas pequenas; sem overlap; Settings permanece acessível.
- [ ] Testar DPI 100/150/200%, teclado, foco, contraste e redução de movimento/transparência.
- [ ] Abas preservam estado; histórico desabilita corretamente; breadcrumb e busca cancelável funcionam.
- [ ] Seleção simples/múltipla/intervalo, sort natural, colunas, views e menus contextuais.
- [ ] Diretórios grandes (100 mil entradas), scroll virtualizado, I/O não bloqueia, cancelamento e cache de tamanho.
- [ ] Operações continuam ao trocar aba; conflitos, exclusão permanente, permissões e erros tratados.
- [ ] Testar fallback em compositor sem blur e janela inativa/maximizada; medir frame time e idle.
- [ ] Documentar limitações e decisões não especificadas; não alegar compatibilidade não testada.
