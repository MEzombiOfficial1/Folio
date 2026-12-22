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
