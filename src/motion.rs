use super::*;
#[derive(Default)]
pub struct Tabs {
    pub slots: Vec<Slot>,
}
pub struct Slot {
    pub id: u64,
    pub name: String,
    pub index: Option<usize>,
    pub progress: f32,
    pub active: f32,
}
impl Tabs {
    pub fn update(&mut self, docs: &[Doc], at: usize, dt: f32) -> bool {
        for tab in &mut self.slots {
            tab.index = None
        }
        for (index, d) in docs.iter().enumerate() {
            if let Some(tab) = self.slots.iter_mut().find(|t| t.id == d.id) {
                tab.name = d.name();
                tab.index = Some(index)
            } else {
                self.slots.push(Slot {
                    id: d.id,
                    name: d.name(),
                    index: Some(index),
                    progress: 0.,
                    active: 0.,
                })
            }
        }
        let mut moving = false;
        for tab in &mut self.slots {
            let sign = if tab.index.is_some() { 1. } else { -1. };
            tab.progress = (tab.progress + dt * sign).clamp(0., 1.);
            let selected = tab.index == Some(at);
            tab.active = (tab.active + dt * if selected { 1.4 } else { -1.4 }).clamp(0., 1.);
            moving |= tab.progress != if sign > 0. { 1. } else { 0. }
                || tab.active != if selected { 1. } else { 0. };
        }
        self.slots.retain(|t| t.progress > 0. || t.index.is_some());
        moving
    }
}
pub fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
}
pub fn phase(ctx: &Context, id: &str, on: bool, p: &Prefs) -> f32 {
    if p.reduce {
        return if on { 1. } else { 0. };
    }
    smooth(ctx.animate_bool_with_time(Id::new(id), on, 0.22 / p.tempo))
}
#[test]
fn closing_tab_reserves_space() {
    let mut tabs = Tabs::default();
    let mut docs = vec![Doc::new(1), Doc::new(2)];
    tabs.update(&docs, 0, 1.);
    docs.remove(0);
    assert!(tabs.update(&docs, 0, 0.5));
    assert_eq!(tabs.slots[0].index, None);
    assert_eq!(tabs.slots[0].progress, 0.5);
    assert_eq!(tabs.slots[1].index, Some(0));
    assert!(!tabs.update(&docs, 0, 1.));
    assert_eq!(tabs.slots.len(), 1);
}

pub trait Animated {
    fn animated(self, ui: &Ui) -> Self;
}
impl Animated for Response {
    fn animated(self, ui: &Ui) -> Self {
        let time = ui.style().animation_time;
        if time > 0. {
            let t = smooth(ui.ctx().animate_bool_with_time(
                self.id.with("glow"),
                self.hovered(),
                time,
            ));
            let down = ui.ctx().animate_bool_with_time(
                self.id.with("tap"),
                self.is_pointer_button_down_on(),
                time * 0.6,
            );
            if t > 0. || down > 0. {
                let inset = (1. - t) * self.rect.width() * 0.25 + down * 2.;
                let rect = self.rect.shrink2(vec2(inset, down));
                let color = ui
                    .visuals()
                    .text_color()
                    .gamma_multiply(t * 0.07 + down * 0.1);
                ui.painter().rect_filled(rect, 7, color);
            }
        }
        self
    }
}
pub fn entrance(ui: &mut Ui) {
    if ui.style().animation_time <= 0. {
        return;
    }
    let id = ui.id().with("entrance");
    let now = ui.input(|i| i.time);
    let frame = ui.ctx().cumulative_frame_nr();
    let start = ui.data_mut(|d| {
        let (last, began) = d.get_temp::<(u64, f64)>(id).unwrap_or((frame, now));
        let began = if frame > last + 1 { now } else { began };
        d.insert_temp(id, (frame, began));
        began
    });
    let t = smooth(((now - start) as f32 / 0.14).min(1.));
    if t < 1. {
        ui.ctx().request_repaint();
        ui.multiply_opacity(0.35 + 0.65 * t);
        ui.add_space(5. * (1. - t));
    }
}
pub fn toggle(ui: &mut Ui, label: &str, value: &mut bool) -> Response {
    let (r, mut res) = ui.allocate_exact_size(vec2(ui.available_width(), 34.), Sense::click());
    if res.clicked() {
        *value = !*value;
        res.mark_changed()
    }
    let t = if ui.style().animation_time == 0. {
        if *value { 1. } else { 0. }
    } else {
        smooth(
            ui.ctx()
                .animate_bool_with_time(res.id, *value, ui.style().animation_time),
        )
    };
    let p = ui.painter();
    let fg = ui.visuals().text_color();
    p.text(
        r.left_center() + vec2(6., 0.),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.),
        fg,
    );
    let mid = r.right_center() - vec2(25., 0.);
    p.rect_filled(
        Rect::from_center_size(mid, vec2(38., 21.)),
        11,
        mix(ui.visuals().extreme_bg_color, fg, t),
    );
    p.circle_filled(
        mid + vec2(17. * t - 8.5, 0.),
        7.,
        mix(fg, ui.visuals().panel_fill, t),
    );
    res.animated(ui)
}
