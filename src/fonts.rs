use super::*;
use std::{fs, io::Read, sync::mpsc};
use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
const REV: &str = "ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9";
struct Face {
    name: String,
    key: String,
    search: String,
    path: PathBuf,
    online: bool,
}
impl Face {
    fn new(name: String, key: String, path: PathBuf, online: bool) -> Self {
        let search = name.to_lowercase().replace([' ', '-'], "");
        Self {
            name,
            key,
            search,
            path,
            online,
        }
    }
}
fn system() -> PathBuf {
    PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into())).join("Fonts")
}
fn cache() -> PathBuf {
    config().with_file_name("Fonts")
}
fn fetch(key: &str, path: &std::path::Path) -> Result<(), String> {
    let url = format!("https://raw.githubusercontent.com/google/fonts/{REV}/{key}");
    let mut data = vec![];
    reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(|e| e.to_string())?
        .take(32 * 1024 * 1024)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    validate(&data)?;
    fs::create_dir_all(path.parent().unwrap())
        .and_then(|_| file::write(path, &data))
        .map_err(|e| e.to_string())
}
fn validate(data: &[u8]) -> Result<(), String> {
    ab_glyph::FontRef::try_from_slice(data)
        .map_err(|_| "This font format isn't supported.".to_string())?;
    let face = ttf_parser::Face::parse(data, 0).map_err(|_| "Invalid font")?;
    if face.tables().glyf.is_none() && face.tables().cff.is_none() {
        return Err("This font has no supported outlines.".into());
    }
    Ok(())
}
pub struct Picker {
    faces: Vec<Face>,
    target: usize,
    query: String,
    source: usize,
    focus: bool,
    pending: Option<mpsc::Receiver<Result<(usize, String), String>>>,
}
impl Picker {
    pub fn new() -> Self {
        let mut faces = vec![Face::new(
            "Fredoka One".into(),
            "Fredoka One".into(),
            PathBuf::new(),
            false,
        )];
        for root in [CURRENT_USER, LOCAL_MACHINE] {
            if let Ok(k) = root.open(r"Software\Microsoft\Windows NT\CurrentVersion\Fonts")
                && let Ok(values) = k.values()
            {
                for (name, v) in values {
                    let Ok(file) = String::try_from(v) else {
                        continue;
                    };
                    let path = system().join(&file);
                    if !path.extension().is_some_and(|x| {
                        ["ttf", "otf", "ttc"]
                            .iter()
                            .any(|e| x.eq_ignore_ascii_case(e))
                    }) {
                        continue;
                    }
                    let label = name.split(" (").next().unwrap_or(&name).to_owned();
                    faces.push(Face::new(
                        label.clone(),
                        format!("local:{label}"),
                        path,
                        false,
                    ));
                }
            }
        }
        for key in include_str!("../assets/fonts.txt").lines() {
            let file = key.rsplit('/').next().unwrap();
            let name = file
                .split(['[', '.'])
                .next()
                .unwrap()
                .trim_end_matches("-Regular")
                .replace('-', " ");
            faces.push(Face::new(
                name,
                key.into(),
                cache().join(key.replace('/', "_")),
                true,
            ));
        }
        faces.sort_by_cached_key(|f| f.search.clone());
        Self {
            faces,
            target: 0,
            source: 0,
            query: String::new(),
            focus: false,
            pending: None,
        }
    }
    pub fn apply(&self, ctx: &Context, p: &Prefs) {
        let mut fonts = FontDefinitions::default();
        for (family, name) in [
            (FontFamily::Proportional, "segoeui.ttf"),
            (FontFamily::Monospace, "consola.ttf"),
        ] {
            if let Ok(data) = fs::read(system().join(name)) {
                fonts
                    .font_data
                    .insert(name.into(), FontData::from_owned(data).into());
                fonts
                    .families
                    .get_mut(&family)
                    .unwrap()
                    .insert(0, name.into());
            }
        }
        fonts.font_data.insert(
            "Fredoka One".into(),
            FontData::from_static(include_bytes!("../assets/FredokaOne-Regular.ttf")).into(),
        );
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "Fredoka One".into());
        for (i, family) in [FontFamily::Monospace, FontFamily::Proportional]
            .into_iter()
            .enumerate()
        {
            let key = &p.fonts[i];
            if key.is_empty() {
                continue;
            }
            if key != "Fredoka One" {
                let Some(face) = self.faces.iter().find(|f| f.key == *key) else {
                    continue;
                };
                let Ok(data) = fs::read(&face.path) else {
                    continue;
                };
                if validate(&data).is_err() {
                    continue;
                }
                fonts
                    .font_data
                    .insert(key.clone(), FontData::from_owned(data).into());
            }
            fonts
                .families
                .get_mut(&family)
                .unwrap()
                .insert(0, key.clone());
        }
        ctx.set_fonts(fonts);
    }
    pub fn poll(&mut self, p: &mut Prefs) {
        if let Some(rx) = &self.pending
            && let Ok(result) = rx.try_recv()
        {
            self.pending = None;
            match result {
                Ok((i, key)) => p.fonts[i] = key,
                Err(e) => file::error(e),
            }
        }
    }

    pub fn controls(&mut self, ui: &mut Ui, p: &mut Prefs) {
        let ctx = ui.ctx().clone();
        let mut chosen = None;
        ui.horizontal(|ui| {
            for (idx, title) in ["Editor", "Interface"].into_iter().enumerate() {
                if ui
                    .selectable_label(idx == self.target, title)
                    .animated(ui)
                    .clicked()
                {
                    self.target = idx;
                    self.focus = true;
                    self.query.clear()
                }
            }
        });
        let i = self.target;
        let name = self
            .faces
            .iter()
            .find(|f| f.key == p.fonts[i])
            .map_or(["Consolas", "Fredoka One"][i], |f| &f.name);
        ui.horizontal(|ui| {
            ui.add(Label::new(RichText::new(name).size(16.)).truncate());
        });
        Frame::new()
            .fill(ui.visuals().extreme_bg_color)
            .corner_radius(10)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    Label::new(
                        RichText::new("Aa  The quick brown fox   012345").font(if i == 0 {
                            FontId::monospace(p.size.min(22.))
                        } else {
                            FontId::proportional(19.)
                        }),
                    )
                    .truncate(),
                );
            });
        if self.pending.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Downloading font…");
            });
            ui.disable();
        }
        let r = ui.add(
            TextEdit::singleline(&mut self.query)
                .desired_width(ui.available_width())
                .hint_text("Search fonts"),
        );
        if self.focus {
            r.request_focus();
            self.focus = false
        }
        ui.horizontal(|ui| {
            for (idx, title) in ["All", "Installed", "Google Fonts"].iter().enumerate() {
                ui.selectable_value(&mut self.source, idx, *title)
                    .animated(ui);
            }
            if ui.button("Default").animated(ui).clicked() {
                chosen = Some(None)
            }
        });
        let q = self.query.to_lowercase().replace([' ', '-'], "");
        let list: Vec<_> = self
            .faces
            .iter()
            .filter(|f| {
                (self.source == 0 || self.source == 1 + usize::from(f.online))
                    && f.search.contains(&q)
            })
            .collect();
        ui.weak(format!(
            "{} fonts    Online fonts download on selection",
            list.len()
        ));
        ScrollArea::vertical()
            .id_salt((&q, self.source, i))
            .max_height(ui.available_height().max(110.))
            .show_rows(ui, 30., list.len(), |ui, range| {
                for n in range {
                    let face = list[n];
                    let suffix = if face.online && !face.path.exists() {
                        "   ·   Download"
                    } else if face.online {
                        "   ·   Cached"
                    } else {
                        ""
                    };
                    if ui
                        .add_sized(
                            [ui.available_width(), 30.],
                            Button::selectable(
                                p.fonts[i] == face.key,
                                format!("{}{suffix}", face.name),
                            )
                            .truncate(),
                        )
                        .animated(ui)
                        .clicked()
                    {
                        chosen = Some(Some(face))
                    }
                }
            });
        if let Some(choice) = chosen {
            let Some(face) = choice else {
                p.fonts[i].clear();
                return;
            };
            if face.online && !face.path.exists() {
                let (tx, rx) = mpsc::channel();
                self.pending = Some(rx);
                let (key, path, ctx) = (face.key.clone(), face.path.clone(), ctx.clone());
                std::thread::spawn(move || {
                    let result = fetch(&key, &path).map(|_| (i, key));
                    let _ = tx.send(result);
                    ctx.request_repaint();
                });
            } else {
                if face.key != "Fredoka One"
                    && let Err(e) = fs::read(&face.path)
                        .map_err(|e| e.to_string())
                        .and_then(|v| validate(&v))
                {
                    file::error(e);
                    return;
                }
                p.fonts[i] = face.key.clone();
            }
        }
    }
}
#[test]
fn catalogue() {
    let picker = Picker::new();
    assert!(picker.faces.iter().filter(|f| f.online).count() > 3800);
    assert!(picker.faces.iter().any(|f| f.search == "jetbrainsmono"));
}
#[test]
#[ignore = "uses the Google Fonts repository"]
fn download() {
    let dir = tempfile::tempdir().unwrap();
    fetch(
        "ofl/jetbrainsmono/JetBrainsMono[wght].ttf",
        &dir.path().join("test.ttf"),
    )
    .unwrap()
}

#[test]
fn click_font_and_reload() {
    let ctx = Context::default();
    let mut picker = Picker::new();
    let mut p = Prefs::default();
    picker.query = "Fredoka One".into();
    picker.source = 1;
    picker.apply(&ctx, &p);
    let run = |picker: &mut Picker, p: &mut Prefs, events: Vec<Event>| {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(460., 530.))),
            events,
            ..Default::default()
        };
        let mut at = None;
        let out = ctx.run(raw, |ctx| {
            CentralPanel::default().show(ctx, |ui| {
                picker.controls(ui, p);
            });
        });
        for shape in out.shapes {
            if let Shape::Text(t) = shape.shape
                && t.galley.text() == "Fredoka One"
            {
                at = Some(t.pos + t.galley.size() * 0.5)
            }
        }
        at
    };
    let pos = run(&mut picker, &mut p, vec![]).unwrap();
    let width = |ctx: &Context| ctx.fonts_mut(|f| f.glyph_width(&FontId::monospace(18.), 'i'));
    let before = width(&ctx);
    for pressed in [true, false] {
        run(
            &mut picker,
            &mut p,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    assert_eq!(p.fonts[0], "Fredoka One");
    picker.apply(&ctx, &p);
    run(&mut picker, &mut p, vec![]);
    assert_ne!(width(&ctx), before);
    let mut restored: Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    let other = Context::default();
    picker.apply(&other, &restored);
    let _ = other.run(RawInput::default(), |_| {});
    assert_eq!(width(&other), width(&ctx));
    restored.fonts[0].clear();
    picker.apply(&other, &restored);
    let _ = other.run(RawInput::default(), |_| {});
    assert_eq!(width(&other), before);
}
