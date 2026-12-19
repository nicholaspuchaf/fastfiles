//! Constrói intervalos de estilo em bytes UTF-8 fora da thread de desenho.
use gpui::{div, prelude::*, px, rgb, FontStyle, FontWeight, HighlightStyle, StyledText};
use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use std::{ops::Range, sync::OnceLock};
use syntect::{
    easy::HighlightLines, highlighting::ThemeSet, parsing::SyntaxSet, util::LinesWithEndings,
};

#[derive(Default)]
pub(super) struct Document {
    text: String,
    styles: Vec<(Range<usize>, HighlightStyle)>,
    code: bool,
}
impl Document {
    pub(super) fn view(&self) -> impl IntoElement {
        div()
            .id("formatted")
            .size_full()
            .overflow_scroll()
            .rounded_lg()
            .bg(rgb(0x19212d))
            .text_color(rgb(0xdde5ef))
            .p_4()
            .line_height(px(23.))
            .when(self.code, |d| {
                d.font_family("monospace").whitespace_nowrap()
            })
            .child(StyledText::new(self.text.clone()).with_highlights(self.styles.clone()))
    }
    fn add(&mut self, s: &str, style: HighlightStyle) {
        let start = self.text.len();
        self.text.push_str(s);
        if !s.is_empty() {
            self.styles.push((start..self.text.len(), style))
        }
    }
}
pub(super) fn parse(text: &str, ext: &str) -> Option<Document> {
    if matches!(ext, "md" | "markdown") {
        return Some(markdown(text));
    }
    if ext.is_empty() || ext == "txt" || text.lines().any(|line| line.len() > 1024) {
        return None;
    }
    static SYNTAX: OnceLock<SyntaxSet> = OnceLock::new();
    static THEMES: OnceLock<ThemeSet> = OnceLock::new();
    let set = SYNTAX.get_or_init(SyntaxSet::load_defaults_newlines);
    let syntax = set.find_syntax_by_extension(ext)?;
    let theme = THEMES
        .get_or_init(ThemeSet::load_defaults)
        .themes
        .get("base16-ocean.dark")?;
    let mut parser = HighlightLines::new(syntax, theme);
    let mut doc = Document {
        code: true,
        ..Default::default()
    };
    for line in LinesWithEndings::from(text) {
        for (style, fragment) in parser.highlight_line(line, set).ok()? {
            let c = style.foreground;
            doc.add(
                fragment,
                HighlightStyle {
                    color: Some(rgb(u32::from_be_bytes([0, c.r, c.g, c.b])).into()),
                    ..Default::default()
                },
            );
        }
    }
    Some(doc)
}

fn markdown(text: &str) -> Document {
    let mut doc = Document::default();
    let (mut heading, mut bold, mut italic, mut code, mut link) =
        (false, false, false, false, false);
    for event in Parser::new(text) {
        match event {
            Event::Start(Tag::Heading { .. }) => heading = true,
            Event::End(TagEnd::Heading(_)) => {
                heading = false;
                doc.text.push_str("\n\n")
            }
            Event::Start(Tag::Strong) => bold = true,
            Event::End(TagEnd::Strong) => bold = false,
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Start(Tag::Link { .. }) => link = true,
            Event::End(TagEnd::Link) => link = false,
            Event::Start(Tag::CodeBlock(_)) => code = true,
            Event::End(TagEnd::CodeBlock) => {
                code = false;
                doc.text.push('\n')
            }
            Event::Start(Tag::Item) => doc.text.push_str("  •  "),
            Event::Start(Tag::BlockQuote(_)) => doc.text.push_str("┃  "),
            Event::End(TagEnd::Paragraph) => doc.text.push_str("\n\n"),
            Event::SoftBreak | Event::HardBreak | Event::End(TagEnd::Item) => doc.text.push('\n'),
            Event::Rule => doc.text.push_str("──────────────\n"),
            Event::Code(ref s) | Event::Text(ref s) => {
                let color = if code || matches!(event, Event::Code(_)) {
                    0x90dfbc
                } else if heading || link {
                    0x93beff
                } else {
                    0xdde5ef
                };
                doc.add(
                    s,
                    HighlightStyle {
                        color: Some(rgb(color).into()),
                        font_weight: (heading || bold).then_some(FontWeight::BOLD),
                        font_style: italic.then_some(FontStyle::Italic),
                        ..Default::default()
                    },
                );
            }
            _ => {}
        }
    }
    doc
}

#[test]
fn formats_unicode_and_preserves_source() {
    let doc = markdown("# Olá\n\n- **Teste** [link](https://example.org)");
    assert_eq!(doc.text.trim(), "Olá\n\n  •  Teste link");
    let source = "fn main() { println!(\"olá\"); }";
    let doc = parse(source, "rs").unwrap();
    assert_eq!(doc.text, source);
    assert!(doc.styles.len() > 2);
}
