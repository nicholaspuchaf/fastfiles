# Arquitetura e performance
Avaliar stack existente antes de decidir. Tauri+Svelte alta personalização via CSS, WebView; GPUI renderização customizada; Iced shaders; Slint depende renderer; egui custom; GTK4 depende plataforma; wgpu puro controle máximo e maior custo. Suporte efetivo a blur/refração deve ser validado por protótipo, não presumido.
Camadas: UI Components → Design System → Application State → Application Services → Rust Core → Platform Abstraction. Estado de navegação/seleção/abas/settings separado de filesystem, watchers, permissões, search, thumbnails e operações. I/O fora da thread UI, cancelamento, resultados incrementais e proteção contra respostas obsoletas ao trocar diretório. Virtualizar Details e Grid: renderizar viewport + pequeno buffer, não 100 mil widgets. Cache de thumbnails e materiais; compartilhar backdrop; evitar redraw contínuo em idle.
Metas não medidas: 60 FPS estáveis (16.67 ms), 120/144 quando viável (8.33/6.94 ms); feedback próximo frame; pasta local pequena ideal <100 ms; menu sem I/O bloqueante; CPU idle próxima de zero. Medir em hardware e diretórios definidos; não prometer valores universais.
## Estrutura sugerida
```
ui/
  design_system/{colors,typography,spacing,icons,themes,materials,animations}
  components/{glass_surface,glass_button,icon_button,dropdown,context_menu,tooltip,scrollbar,modal,splitter}
  layout/{title_bar,tab_bar,navigation_bar,sidebar,toolbar,content_area,details_panel,status_bar}
  explorer/{file_item,file_icon,file_table,file_grid,folder_tree,breadcrumb,search,selection}
  screens/{home,explorer,settings,recycle_bin,operations}
```
```rust
pub struct DesignTokens {
    pub colors: ColorTokens,
    pub typography: TypographyTokens,
    pub spacing: SpacingTokens,
    pub radius: RadiusTokens,
    pub motion: MotionTokens,
    pub materials: MaterialTokens,
}
pub struct GlassMaterial {
    pub blur_radius: f32,
    pub tint_opacity: f32,
    pub refraction_strength: f32,
    pub edge_highlight: f32,
    pub saturation: f32,
    pub shadow_opacity: f32,
}
pub enum MaterialType { Window, Navigation, Control, Floating, Modal, Selection, Content }
```
Esboço conceitual, tipos auxiliares a definir. Componentes solicitam material por token, não implementam shaders individuais. Windows/Linux/macOS: abstrair diferenças de clipboard, lixeira, permissões, paths, ícones e window chrome. Validar suporte real por plataforma.
