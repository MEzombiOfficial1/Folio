use super::*;
use egui::text::{CCursor, CCursorRange};
use std::sync::Arc;
pub const MOTIONS: [&str; 6] = ["Glide", "Spring", "Trail", "Pulse", "Blink", "Steady"];
#[derive(Default)]
pub struct Editor {
    pub focus: bool,
    pub jump: Option<(usize, usize)>,
    pub cursor: usize,
    cache: Option<((u64, &'static str, bool, f32, f32, f32), Arc<Galley>)>,
    target: Option<Pos2>,
    origin: Pos2,
    point: Pos2,
    started: f64,
    active: u64,
}
impl Editor {
    pub fn invalidate(&mut self) {
        self.cache = None;
        self.target = None;
    }
    fn caret(&mut self, ui: &Ui, opts: &Prefs, to: Pos2, base: Pos2, h: f32, color: Color32) {
        let now = ui.input(|i| i.time);
        if self.target != Some(to) {
            self.origin = if self.target.is_none() || to.distance(self.point) > 250. {
                to
            } else {
                self.point
            };
            self.target = Some(to);
            self.started = now;
        }
        let age = (now - self.started) as f32;
        let t = (age * 1000. / opts.speed).min(1.);
        let mode = if opts.reduce { 5 } else { opts.motion };
        let f = match mode {
            1 => 1. + (t - 1.).powi(3) * 2.65 + (t - 1.).powi(2) * 1.65,
            0 | 2 => 1. - (1. - t).powi(3),
            _ => 1.,
        };
        self.point = self.origin + (to - self.origin) * f;
        let p = base + self.point.to_vec2();
        let cell = ui.fonts_mut(|f| f.glyph_width(&FontId::monospace(opts.size), 'M'));
        let mut rect = Rect::from_min_size(p, vec2(opts.width, h));
        if opts.shape == 1 {
            rect = Rect::from_min_size(p + vec2(0., h - opts.width), vec2(cell, opts.width))
        }
        if opts.shape == 2 {
            rect.set_width(cell)
        }
        let mut alpha = if opts.shape == 2 { 0.44 } else { 1. };
        if t < 1. && mode <= 2 {
            ui.ctx().request_repaint();
            if mode == 2 {
                for j in 1..=6 {
                    let v = (self.origin - to) * (1. - t) * j as f32 / 8.;
                    ui.painter().rect_filled(
                        rect.translate(v),
                        1,
                        color.gamma_multiply(0.35 - j as f32 * 0.05),
                    );
                }
            }
        }
        if mode == 3 {
            alpha *= 0.65 + 0.35 * (age * 5.).cos();
            ui.ctx().request_repaint_after(Duration::from_millis(24))
        } else if mode != 5 {
            let phase = age % 1.1;
            if phase > 0.6 {
                alpha = 0.
            }
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f32(if phase > 0.6 {
                    1.11 - phase
                } else {
                    0.61 - phase
                }));
        }
        ui.painter()
            .rect_filled(rect, 1, color.gamma_multiply(alpha));
    }
    pub fn show(&mut self, ui: &mut Ui, d: &mut Doc, p: &Prefs, c: Colors) {
        let id = Id::new(("edit", d.id));
        if self.active != d.id {
            self.target = None;
            self.active = d.id;
            self.cursor = 0
        }
        if self.focus {
            ui.memory_mut(|m| m.request_focus(id));
            self.focus = false
        }
        let jump = self.jump.take().or_else(|| {
            TextEdit::load_state(ui.ctx(), id)
                .is_none()
                .then_some((0, 0))
        });
        if let Some((a, b)) = jump {
            let mut state = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
            state
                .cursor
                .set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
            state.store(ui.ctx(), id);
        }
        let lang = d.lang();
        let gutter = if p.numbers { p.size * 3.0 } else { 0. };
        let outer = ui.available_rect_before_wrap();
        let inner = Rect::from_min_max(outer.min + vec2(gutter + 16., 0.), outer.max);
        ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
            ScrollArea::new([!p.wrap, true])
                .auto_shrink(false)
                .id_salt(d.id)
                .show(ui, |ui| {
                    ui.add_space(12.);
                    let w = inner.width() - 16.;
                    let mut lay = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
                        let width = if p.wrap { width.min(w) } else { f32::INFINITY };
                        let key = (
                            d.id,
                            lang,
                            p.light,
                            p.size,
                            width,
                            ui.ctx().pixels_per_point(),
                        );
                        if let Some((k, g)) = &self.cache
                            && *k == key
                            && g.text() == text.as_str()
                        {
                            return g.clone();
                        }
                        let mut job = syntax::layout(text.as_str(), lang, p.size, p.light, c.fg);
                        job.wrap.max_width = width;
                        let galley = ui.fonts_mut(|f| f.layout_job(job));
                        self.cache = Some((key, galley.clone()));
                        galley
                    };
                    ui.visuals_mut().text_cursor.stroke = Stroke::NONE;
                    ui.visuals_mut().text_cursor.blink = false;

                    let out = TextEdit::multiline(&mut d.text)
                        .id(id)
                        .code_editor()
                        .font(FontId::monospace(p.size))
                        .cursor_at_end(false)
                        .frame(false)
                        .margin(0)
                        .desired_width(w)
                        .min_size(vec2(w, (inner.height() - 36.).max(40.)))
                        .layouter(&mut lay)
                        .show(ui);
                    if out.response.changed() {
                        d.changed(ui.input(|i| i.time) + 0.26)
                    }
                    let g = out.galley;
                    let base = out.galley_pos;
                    let cursor = out
                        .cursor_range
                        .or_else(|| out.state.cursor.char_range())
                        .unwrap_or_default();
                    let idx = cursor.primary.index;
                    self.cursor = idx;
                    d.selection = idx.abs_diff(cursor.secondary.index);
                    let pos = g.pos_from_cursor(cursor.primary);
                    let r = pos.translate(base.to_vec2());
                    if jump.is_some() {
                        ui.scroll_to_rect(r.expand(8.), Some(Align::Center))
                    }
                    let current = g.layout_from_cursor(cursor.primary).row;
                    let mut painter = ui.painter().clone();
                    painter.set_clip_rect(outer);
                    let mut line = 1;
                    let mut start = 0;
                    let mut first = true;
                    for (i, row) in g.rows.iter().enumerate() {
                        let y = base.y + row.rect().center().y - p.size * 0.19;
                        if i == current {
                            d.line = line;
                            d.col = idx.saturating_sub(start) + 1;
                        }
                        if first && p.numbers && outer.y_range().contains(y) {
                            let error = d.issue.as_ref().is_some_and(|e| e.0 == line);
                            painter.text(
                                pos2(inner.left() - 24., y),
                                Align2::RIGHT_CENTER,
                                line.to_string(),
                                FontId::monospace(p.size * 0.84),
                                if error {
                                    c.red
                                } else if i == current {
                                    c.accent
                                } else {
                                    c.dim
                                },
                            );
                            if error {
                                painter.circle_filled(pos2(outer.left() + 12., y), 3., c.red);
                            }
                        }
                        first = row.ends_with_newline;
                        if first {
                            line += 1;
                        }
                        start += row.char_count_including_newline();
                        if i >= current && y > outer.bottom() + p.size {
                            break;
                        }
                    }
                    if out.response.has_focus() && ui.input(|i| i.focused) && d.selection == 0 {
                        self.caret(ui, p, pos.min, base, p.size * 1.18, c.accent);
                    }
                    ui.add_space(12.);
                });
        });
    }
}
