use super::*;
const PAGES: [&str; 4] = ["Editor", "Fonts", "Motion", "Updates"];
impl App {
    pub fn preferences(&mut self, ctx: &Context, c: Colors) {
        if self.goto {
            let r = Modal::new(Id::new("go to line")).show(ctx, |ui| {
                ui.heading("Go to line");
                let input =
                    ui.add(TextEdit::singleline(&mut self.line_query).hint_text("Line number"));
                input.request_focus();
                let enter = ui.input(|i| i.key_pressed(Key::Enter));
                if (ui.button("Go").animated(ui).clicked() || enter)
                    && let Ok(line) = self.line_query.trim().parse::<usize>()
                {
                    let pos = self.docs[self.at]
                        .text
                        .split_inclusive('\n')
                        .take(line.saturating_sub(1))
                        .map(|l| l.chars().count())
                        .sum();
                    self.editor.jump = Some((pos, pos));
                    self.goto = false;
                    self.editor.focus = true
                }
            });
            if r.should_close() {
                self.goto = false;
                self.editor.focus = true
            }
        }
        let t = motion::phase(ctx, "preferences", self.settings, &self.p);
        if t <= 0. {
            return;
        }
        let id = Id::new("preferences modal");
        let size = (ctx.content_rect().size() - vec2(78., 78.)).min(vec2(700., 478.));
        let modal = Modal::new(id)
            .area(Modal::default_area(id).anchor(Align2::CENTER_CENTER, vec2(0., 18. * (1. - t))))
            .backdrop_color(Color32::from_black_alpha((150. * t) as u8))
            .frame(
                Frame::new()
                    .fill(c.bar.gamma_multiply(t))
                    .inner_margin(16)
                    .corner_radius(18)
                    .stroke(Stroke::new(1_f32, c.edge.gamma_multiply(t))),
            )
            .show(ctx, |ui| {
                ui.set_opacity(t);
                ui.set_min_size(size);
                ui.set_max_size(size);
                ui.spacing_mut().button_padding = vec2(10., 6.);
                ui.spacing_mut().item_spacing = vec2(6., 7.);
                let rect = Rect::from_min_size(ui.min_rect().min, size);
                let nav = Rect::from_min_size(rect.min, vec2(157., size.y));
                ui.scope_builder(UiBuilder::new().max_rect(nav), |ui| {
                    ui.add_space(7.);
                    ui.horizontal(|ui| {
                        ui.add_space(5.);
                        ui.label(RichText::new("Settings").size(23.));
                    });
                    ui.add_space(18.);
                    for (i, name) in PAGES.iter().enumerate() {
                        let (r, res) = ui.allocate_exact_size(vec2(149., 40.), Sense::click());
                        if res.clicked() {
                            self.page = i
                        }
                        let a = motion::phase(ctx, &format!("page{i}"), i == self.page, &self.p);
                        ui.painter()
                            .rect_filled(r, 10, motion::mix(c.bar, c.hover, a));
                        ui.painter().text(
                            r.left_center() + vec2(14. + 4. * a, 0.),
                            Align2::LEFT_CENTER,
                            *name,
                            FontId::proportional(15.),
                            motion::mix(c.dim, c.fg, a),
                        );
                        res.animated(ui);
                    }
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        ui.label(
                            RichText::new(format!("  Folio   {}", update::VERSION))
                                .size(12.)
                                .color(c.dim),
                        );
                    });
                });
                let body = Rect::from_min_max(pos2(nav.right() + 10., rect.top()), rect.max);
                ui.painter().rect_filled(body, 14, c.bg);
                let body = body.shrink(18.);
                ui.scope_builder(UiBuilder::new().max_rect(body).id_salt(self.page), |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(PAGES[self.page]).size(20.));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.button("Done").animated(ui).clicked() {
                                self.settings = false;
                            }
                        });
                    });
                    ui.add_space(7.);
                    let content = ui.available_rect_before_wrap();
                    ui.set_clip_rect(content);
                    ScrollArea::vertical()
                        .id_salt(self.page)
                        .max_height(content.height())
                        .show(ui, |ui| {
                            ui.set_width(content.width() - 9.);
                            let fade =
                                motion::phase(ctx, &format!("page{}", self.page), true, &self.p);
                            ui.multiply_opacity(fade);
                            ui.add_space(10. * (1. - fade));
                            match self.page {
                                0 => {
                                    motion::toggle(ui, "Light theme", &mut self.p.light);
                                    motion::toggle(ui, "Word wrap", &mut self.p.wrap);
                                    motion::toggle(ui, "Line numbers", &mut self.p.numbers);
                                    motion::toggle(
                                        ui,
                                        "Word and character counts",
                                        &mut self.p.stats,
                                    );
                                    ui.add_space(10.);
                                    ui.label("Text size");
                                    ui.add(
                                        Slider::new(&mut self.p.size, 11.0..=36.)
                                            .integer()
                                            .suffix(" pt"),
                                    );
                                    ui.add_space(14.);
                                    ui.weak(format!(
                                        "Current file    {}    {}",
                                        self.docs[self.at].lang(),
                                        self.docs[self.at].encoding
                                    ));
                                    if ui.button("Restore editor defaults").animated(ui).clicked() {
                                        self.p.size = 17.;
                                        self.p.light = false;
                                        self.p.wrap = false;
                                        self.p.numbers = true;
                                        self.p.stats = false;
                                    }
                                }
                                1 => self.picker.controls(ui, &mut self.p),
                                2 => {
                                    motion::toggle(ui, "Reduce motion", &mut self.p.reduce);
                                    ui.add_enabled_ui(!self.p.reduce, |ui| {
                                        ui.label("Interface speed");
                                        ui.add(
                                            Slider::new(&mut self.p.tempo, 0.5..=2.)
                                                .step_by(0.1)
                                                .suffix("×"),
                                        );
                                        ui.add_space(6.);
                                        ui.label("Caret animation");
                                        ui.horizontal_wrapped(|ui| {
                                            for (i, label) in editor::MOTIONS.iter().enumerate() {
                                                ui.selectable_value(&mut self.p.motion, i, *label)
                                                    .animated(ui);
                                            }
                                        });
                                        ui.label("Movement duration");
                                        ui.add_enabled(
                                            self.p.motion < 3,
                                            Slider::new(&mut self.p.speed, 30.0..=350.)
                                                .integer()
                                                .suffix(" ms"),
                                        );
                                    });
                                    ui.label("Caret shape");
                                    ui.horizontal(|ui| {
                                        for (i, label) in
                                            ["Bar", "Line", "Block"].iter().enumerate()
                                        {
                                            ui.selectable_value(&mut self.p.shape, i, *label)
                                                .animated(ui);
                                        }
                                    });
                                    ui.label("Stroke width");
                                    ui.add(Slider::new(&mut self.p.width, 1.0..=6.).step_by(0.5));
                                }
                                _ => {
                                    self.updater.controls(ui, &mut self.p.updates);
                                    if self.updater.ready()
                                        && ui.button("Restart To Update").animated(ui).clicked()
                                    {
                                        self.restart(ctx, true)
                                    }
                                }
                            }
                        });
                });
            });
        if modal.should_close() {
            self.settings = false
        }
        if !self.settings {
            self.editor.focus = true
        }
    }
}
