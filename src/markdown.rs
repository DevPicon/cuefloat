use eframe::egui::{self, text::LayoutJob, Color32, FontFamily, FontId, Stroke, TextFormat};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub(crate) const BOLD: &str = "CueFloat Bold";

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut family = fonts.families[&FontFamily::Proportional].clone();
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Supplemental/Arial Bold.ttf") {
        fonts
            .font_data
            .insert(BOLD.into(), egui::FontData::from_owned(bytes).into());
        family.insert(0, BOLD.into());
    }
    fonts.families.insert(FontFamily::Name(BOLD.into()), family);
    ctx.set_fonts(fonts);
}

// Store relative font sizes so the same parsed script follows the reading-size slider.
pub enum Block {
    Text(LayoutJob),
    Table {
        alignment: Vec<pulldown_cmark::Alignment>,
        rows: Vec<Vec<LayoutJob>>,
    },
}

pub fn parse(source: &str) -> Option<Vec<Block>> {
    let mut blocks = Vec::new();
    let mut columns = Vec::new();
    let mut rows: Vec<Vec<LayoutJob>> = Vec::new();
    let mut cells = Vec::new();
    let base = TextFormat {
        font_id: FontId::proportional(1.0),
        color: Color32::WHITE,
        ..Default::default()
    };
    let mut style = base.clone();
    let mut stack = Vec::new();
    let mut lists = Vec::new();
    let mut job = LayoutJob::default();
    let mut marked = false;
    let mut gap = 0;
    for event in Parser::new_ext(
        source,
        Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS | Options::ENABLE_TABLES,
    ) {
        let text = match event {
            Event::Start(tag) => {
                stack.push(style.clone());
                match tag {
                    Tag::Table(alignment) => {
                        marked = true;
                        if !job.text.is_empty() {
                            blocks.push(Block::Text(std::mem::take(&mut job)));
                        }
                        columns = alignment;
                        gap = 0;
                    }
                    Tag::TableHead => style.font_id.family = FontFamily::Name(BOLD.into()),
                    Tag::Heading { .. } | Tag::Strong => {
                        marked = true;
                        style.font_id.family = FontFamily::Name(BOLD.into());
                        if matches!(tag, Tag::Heading { .. }) {
                            style.font_id.size = 1.2;
                        }
                    }
                    Tag::Emphasis => {
                        marked = true;
                        style.italics = true;
                    }
                    Tag::Strikethrough => {
                        marked = true;
                        style.strikethrough = Stroke::new(1.0_f32, Color32::WHITE);
                    }
                    Tag::Link { .. } => {
                        marked = true;
                        style.underline = Stroke::new(1.0_f32, Color32::LIGHT_BLUE);
                    }
                    Tag::CodeBlock(_) => {
                        marked = true;
                        style.font_id.family = FontFamily::Monospace;
                    }
                    Tag::List(start) => {
                        marked = true;
                        lists.push(start);
                    }
                    Tag::BlockQuote(_) => {
                        marked = true;
                        style.italics = true;
                    }
                    Tag::Image { .. } => {
                        marked = true;
                    }
                    Tag::Item => {
                        let mut prefix = "  ".repeat(lists.len().saturating_sub(1));
                        if let Some(Some(number)) = lists.last_mut() {
                            prefix.push_str(&format!("{number}. "));
                            *number += 1;
                        } else {
                            prefix.push_str("• ");
                        }
                        append(&mut job, &mut gap, &prefix, &style);
                    }
                    _ => {}
                }
                continue;
            }
            Event::End(tag) => {
                style = stack.pop().expect("balanced Markdown tags");
                match tag {
                    TagEnd::TableCell => {
                        cells.push(std::mem::take(&mut job));
                        gap = 0;
                    }
                    TagEnd::TableHead | TagEnd::TableRow => rows.push(std::mem::take(&mut cells)),
                    TagEnd::Table => blocks.push(Block::Table {
                        alignment: std::mem::take(&mut columns),
                        rows: std::mem::take(&mut rows),
                    }),
                    TagEnd::List(_) => {
                        lists.pop();
                        gap = if lists.is_empty() { 2 } else { 1 };
                    }
                    TagEnd::Item => gap = 1,
                    TagEnd::Heading(_)
                    | TagEnd::Paragraph
                    | TagEnd::CodeBlock
                    | TagEnd::BlockQuote(_) => gap = 2,
                    _ => {}
                }
                continue;
            }
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) => t,
            Event::Code(t) => {
                marked = true;
                let mut code = style.clone();
                code.font_id.family = FontFamily::Monospace;
                append(&mut job, &mut gap, &t, &code);
                continue;
            }
            Event::SoftBreak | Event::HardBreak => "\n".into(),
            Event::Rule => {
                marked = true;
                append(&mut job, &mut gap, "────", &style);
                gap = 2;
                continue;
            }
            Event::TaskListMarker(checked) => {
                if checked {
                    "[x] ".into()
                } else {
                    "[ ] ".into()
                }
            }
            _ => continue,
        };
        append(&mut job, &mut gap, &text, &style);
    }
    if !job.text.is_empty() {
        blocks.push(Block::Text(job));
    }
    marked.then_some(blocks)
}

fn append(job: &mut LayoutJob, gap: &mut usize, text: &str, style: &TextFormat) {
    if !job.text.is_empty() {
        let existing = job.text.chars().rev().take_while(|&c| c == '\n').count();
        for _ in existing..*gap {
            job.append("\n", 0.0, style.clone());
        }
    }
    *gap = 0;
    job.append(text, 0.0, style.clone());
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinguishes_literal_text_and_formats_script() {
        assert!(parse("Hola, mundo!\nPrecio: 2 * 3\nmi_guion").is_none());
        let blocks =
            parse("# Título\n\n**Hola** *mundo*\n\n3. uno\n4. dos\n\n[web](https://picon.dev)")
                .unwrap();
        let [Block::Text(job)] = blocks.as_slice() else {
            panic!("expected text")
        };
        assert_eq!(job.text, "Título\n\nHola mundo\n\n3. uno\n4. dos\n\nweb");
        assert!(job.sections.iter().any(|s| s.format.italics));
        assert!(job
            .sections
            .iter()
            .any(|s| s.format.font_id.family == FontFamily::Name(BOLD.into())));
    }
}
