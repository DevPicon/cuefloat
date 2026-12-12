mod html_paste;
mod instances;
mod language;
use language::Language;
mod markdown;
mod outline;
mod playback;
mod preferences;
mod reader_layout;
mod resize_grip;
mod restart;
mod settings_menu;
use eframe::egui::{self, Color32, FontId, Frame, RichText, Slider, TextEdit};
use playback::Playback;
use std::time::{Duration, Instant};
use std::{io::Write, os::unix::net::UnixStream};

struct Prompter {
    language: Language,
    script: String,
    editing: bool,
    plain_override: bool,
    is_outline: bool,
    formatted: Option<Vec<markdown::Block>>,
    speed: f32,
    text_size: f32,
    expanded_size: Option<egui::Vec2>,
    opacity: u8,
    protected: bool,
    multiple: bool,
    restart_channel: Option<UnixStream>,
    player: Playback,
    last_frame: Instant,
}

impl Default for Prompter {
    fn default() -> Self {
        Self {
            language: Language::load(),
            script: String::new(),
            editing: true,
            plain_override: false,
            is_outline: false,
            formatted: None,
            speed: 44.0,
            text_size: 29.0,
            expanded_size: None,
            opacity: 210,
            protected: preferences::protection(preferences::DOMAIN),
            multiple: preferences::multiple(),
            restart_channel: None,
            player: Playback::default(),
            last_frame: Instant::now(),
        }
    }
}

impl Prompter {
    fn refresh_format(&mut self) {
        self.formatted = markdown::parse(&self.script);
        self.is_outline = false;
        if self.formatted.is_none() {
            self.formatted =
                outline::parse(&self.script).map(|job| vec![markdown::Block::Text(job)]);
            self.is_outline = self.formatted.is_some();
        }
        if self.script.trim().is_empty() {
            self.plain_override = false;
        }
    }

    fn reader(&mut self, ui: &mut egui::Ui, elapsed: f32) {
        let bounds = ui.available_rect_before_wrap();
        let compact = self.expanded_size.is_some();
        let font = FontId::proportional(self.text_size);
        let width = bounds.width().max(1.0);
        let page = if let Some(blocks) = self.formatted.as_ref().filter(|_| !self.plain_override) {
            reader_layout::ReaderLayout::formatted(ui, blocks, self.text_size, width, compact)
        } else {
            let text = if self.editing && self.script.is_empty() {
                self.language.labels().placeholder.to_owned()
            } else {
                self.script.clone()
            };
            let mut page = reader_layout::ReaderLayout::default();
            page.paragraph(ui.painter().layout(text, font, Color32::WHITE, width));
            page
        };
        let last_line = page.lines.last().map_or(0.0, |line| line.0);
        let page_limit = (page.height - bounds.height()).max(0.0);
        // After expanding near the end, finish from the current line without rewinding.
        let limit = if compact || self.player.position > page_limit {
            last_line
        } else {
            page_limit
        };
        if !self.player.playing && ui.rect_contains_pointer(bounds) {
            let scroll = ui.input(|i| i.smooth_scroll_delta.y);
            self.player.position = (self.player.position - scroll).clamp(0.0, limit);
        }
        self.player.advance(elapsed, self.speed, limit);
        let mut clip = bounds;
        let mut offset = self.player.position;
        if compact {
            if let Some(&(top, height)) = page
                .lines
                .iter()
                .rev()
                .find(|line| line.0 <= offset)
                .or(page.lines.first())
            {
                offset = top;
                clip.max.y = clip.min.y + height;
            }
        }
        page.paint(
            &ui.painter().with_clip_rect(clip),
            bounds.min - egui::vec2(0.0, offset),
        );
        if self.player.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
        }
    }
}

impl Prompter {
    fn settings(&mut self, ctx: &egui::Context) {
        if settings_menu::take_request() {
            self.multiple = preferences::multiple();
            settings_menu::show(self);
        }
        for (key, value) in settings_menu::changes() {
            let enabled = value != 0.0;
            match key.as_str() {
                "language" => {
                    if let Some(language) = Language::ALL.get(value as usize) {
                        self.language = *language;
                        self.language.save();
                        resize_grip::set_title(self.language.labels().resize);
                        settings_menu::install(ctx, &self.language.labels());
                        settings_menu::show(self);
                    }
                }
                "speed" => self.speed = value as f32,
                "text_size" => {
                    self.text_size = value as f32;
                    if let Some(expanded) = self.expanded_size {
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                            expanded.x,
                            self.compact_height(ctx),
                        )));
                    }
                }
                "background" => self.set_opacity_percent(value as u8),
                "multiple"
                    if preferences::save_bool(
                        preferences::DOMAIN,
                        preferences::MULTIPLE,
                        enabled,
                    ) =>
                {
                    self.multiple = enabled
                }
                "protection" if enabled => match restart::relaunch(self) {
                    Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(_) => settings_menu::error(self.language.labels().restart_error),
                },
                "protection" if preferences::save_protection(preferences::DOMAIN, false) => {
                    self.protected = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::ContentProtected(false));
                }
                _ => {
                    settings_menu::show(self);
                    settings_menu::error(self.language.labels().save_error);
                }
            }
            ctx.request_repaint();
        }
    }

    fn opacity_percent(&self) -> u8 {
        (f32::from(self.opacity) * 100.0 / 255.0).round() as u8
    }

    fn set_opacity_percent(&mut self, percent: u8) {
        self.opacity = (f32::from(percent) * 255.0 / 100.0).round() as u8;
    }

    fn show(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let mut elapsed = now.duration_since(self.last_frame).as_secs_f32();
        self.last_frame = now;
        let compact = self.expanded_size.is_some();
        let labels = self.language.labels();
        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(Color32::from_black_alpha(self.opacity))
                    .corner_radius(egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 24,
                        se: 24,
                    })
                    .inner_margin(12),
            )
            .show(ctx, |ui| {
                let area = ui.max_rect();
                let button = egui::vec2(34.0, 28.0);
                if self.collapse_control(ui, area, button) {
                    return;
                }
                self.transport(ui, area, button, compact, &mut elapsed);
                if !compact {
                    let gear = egui::Rect::from_min_size(
                        egui::pos2(area.left(), area.bottom() - button.y),
                        button,
                    );
                    let response = ui
                        .put(gear, egui::Button::new("⚙"))
                        .on_hover_text(labels.quick);
                    let popup = ui.make_persistent_id("quick-settings");
                    if response.clicked() {
                        ui.memory_mut(|m| m.toggle_popup(popup));
                    }
                    egui::popup_above_or_below_widget(
                        ui,
                        popup,
                        &response,
                        egui::AboveOrBelow::Above,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                            ui.set_min_width(240.0);
                            self.reading_settings(ui);
                        },
                    );

                    if !self.player.playing && !self.script.is_empty() {
                        let header = egui::Rect::from_min_max(
                            area.min,
                            egui::pos2(area.right() - 40.0, area.top() + button.y),
                        );
                        let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(header));
                        bar.horizontal(|ui| {
                            let action = if self.editing {
                                labels.preview
                            } else {
                                labels.edit
                            };
                            if ui.button(action).clicked() {
                                self.player.reset();
                                self.editing = !self.editing;
                            }
                            if self.formatted.is_some() || self.plain_override {
                                ui.separator();
                                let previous = self.plain_override;
                                let format = if self.is_outline {
                                    labels.outline
                                } else {
                                    "Markdown"
                                };
                                ui.selectable_value(&mut self.plain_override, false, format);
                                ui.selectable_value(&mut self.plain_override, true, labels.plain);
                                if previous != self.plain_override {
                                    self.player.reset();
                                }
                            }
                        });
                    }
                }
                let content = egui::Rect::from_min_max(
                    area.min + egui::vec2(0.0, 32.0),
                    egui::pos2(
                        area.right(),
                        if compact {
                            area.bottom()
                        } else {
                            area.bottom() - 34.0
                        },
                    ),
                );
                let mut body = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("script-body")
                        .max_rect(content),
                );
                body.set_clip_rect(content);
                if self.editing && !compact {
                    egui::ScrollArea::vertical().show(&mut body, |ui| {
                        let response = ui.add(
                            TextEdit::multiline(&mut self.script)
                                .id(html_paste::editor_id())
                                .frame(false)
                                .font(FontId::proportional(self.text_size))
                                .text_color(Color32::WHITE)
                                .desired_width(f32::INFINITY)
                                .desired_rows(8)
                                .hint_text(
                                    RichText::new(labels.placeholder).color(Color32::LIGHT_GRAY),
                                ),
                        );
                        if response.changed() {
                            self.refresh_format();
                        }
                    });
                } else {
                    self.reader(&mut body, elapsed);
                }
            });
    }

    fn collapse_control(
        &mut self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        button: egui::Vec2,
    ) -> bool {
        let ctx = ui.ctx().clone();
        let compact = self.expanded_size.is_some();
        let labels = self.language.labels();
        let top = area.top();
        let fold = egui::Rect::from_min_size(egui::pos2(area.right() - button.x, top), button);
        let action = if compact {
            labels.restore
        } else {
            labels.collapse
        };
        let toggle = ui.put(fold, egui::Button::new("")).on_hover_text(action);
        toggle.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, action));
        let c = fold.center();
        let direction = if compact { 1.0 } else { -1.0 };
        ui.painter().add(egui::Shape::line(
            vec![
                c + egui::vec2(-6.0, -3.0 * direction),
                c + egui::vec2(0.0, 3.0 * direction),
                c + egui::vec2(6.0, -3.0 * direction),
            ],
            egui::Stroke::new(2.0_f32, ui.visuals().text_color()),
        ));
        if toggle.clicked() {
            let size = self.expanded_size.take();
            let target = if let Some(original) = size {
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
                    360.0, 190.0,
                )));
                original
            } else {
                let original = ctx.screen_rect().size();
                self.expanded_size = Some(original);
                ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(360.0, 60.0)));
                egui::vec2(original.x, self.compact_height(ui.ctx()))
            };
            resize_grip::set_hidden(self.expanded_size.is_some());
            ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(
                self.expanded_size.is_none(),
            ));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(target));
            ctx.request_repaint();
            return true;
        }
        false
    }

    fn transport(
        &mut self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        button: egui::Vec2,
        compact: bool,
        elapsed: &mut f32,
    ) {
        let top = area.top();
        let labels = self.language.labels();
        let y = if compact {
            top + button.y / 2.0
        } else {
            area.bottom() - button.y / 2.0
        };
        let center = egui::pos2(area.center().x, y);
        let (icon, action) = if self.player.playing {
            ("⏸", labels.pause)
        } else {
            ("▶", labels.play)
        };
        let play = egui::Rect::from_center_size(center - egui::vec2(20.0, 0.0), button);
        let stop = play.translate(egui::vec2(40.0, 0.0));
        let mut control = ui.new_child(egui::UiBuilder::new().max_rect(play));
        control.add_enabled_ui(!self.script.trim().is_empty(), |ui| {
            if ui
                .put(play, egui::Button::new(icon))
                .on_hover_text(action)
                .clicked()
            {
                self.editing = false;
                if !self.player.playing && self.player.at_end() {
                    self.player.position = 0.0;
                }
                self.player.playing = !self.player.playing;
                *elapsed = 0.0;
            }
        });
        if ui
            .put(stop, egui::Button::new("■"))
            .on_hover_text(labels.stop)
            .clicked()
        {
            self.player.reset();
            self.editing = self.script.is_empty();
        }
    }

    fn compact_height(&self, ctx: &egui::Context) -> f32 {
        56.0 + ctx
            .fonts(|f| f.row_height(&FontId::proportional(self.text_size)))
            .ceil()
    }

    fn reading_settings(&mut self, ui: &mut egui::Ui) {
        let labels = self.language.labels();
        let speed = ui.add(Slider::new(&mut self.speed, 8.0..=180.0).text(labels.speed));
        let size = ui.add(Slider::new(&mut self.text_size, 16.0..=64.0).text(labels.text_size));
        let mut percent = self.opacity_percent();
        let opacity = ui.add(
            Slider::new(&mut percent, 0..=100)
                .suffix(" %")
                .text(labels.background),
        );
        if opacity.changed() {
            self.set_opacity_percent(percent);
        }
        if speed.changed() || size.changed() || opacity.changed() {
            settings_menu::sync_reading(self);
        }
    }
}

impl eframe::App for Prompter {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        html_paste::deliver(input);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.show(ctx);
        self.settings(ctx);
        if let Some(mut channel) = self.restart_channel.take() {
            if !preferences::save_protection(preferences::DOMAIN, true)
                || channel.write_all(&[1]).is_err()
            {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let resuming = std::env::args_os().any(|arg| arg == restart::ARG);
    let Some(_lease) = instances::register(resuming)? else {
        return Ok(());
    };
    let viewport = egui::ViewportBuilder::default()
        .with_icon(eframe::icon_data::from_png_bytes(include_bytes!(
            "../macos/CueFloat.png"
        ))?)
        .with_inner_size([680.0, 320.0])
        .with_min_inner_size([360.0, 190.0])
        .with_always_on_top()
        .with_transparent(true);
    eframe::run_native(
        "CueFloat",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            let mut app = Prompter::default();
            instances::listen(&cc.egui_ctx);
            if resuming {
                let (session, channel) = restart::receive()?;
                app.script = session.script;
                app.plain_override = session.plain_override;
                app.refresh_format();
                app.editing = session.editing;
                app.speed = session.speed;
                app.opacity = session.opacity;
                app.text_size = session.text_size;
                app.player = Playback {
                    position: session.position,
                    playing: session.playing,
                };
                app.protected = true;
                app.restart_channel = Some(channel);
            } else if std::env::args_os().any(|arg| arg == "--test-content-protection") {
                app.protected = true;
                app.script = "LUNA-47 · CueFloat\n".repeat(32);
            }
            markdown::install_fonts(&cc.egui_ctx);
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::ContentProtected(app.protected));
            html_paste::install(cc)?;
            resize_grip::install(cc)?;
            resize_grip::set_title(app.language.labels().resize);
            settings_menu::install(&cc.egui_ctx, &app.language.labels());
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            let mut visuals = egui::Visuals::dark();
            visuals.panel_fill = Color32::from_gray(10);
            visuals.window_fill = Color32::from_gray(16);
            visuals.widgets.inactive.weak_bg_fill = Color32::from_gray(39);
            cc.egui_ctx.set_visuals(visuals);
            settings_menu::apply_appearance();
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_focus_survives_clearing_and_format_detection() {
        for clear_first in [true, false] {
            let ctx = egui::Context::default();
            let mut app = Prompter {
                script: "Inicio".into(),
                ..Default::default()
            };
            let frame = |app: &mut Prompter, events| {
                let _ = ctx.run(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ctx| app.show(ctx),
                );
            };
            frame(&mut app, vec![]);
            let pos = egui::pos2(110., 58.);
            for pressed in [true, false] {
                frame(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            let focus = ctx.memory(|m| m.focused()).expect("editor focused");
            let key = |key, modifiers| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            };
            if clear_first {
                frame(
                    &mut app,
                    vec![
                        key(egui::Key::A, egui::Modifiers::COMMAND),
                        key(egui::Key::Backspace, egui::Modifiers::NONE),
                    ],
                );
                assert_eq!(app.script, "");
            }
            let mut expected = app.script.clone();
            for ch in " **uno**!".chars() {
                frame(&mut app, vec![egui::Event::Text(ch.to_string())]);
                expected.push(ch);
                assert_eq!(app.script, expected, "clear_first={clear_first}");
                assert_eq!(ctx.memory(|m| m.focused()), Some(focus));
            }
            assert!(app.formatted.is_some());
        }
    }

    #[test]
    fn paste_preview_literal_edit_and_clear() {
        check_paste_preview("# Introduction\n\n**Hello** reader", false);
    }

    #[test]
    fn pasted_table_wraps_in_columns_and_preserves_source_in_editor() {
        check_paste_preview("Inicio\n\n| Tema | Tiempo |\n| :--- | ---: |\n| **Uno** \\| dos y una descripción larga | 3 min |\n| Pausa | |\n\nCierre", true);
    }

    fn check_paste_preview(source: &str, table: bool) {
        let ctx = egui::Context::default();
        markdown::install_fonts(&ctx);
        let mut app = Prompter {
            language: Language::English,
            ..Default::default()
        };

        let frame = |app: &mut Prompter, events| {
            ctx.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(360., 250.),
                    )),
                    events,
                    ..Default::default()
                },
                |ctx| app.show(ctx),
            )
        };
        let label = |output: &egui::FullOutput, text: &str| {
            output.shapes.iter().find_map(|s| {
                if let egui::Shape::Text(t) = &s.shape {
                    if t.galley.job.text == text {
                        return Some(t.pos + t.galley.size() * 0.5);
                    }
                }
                None
            })
        };
        let click = |app: &mut Prompter, pos| {
            for pressed in [true, false] {
                frame(
                    app,
                    vec![
                        egui::Event::PointerMoved(pos),
                        egui::Event::PointerButton {
                            pos,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
        };
        frame(&mut app, vec![]);
        click(&mut app, egui::pos2(30., 60.));
        frame(&mut app, vec![egui::Event::Paste(source.into())]);
        assert_eq!(app.script, source);
        assert!(app.editing);
        let output = frame(&mut app, vec![]);
        click(&mut app, label(&output, "Preview").unwrap());
        let output = frame(&mut app, vec![]);
        if table {
            let cell = |value| {
                output
                    .shapes
                    .iter()
                    .find_map(|s| {
                        if let egui::Shape::Text(t) = &s.shape {
                            if t.galley.job.text == value {
                                return Some((s.clip_rect, &t.galley));
                            }
                        }
                        None
                    })
                    .expect("visible table cell")
            };
            let (left, _) = cell("Tema");
            let (right, _) = cell("Tiempo");
            let (long, wrapped) = cell("Uno | dos y una descripción larga");
            let (time, numeric) = cell("3 min");
            assert_eq!(left.right(), right.left());
            assert_eq!(left.left(), long.left());
            assert_eq!(right.left(), time.left());
            assert_eq!(long.top(), time.top());
            assert!(long.top() >= left.bottom());
            assert!(wrapped.rows.len() > 1);
            assert_eq!(numeric.job.halign, egui::Align::RIGHT);
        } else {
            assert!(label(&output, "Introduction\n\nHello reader").is_some());
        }
        assert!(!app.player.playing);
        click(&mut app, label(&output, "Plain text").unwrap());
        let output = frame(&mut app, vec![]);
        assert!(label(&output, source).is_some());
        click(&mut app, label(&output, "Edit").unwrap());
        assert!(app.editing);
        assert_eq!(app.script, source);
        app.script.clear();
        app.refresh_format();
        assert!(app.formatted.is_none() && !app.plain_override);
    }

    #[test]
    fn collapse_and_restore_preserve_transport_and_custom_window_size() {
        let expanded = egui::vec2(532.0, 267.0);
        for playing in [false, true] {
            let ctx = egui::Context::default();
            let mut app = Prompter {
                script: "Line of text\n".repeat(60),
                editing: false,
                player: Playback {
                    position: 75.0,
                    playing,
                },
                ..Prompter::default()
            };
            let mut size = expanded;
            for collapse in [true, false, true, false] {
                let pointer = egui::pos2(size.x - 29.0, 26.0);
                let mut target = None;
                for pressed in [None, Some(true), Some(false)] {
                    let mut events = vec![egui::Event::PointerMoved(pointer)];
                    if let Some(pressed) = pressed {
                        events.push(egui::Event::PointerButton {
                            pos: pointer,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                    app.last_frame = Instant::now() - Duration::from_millis(20);
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                            events,
                            ..Default::default()
                        },
                        |ctx| app.show(ctx),
                    );
                    for command in &output.viewport_output[&egui::ViewportId::ROOT].commands {
                        if let egui::ViewportCommand::InnerSize(dimensions) = command {
                            target = Some(*dimensions);
                        }
                    }
                }
                size = target.expect("chevron requests a native window resize");
                assert_eq!(app.expanded_size, collapse.then_some(expanded));
                assert_eq!(size.x, expanded.x);
                if collapse {
                    assert!(size.y < 100.0);
                } else {
                    assert_eq!(size, expanded);
                }
                assert_eq!(app.player.playing, playing);
                if playing {
                    assert!(app.player.position > 75.0);
                } else {
                    assert_eq!(app.player.position, 75.0);
                }
            }
        }
    }

    #[test]
    fn playback_buttons_stay_centered_in_each_language_and_state() {
        for width in [360.0, 680.0] {
            for language in Language::ALL {
                for playing in [false, true] {
                    let ctx = egui::Context::default();
                    let mut app = Prompter {
                        language,
                        script: "Test line\n".repeat(40),
                        editing: !playing,
                        ..Prompter::default()
                    };
                    app.player.playing = playing;
                    let output = ctx.run(
                        egui::RawInput {
                            screen_rect: Some(egui::Rect::from_min_size(
                                egui::Pos2::ZERO,
                                egui::vec2(width, 320.0),
                            )),
                            ..Default::default()
                        },
                        |ctx| app.show(ctx),
                    );
                    assert!(ctx.fonts(|fonts| fonts.has_glyphs(&FontId::proportional(40.0), "▶⏸■")));
                    let button_center = |label: &str| {
                        output
                            .shapes
                            .iter()
                            .find_map(|shape| {
                                if let egui::Shape::Text(text) = &shape.shape {
                                    if text.galley.job.text == label {
                                        return Some(text.pos + text.galley.size() * 0.5);
                                    }
                                }
                                None
                            })
                            .expect("button label is visible")
                    };
                    let first = button_center(if playing { "⏸" } else { "▶" });
                    let second = button_center("■");
                    assert!((first.y - 294.0).abs() < 4.0 && (second.y - first.y).abs() < 1.0);
                    assert!(
                        ((first.x + second.x) / 2.0 - width / 2.0).abs() < 1.5,
                        "width {width}: {first:?} and {second:?}"
                    );
                }
            }
        }
    }
}
