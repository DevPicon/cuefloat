use crate::markdown::Block;
use eframe::egui::{self, text::LayoutJob, Align, Color32, Galley, Painter, Pos2, Rect, Stroke};
use pulldown_cmark::Alignment;
use std::sync::Arc;

#[derive(Default)]
pub struct ReaderLayout {
    text: Vec<(Pos2, Arc<Galley>, Option<Rect>)>,
    borders: Vec<Rect>,
    pub lines: Vec<(f32, f32)>,
    pub height: f32,
}

fn layout_text(
    ui: &egui::Ui,
    template: &LayoutJob,
    size: f32,
    width: f32,
    compact: bool,
    align: Align,
) -> Arc<Galley> {
    let mut job = template.clone();
    job.wrap.max_width = width.max(1.0);
    job.halign = align;
    for section in &mut job.sections {
        section.format.font_id.size = size
            * if compact {
                1.0
            } else {
                section.format.font_id.size
            };
    }
    ui.fonts(|fonts| fonts.layout_job(job))
}

impl ReaderLayout {
    pub fn paragraph(&mut self, galley: Arc<Galley>) {
        for row in &galley.rows {
            self.lines
                .push((self.height + row.rect.top(), row.rect.height()));
        }
        self.text
            .push((egui::pos2(0.0, self.height), galley.clone(), None));
        self.height += galley.size().y;
    }

    pub fn formatted(
        ui: &egui::Ui,
        blocks: &[Block],
        size: f32,
        width: f32,
        compact: bool,
    ) -> Self {
        let mut page = Self::default();
        for block in blocks {
            if page.height > 0.0 {
                page.height += size * 0.45;
            }
            match block {
                Block::Text(job) => {
                    page.paragraph(layout_text(ui, job, size, width, compact, Align::LEFT))
                }
                Block::Table { alignment, rows } => {
                    let column_width = width / alignment.len().max(1) as f32;
                    let padding = (size * 0.2).min(column_width * 0.1);
                    let line_height = ui.fonts(|f| f.row_height(&egui::FontId::proportional(size)));
                    for row in rows {
                        let mut row_height = line_height;
                        let start = page.text.len();
                        let mut line_offsets = Vec::new();
                        for (col, cell) in row.iter().enumerate() {
                            let align = match alignment[col] {
                                Alignment::Center => Align::Center,
                                Alignment::Right => Align::RIGHT,
                                _ => Align::LEFT,
                            };
                            let left = col as f32 * column_width;
                            let inner_width = column_width - 2.0 * padding;
                            let x = left + padding + align.to_factor() * inner_width;
                            let y = page.height + padding;
                            let galley = layout_text(ui, cell, size, inner_width, compact, align);
                            row_height = row_height.max(galley.size().y);
                            for line in &galley.rows {
                                line_offsets.push((y + line.rect.top(), line.rect.height()));
                            }
                            page.text.push((egui::pos2(x, y), galley, None));
                        }
                        let height = row_height + 2.0 * padding;
                        for (col, (_, _, clip)) in page.text[start..].iter_mut().enumerate() {
                            let bounds = Rect::from_min_size(
                                egui::pos2(col as f32 * column_width, page.height),
                                egui::vec2(column_width, height),
                            );
                            *clip = Some(bounds);
                            page.borders.push(bounds);
                        }
                        line_offsets.sort_by(|a, b| a.0.total_cmp(&b.0));
                        line_offsets.dedup_by(|a, b| (a.0 - b.0).abs() < 0.5);
                        page.lines.extend(line_offsets);
                        page.height += height;
                    }
                }
            }
        }
        page
    }

    pub fn paint(self, painter: &Painter, origin: Pos2) {
        for border in self.borders {
            let rect = border.translate(origin.to_vec2());
            if painter.clip_rect().intersects(rect) {
                painter.rect_stroke(
                    rect,
                    0,
                    Stroke::new(1.0_f32, Color32::from_gray(125)),
                    egui::StrokeKind::Inside,
                );
            }
        }
        for (pos, galley, cell) in self.text {
            let pos = origin + pos.to_vec2();
            if painter
                .clip_rect()
                .intersects(galley.rect.translate(pos.to_vec2()))
            {
                if let Some(rect) = cell {
                    painter
                        .with_clip_rect(rect.translate(origin.to_vec2()))
                        .galley(pos, galley, Color32::WHITE);
                } else {
                    painter.galley(pos, galley, Color32::WHITE);
                }
            }
        }
    }
}
