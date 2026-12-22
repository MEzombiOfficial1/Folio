use super::*;
#[derive(Clone, Copy)]
pub struct Colors {
    pub bg: Color32,
    pub fg: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub red: Color32,

    pub edge: Color32,
    pub bar: Color32,
    hover: Color32,
}
impl Colors {
    pub fn animated(ctx: &Context, p: &Prefs) -> Self {
        let t = motion::phase(ctx, "theme", p.light, p);
        let a = Self::new(false);
        let b = Self::new(true);
        Self {
            bg: motion::mix(a.bg, b.bg, t),
            fg: motion::mix(a.fg, b.fg, t),
            dim: motion::mix(a.dim, b.dim, t),
            accent: motion::mix(a.accent, b.accent, t),
            red: motion::mix(a.red, b.red, t),
            edge: motion::mix(a.edge, b.edge, t),
            bar: motion::mix(a.bar, b.bar, t),
            hover: motion::mix(a.hover, b.hover, t),
        }
    }
    pub fn new(light: bool) -> Self {
        let [bg, fg, dim, accent, red, edge, bar, hover] = if light {
            [
                0xffffffu32,
                0x24212c,
                0x696576,
                0x6944db,
                0xbb2041,
                0xdedce7,
                0xf3f3f5,
                0xe6e4ee,
            ]
        } else {
            [
                0x101011, 0xf1f1f2, 0x929296, 0xdadade, 0xff818b, 0x28282a, 0x080809, 0x202022,
            ]
        }
        .map(|x| {
            let [_, r, g, b] = x.to_be_bytes();
            Color32::from_rgb(r, g, b)
        });
        Self {
            bg,
            fg,
            dim,
            accent,
            red,
            edge,
            bar,
            hover,
        }
    }
}
pub fn resize(ctx: &Context) {
    use egui::viewport::ResizeDirection::*;
    let Some(p) = ctx.pointer_hover_pos() else {
        return;
    };
    let r = ctx.content_rect();
    let side = |v: f32, max: f32| {
        if v < 5. {
            -1
        } else if v > max - 5. {
            1
        } else {
            0
        }
    };
    let (dir, icon) = match (side(p.x, r.width()), side(p.y, r.height())) {
        (-1, -1) => (NorthWest, CursorIcon::ResizeNwSe),
        (1, 1) => (SouthEast, CursorIcon::ResizeNwSe),
        (1, -1) => (NorthEast, CursorIcon::ResizeNeSw),
        (-1, 1) => (SouthWest, CursorIcon::ResizeNeSw),
        (0, -1) => (North, CursorIcon::ResizeVertical),
        (0, 1) => (South, CursorIcon::ResizeVertical),
        (-1, 0) => (West, CursorIcon::ResizeHorizontal),
        (1, 0) => (East, CursorIcon::ResizeHorizontal),
        _ => return,
    };
    ctx.set_cursor_icon(icon);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir))
    }
}
fn tool(ui: &mut Ui, name: &str, c: Colors) -> bool {
    let (r, res) = ui.allocate_exact_size(
        vec2(if name == "Add" { 30. } else { 38. }, 30.),
        Sense::click(),
    );
    let p = ui.painter();
    let hover = ui.ctx().animate_bool_with_time(
        res.id.with("hover"),
        res.hovered(),
        ui.style().animation_time,
    );
    if hover > 0. {
        p.rect_filled(
            r.shrink(4. * (1. - hover)),
            6,
            if name == "Close" {
                Color32::from_rgb(192, 45, 68)
            } else {
                c.hover
            }
            .gamma_multiply(hover),
        );
    }
    let mid = r.center()
        - vec2(
            0.,
            if res.is_pointer_button_down_on() {
                -1.
            } else {
                hover
            },
        );
    let col = if name == "Close" && res.hovered() {
        Color32::WHITE
    } else {
        c.fg
    };
    let s = Stroke::new(1.5_f32, col);
    let line = |x, y, a, b| p.line_segment([mid + vec2(x, y), mid + vec2(a, b)], s);
    match name {
        "Close" => {
            line(-5., -5., 5., 5.);
            line(5., -5., -5., 5.);
        }
        "Add" => {
            line(-6., 0., 6., 0.);
            line(0., -6., 0., 6.);
        }
        "Minimize" => {
            line(-5., 0., 5., 0.);
        }
        "Maximize" | "Restore" => {
            p.rect_stroke(
                Rect::from_center_size(mid, Vec2::splat(10.)),
                2,
                s,
                StrokeKind::Middle,
            );
        }
        "Find" => {
            p.circle_stroke(mid - Vec2::splat(1.5), 5.5, s);
            line(3., 3., 7., 7.);
        }
        _ => {
            for (y, x) in [(-5., 3.), (0., -3.), (5., 2.)] {
                line(-7., y, x - 2., y);
                line(x + 2., y, 7., y);
                p.circle_stroke(mid + vec2(x, y), 1.8, s);
            }
        }
    }
    res.on_hover_text(name).clicked()
}
fn row(ui: &mut Ui, r: Rect, add: impl FnOnce(&mut Ui)) {
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(r)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 5.;
            add(ui);
        },
    );
}
impl App {
    pub fn chrome(&mut self, ui: &mut Ui, c: Colors, max: bool) {
        let ctx = ui.ctx().clone();
        let mut v = if self.p.light {
            Visuals::light()
        } else {
            Visuals::dark()
        };
        v.override_text_color = Some(c.fg);
        v.window_fill = c.bar;
        v.panel_fill = c.bg;
        v.extreme_bg_color = c.hover;
        v.widgets.inactive.bg_fill = c.hover;
        v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        v.widgets.active.weak_bg_fill = c.hover;
        v.widgets.open.weak_bg_fill = c.hover;
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = CornerRadius::same(8);
            w.bg_stroke = Stroke::NONE;
            w.fg_stroke = Stroke::new(1.5_f32, c.fg);
            w.expansion = 0.;
        }
        v.window_stroke = Stroke::new(1_f32, c.edge);
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(10);
        v.selection.stroke = Stroke::new(1_f32, c.fg);
        v.selection.bg_fill = if self.p.light {
            Color32::from_gray(209)
        } else {
            Color32::from_gray(61)
        };
        v.widgets.hovered.weak_bg_fill = c.hover;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1_f32, c.edge);
        ui.style_mut().visuals = v;
        ui.style_mut().animation_time = if self.p.reduce {
            0.
        } else {
            0.14 / self.p.tempo
        };
        ui.style_mut()
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        ui.spacing_mut().button_padding = vec2(8., 5.);
        let mut area = ui.available_rect_before_wrap();
        let title = Rect::from_min_size(area.min, vec2(area.width(), 46.));
        let left = Rect::from_min_size(title.min + vec2(8., 0.), vec2(182., 46.));
        row(ui, left, |ui| {
            ui.menu_button("File", |ui| {
                for (name, hint, k, shift) in [
                    ("New tab", "Ctrl+N", Key::N, false),
                    ("Open…", "Ctrl+O", Key::O, false),
                    ("Save", "Ctrl+S", Key::S, false),
                    ("Save as…", "Ctrl+Shift+S", Key::S, true),
                    ("Close tab", "Ctrl+W", Key::W, false),
                ] {
                    if ui.add(Button::new(name).shortcut_text(hint)).clicked() {
                        ui.close();
                        self.action(&ctx, k, shift)
                    }
                }
                ui.add_space(5.);
                if ui.button("Exit").clicked() {
                    ui.close();
                    self.quit(&ctx)
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui
                    .add(Button::new("Find and replace").shortcut_text("Ctrl+F"))
                    .clicked()
                {
                    ui.close();
                    self.action(&ctx, Key::F, false)
                }
                if ui
                    .add(Button::new("Find next").shortcut_text("F3"))
                    .clicked()
                {
                    ui.close();
                    self.search(false)
                }
                ui.add_space(5.);
                for (label, key) in [
                    ("Undo", Key::Z),
                    ("Redo", Key::Y),
                    ("Cut", Key::X),
                    ("Copy", Key::C),
                    ("Paste", Key::V),
                    ("Select all", Key::A),
                ] {
                    if ui
                        .add(Button::new(label).shortcut_text(format!("Ctrl+{key:?}")))
                        .clicked()
                    {
                        ui.close();
                        self.editor.focus = true;
                        match key {
                            Key::X => ctx.send_viewport_cmd(ViewportCommand::RequestCut),
                            Key::C => ctx.send_viewport_cmd(ViewportCommand::RequestCopy),
                            Key::V => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
                            _ => ctx.input_mut(|i| {
                                i.events.push(Event::Key {
                                    key,
                                    physical_key: None,
                                    pressed: true,
                                    repeat: false,
                                    modifiers: Modifiers::COMMAND,
                                })
                            }),
                        }
                    }
                }
            });
            ui.menu_button("View", |ui| {
                let d = &mut self.docs[self.at];
                ui.menu_button("Language", |ui| {
                    ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                        if ui
                            .selectable_label(d.language.is_none(), "Automatic")
                            .clicked()
                        {
                            d.language = None;
                            d.changed(0.);
                            ui.close()
                        }
                        for &(lang, _) in syntax::MODES {
                            if ui
                                .selectable_label(d.language == Some(lang), lang)
                                .clicked()
                            {
                                d.language = Some(lang);
                                d.changed(0.);
                                ui.close()
                            }
                        }
                    });
                });
                ui.checkbox(&mut self.p.wrap, "Word wrap");
                ui.checkbox(&mut self.p.numbers, "Line numbers");
                ui.checkbox(&mut self.p.light, "Light theme");
                if ui
                    .add(Button::new("Settings").shortcut_text("Ctrl+,"))
                    .clicked()
                {
                    ui.close();
                    self.settings = !self.settings
                }
            });
        });
        let controls = Rect::from_min_max(pos2(title.right() - 226., title.top()), title.max);
        row(ui, controls, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if tool(ui, "Close", c) {
                    self.quit(&ctx)
                }
                if tool(ui, if max { "Restore" } else { "Maximize" }, c) {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!max))
                }
                if tool(ui, "Minimize", c) {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true))
                }
                ui.add_space(6.);
                if tool(ui, "Settings", c) {
                    self.settings = !self.settings
                }
                if tool(ui, "Find", c) {
                    self.action(&ctx, Key::F, false)
                }
            });
        });
        let mid = Rect::from_min_max(
            pos2(left.right(), title.top()),
            controls.left_center() + vec2(0., 23.),
        );
        let dt = if self.p.reduce {
            1.
        } else {
            ctx.input(|i| i.stable_dt.clamp(0.001, 0.05)) * self.p.tempo / 0.24
        };
        if self.tabs.update(&self.docs, self.at, dt) {
            ctx.request_repaint()
        }
        let width = (self
            .tabs
            .slots
            .iter()
            .map(|tab| motion::smooth(tab.progress) * 173.)
            .sum::<f32>()
            + 35.)
            .clamp(42., mid.width() - 32.);
        let x = (title.center().x + 20. - width * 0.5)
            .clamp(mid.left(), (mid.right() - width).max(mid.left()));
        let tabs = Rect::from_min_size(pos2(x, title.top()), vec2(width, 46.));
        for (id, l, r) in [
            (0, left.right(), tabs.left()),
            (1, tabs.right(), controls.left()),
        ] {
            let drag = ui.interact(
                Rect::from_min_max(pos2(l, title.top()), pos2(r, title.bottom())),
                Id::new(("drag", id)),
                Sense::click_and_drag(),
            );
            if drag.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag)
            }
            if drag.double_clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!max))
            }
        }
        row(ui, tabs, |ui| {
            let mut close = None;
            let mut pick = None;
            let width = ui.available_width() - 35.;
            ui.allocate_ui(vec2(width, 46.), |ui| {
                ScrollArea::horizontal()
                    .max_width(width)
                    .scroll_bar_visibility(scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.;
                            for tab in &self.tabs.slots {
                                let amount = motion::smooth(tab.progress);
                                let w = 173. * amount;
                                let active = tab.index == Some(self.at);
                                let (slot, res) = ui
                                    .push_id(tab.id, |ui| {
                                        ui.allocate_exact_size(vec2(w, 36.), Sense::click())
                                    })
                                    .inner;
                                let offset = if tab.index.is_some() { -7. } else { 9. };
                                let rect = Rect::from_center_size(
                                    slot.center() + vec2(0., offset * (1. - amount)),
                                    vec2(
                                        168. * amount,
                                        26. + 6. * amount
                                            + 2. * (std::f32::consts::PI * amount).sin(),
                                    ),
                                );
                                let mut p = ui.painter().with_clip_rect(slot);
                                p.set_opacity(amount);
                                let hover = ctx.animate_bool_with_time(
                                    res.id.with("hover"),
                                    res.hovered(),
                                    ui.style().animation_time,
                                );
                                p.rect_filled(
                                    rect,
                                    10,
                                    motion::mix(
                                        motion::mix(c.bar, c.bg, hover),
                                        c.hover,
                                        motion::smooth(tab.active),
                                    ),
                                );
                                if w < 60. {
                                    continue;
                                }
                                let center = rect.center();
                                p.with_clip_rect(
                                    p.clip_rect().intersect(rect.shrink2(vec2(29., 0.))),
                                )
                                .text(
                                    center,
                                    Align2::CENTER_CENTER,
                                    &tab.name,
                                    FontId::proportional(14.),
                                    motion::mix(c.dim, c.fg, motion::smooth(tab.active)),
                                );
                                let Some(i) = tab.index else { continue };
                                let d = &self.docs[i];
                                let x = rect.right_center() - vec2(15., 0.);
                                let over = res.hover_pos().is_some_and(|p| p.x > x.x - 12.);
                                if d.dirty && !over {
                                    p.circle_filled(x, 3.5, c.accent);
                                } else {
                                    let stroke =
                                        Stroke::new(1.4_f32, if over { c.accent } else { c.dim });
                                    for dy in [-3.5, 3.5] {
                                        let v = vec2(3.5, dy);
                                        p.line_segment([x - v, x + v], stroke);
                                    }
                                }
                                if active && (self.editor.focus || amount < 1.) {
                                    res.scroll_to_me(None)
                                }
                                if res.middle_clicked() || res.clicked() && over {
                                    close = Some(i)
                                } else if res.clicked() {
                                    pick = Some(i)
                                }
                                if let Some(path) = &d.path {
                                    res.on_hover_text(path.display().to_string());
                                }
                            }
                        });
                    });
            });
            if tool(ui, "Add", c) {
                self.blank()
            }
            if let Some(i) = pick {
                self.select(i)
            }
            if let Some(i) = close {
                self.close(i)
            }
        });
        area.min.y += 50.;
        area = area.shrink2(vec2(5., 0.));
        let status = Rect::from_min_max(pos2(area.left(), area.bottom() - 30.), area.max);

        row(ui, status.shrink2(vec2(10., 0.)), |ui| {
            let d = &mut self.docs[self.at];
            if let Some((line, msg)) = &d.issue {
                let limit = ((ui.available_width() - 265.) / 10.).max(10.) as usize;
                let label = format!("Line {line}   {msg}");
                if ui
                    .add(
                        Button::new(
                            RichText::new(if label.chars().count() > limit {
                                format!("{}…", label.chars().take(limit).collect::<String>())
                            } else {
                                label.clone()
                            })
                            .color(c.red),
                        )
                        .truncate()
                        .frame(false)
                        .min_size(vec2(60., 22.)),
                    )
                    .on_hover_text(label)
                    .clicked()
                {
                    let offset = d
                        .text
                        .split_inclusive('\n')
                        .take(line.saturating_sub(1))
                        .map(|l| l.chars().count())
                        .sum();
                    self.editor.jump = Some((offset, offset));
                    self.editor.focus = true
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                for s in [
                    format!("Ln {}, Col {}", d.line, d.col),
                    if d.selection > 0 {
                        format!("{} selected", d.selection)
                    } else {
                        String::new()
                    },
                ] {
                    ui.label(RichText::new(s).size(13.).color(c.dim));
                    ui.add_space(10.);
                }
            });
        });
        area.max.y -= 31.;
        ui.painter().rect_filled(area, 12, c.bg);
        area = area.shrink(5.);
        let find = motion::phase(&ctx, "find", self.find, &self.p);
        if find > 0. {
            let r = Rect::from_min_size(area.min, vec2(area.width(), 44.));
            area.min.y += 44. * find;
            row(ui, r.shrink2(vec2(10., 0.)), |ui| {
                ui.set_opacity(find);
                ui.set_clip_rect(r.with_max_y(area.min.y));
                let w = (ui.available_width() - 255.) * 0.5;
                let res = ui.add(
                    TextEdit::singleline(&mut self.query)
                        .desired_width(w)
                        .hint_text("Find"),
                );
                if self.find_focus {
                    res.request_focus();
                    self.find_focus = false
                }
                if res.changed() {
                    self.miss = false
                }
                let enter = res.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if ui.button("Next").clicked() || enter {
                    self.search(false)
                }
                ui.add(
                    TextEdit::singleline(&mut self.replacement)
                        .desired_width(w)
                        .hint_text("Replace with"),
                );
                if ui.button("Replace all").clicked() {
                    self.search(true)
                }
                if ui.button("×").clicked() {
                    self.find = false;
                    self.editor.focus = true
                }
                if self.miss {
                    ui.colored_label(c.red, "No match");
                }
            });
        }
        let settings = motion::phase(&ctx, "settings", self.settings, &self.p);
        if settings > 0. {
            let clip = area;
            let panel = Rect::from_min_size(
                pos2(area.right() - 260. * settings, area.top()),
                vec2(260., area.height()),
            );
            area.max.x -= 261. * settings;
            ui.painter().with_clip_rect(clip).rect_filled(
                panel,
                10,
                c.bar.gamma_multiply(settings),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(panel.shrink(16.))
                    .layout(Layout::top_down(Align::Min)),
                |ui| {
                    ui.set_opacity(settings);
                    ui.set_clip_rect(panel.intersect(clip));
                    ScrollArea::vertical().show(ui, |ui| {
                        ui.spacing_mut().item_spacing = vec2(4., 9.);
                        ui.spacing_mut().button_padding = vec2(6., 5.);
                        ui.horizontal(|ui| {
                            ui.heading("Settings");
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.button("×").clicked() {
                                    self.settings = false
                                }
                            });
                        });
                        ui.add_space(5.);
                        ui.checkbox(&mut self.p.light, "Light theme");
                        ui.checkbox(&mut self.p.wrap, "Word wrap");
                        ui.checkbox(&mut self.p.numbers, "Line numbers");
                        self.picker.controls(ui, &self.p);
                        ui.label("Text size");
                        ui.add(
                            Slider::new(&mut self.p.size, 11.0..=36.)
                                .integer()
                                .suffix(" pt"),
                        );
                        ui.add_space(5.);
                        ui.checkbox(&mut self.p.reduce, "Reduce motion");
                        ui.label("Interface speed");
                        ui.add_enabled(
                            !self.p.reduce,
                            Slider::new(&mut self.p.tempo, 0.5..=2.)
                                .step_by(0.1)
                                .suffix("×"),
                        );
                        ui.label(RichText::new("Caret animation").size(16.).color(c.accent));
                        ui.horizontal_wrapped(|ui| {
                            for (i, label) in editor::MOTIONS.iter().enumerate() {
                                ui.selectable_value(&mut self.p.motion, i, *label);
                            }
                        });
                        ui.label("Shape");
                        ui.horizontal(|ui| {
                            for (i, label) in ["Bar", "Line", "Block"].iter().enumerate() {
                                ui.selectable_value(&mut self.p.shape, i, *label);
                            }
                        });
                        ui.label("Stroke width");
                        ui.add(Slider::new(&mut self.p.width, 1.0..=6.).step_by(0.5));
                        ui.label("Movement duration");
                        ui.add_enabled(
                            self.p.motion < 3,
                            Slider::new(&mut self.p.speed, 30.0..=350.)
                                .integer()
                                .suffix(" ms"),
                        );
                        ui.add_space(5.);
                        if ui.button("Restore defaults").clicked() {
                            self.p = Prefs::default()
                        }
                    });
                },
            );
        }
        ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
            self.editor.show(ui, &mut self.docs[self.at], &self.p, c)
        });
    }
}
