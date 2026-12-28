#![windows_subsystem = "windows"]
mod chrome;
mod codec;
mod editor;
mod file;
mod fonts;
mod motion;
mod release;
mod settings;
mod syntax;
mod update;
use chrome::Colors;
use eframe::egui::{self, Frame, *};
use file::Doc;
use motion::Animated;
use std::{path::PathBuf, time::Duration};

fn main() -> eframe::Result {
    let icon = IconData {
        rgba: include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba")).to_vec(),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_icon(icon)
            .with_inner_size([1080., 710.])
            .with_min_inner_size([640., 380.])
            .with_decorations(false)
            .with_transparent(true)
            .with_has_shadow(false)
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Folio",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Clone)]
#[serde(default)]
struct Prefs {
    updates: bool,
    stats: bool,
    fonts: [String; 2],
    reduce: bool,
    tempo: f32,
    light: bool,
    numbers: bool,
    wrap: bool,
    size: f32,
    motion: usize,
    shape: usize,
    width: f32,
    speed: f32,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            updates: true,
            stats: false,
            fonts: Default::default(),
            reduce: false,
            tempo: 1.,
            light: false,
            numbers: true,
            wrap: false,
            size: 17.,
            motion: 0,
            shape: 0,
            width: 2.,
            speed: 115.,
        }
    }
}
fn config() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Folio/settings.json")
}
type Report = (u64, u64, Option<(usize, String)>);
struct App {
    page: usize,
    updater: update::Updater,
    language_query: String,
    goto: bool,
    line_query: String,
    statistics: (u64, u64, usize, usize),
    picker: fonts::Picker,
    tabs: motion::Tabs,
    docs: Vec<Doc>,
    at: usize,
    next: u64,
    p: Prefs,
    editor: editor::Editor,
    settings: bool,
    find: bool,
    query: String,
    replacement: String,
    find_focus: bool,
    miss: bool,
    closing: bool,
    report: Option<std::sync::mpsc::Receiver<Report>>,
    title: String,
}
impl App {
    fn new(ctx: &Context) -> Self {
        let picker = fonts::Picker::new();
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let p = std::fs::read(config())
            .ok()
            .and_then(|b| serde_json::from_slice::<Prefs>(&b).ok())
            .filter(|p| {
                (0.5..=2.).contains(&p.tempo)
                    && p.motion < 6
                    && p.shape < 3
                    && (11.0..=36.).contains(&p.size)
                    && (30.0..=350.).contains(&p.speed)
                    && (1.0..=6.).contains(&p.width)
            })
            .unwrap_or_default();
        picker.apply(ctx, &p);
        let mut app = Self {
            page: 0,
            updater: Default::default(),
            language_query: String::new(),
            goto: false,
            line_query: String::new(),
            statistics: Default::default(),
            picker,
            tabs: Default::default(),
            docs: vec![],
            at: 0,
            next: 1,
            p,
            editor: Default::default(),
            settings: false,
            find: false,
            query: String::new(),
            replacement: String::new(),
            find_focus: false,
            miss: false,
            closing: false,
            report: None,
            title: String::new(),
        };
        #[cfg(not(test))]
        for path in std::env::args_os().skip(1) {
            if path == "--settings" || path == "--fonts" {
                app.settings = true;
                app.page = usize::from(path == "--fonts");
            } else {
                app.open(path.into())
            }
        }
        if app.docs.is_empty() {
            app.blank()
        }
        app
    }
    fn select(&mut self, i: usize) {
        self.at = i;
        self.editor.focus = true;
        self.editor.jump = None;
        self.miss = false
    }
    fn blank(&mut self) {
        self.docs.push(Doc::new(self.next));
        self.next += 1;
        self.select(self.docs.len() - 1)
    }
    fn open(&mut self, path: PathBuf) {
        let path = std::path::absolute(&path).unwrap_or(path);
        if let Some(i) = self
            .docs
            .iter()
            .position(|d| d.path.as_ref() == Some(&path))
        {
            self.select(i);
            return;
        }
        match Doc::load(self.next, path) {
            Ok(doc) => {
                if self.docs.len() == 1 && !self.docs[0].dirty && self.docs[0].path.is_none() {
                    self.docs.clear()
                }
                self.docs.push(doc);
                self.next += 1;
                self.select(self.docs.len() - 1)
            }
            Err(e) => file::error(e),
        }
    }
    fn close(&mut self, i: usize) {
        if self.docs[i].confirm() {
            self.docs.remove(i);
            if self.docs.is_empty() {
                self.blank()
            } else {
                self.select((self.at - usize::from(i < self.at)).min(self.docs.len() - 1))
            }
        }
    }
    fn quit(&mut self, ctx: &Context) {
        if self.updater.ready() {
            self.restart(ctx, false);
            return;
        }
        if self.docs.iter_mut().all(Doc::confirm) {
            self.closing = true;
            ctx.send_viewport_cmd(ViewportCommand::Close)
        } else {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose)
        }
    }
    fn action(&mut self, _ctx: &Context, key: Key, shift: bool) {
        self.editor.focus = true;
        match key {
            Key::N => self.blank(),
            Key::O => {
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    for path in files {
                        self.open(path)
                    }
                }
            }
            Key::S => {
                self.docs[self.at].save(shift);
            }
            Key::W => self.close(self.at),
            Key::F | Key::H => {
                self.find = true;
                self.find_focus = true;
                self.editor.focus = false
            }
            Key::G => {
                self.goto = true;
                self.line_query.clear();
                self.editor.focus = false
            }
            Key::Comma => self.settings = !self.settings,
            Key::Tab => self.select((self.at + 1) % self.docs.len()),
            Key::Equals | Key::Plus => self.p.size = (self.p.size + 1.).min(36.),
            Key::Minus => self.p.size = (self.p.size - 1.).max(11.),
            Key::Num0 => self.p.size = 17.,
            _ => {}
        }
    }
    fn search(&mut self, all: bool) {
        if self.query.is_empty() {
            return;
        }
        let d = &mut self.docs[self.at];
        self.miss = !d.text.contains(&self.query);
        if self.miss {
            return;
        }
        let pos = if all {
            let i = d.text.find(&self.query).unwrap();
            d.text = d.text.replace(&self.query, &self.replacement);
            d.changed(0.);
            i
        } else {
            let offset = d
                .text
                .char_indices()
                .nth(self.editor.cursor)
                .map_or(d.text.len(), |x| x.0);
            d.text[offset..]
                .find(&self.query)
                .map(|p| offset + p)
                .or_else(|| d.text.find(&self.query))
                .unwrap()
        };
        let a = d.text[..pos].chars().count();
        self.editor.jump = Some((
            a,
            a + if all {
                self.replacement.chars().count()
            } else {
                self.query.chars().count()
            },
        ));
        self.editor.focus = true;
    }
    fn diagnostics(&mut self, ctx: &Context) {
        if let Some(rx) = &self.report {
            match rx.try_recv() {
                Ok((id, rev, issue)) => {
                    if let Some(d) = self
                        .docs
                        .iter_mut()
                        .find(|d| d.id == id && d.revision == rev)
                    {
                        d.issue = issue
                    }
                    self.report = None
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(_) => self.report = None,
            }
        }
        let d = &mut self.docs[self.at];
        let Some(due) = d.check else { return };
        let delay = due - ctx.input(|i| i.time);
        if delay > 0. {
            ctx.request_repaint_after(Duration::from_secs_f64(delay));
            return;
        }
        d.check = None;
        let lang = d.lang();
        if d.text.len() > 500_000 || !syntax::checked(lang) {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (text, id, rev, ctx) = (d.text.clone(), d.id, d.revision, ctx.clone());
        let result = std::thread::Builder::new()
            .stack_size(32 * 1024 * 1024)
            .spawn(move || {
                let issue = syntax::check(&text, lang);
                let _ = tx.send((id, rev, issue));
                ctx.request_repaint();
            });
        match result {
            Ok(_) => self.report = Some(rx),
            Err(e) => file::error(e),
        }
    }
}
impl eframe::App for App {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.closing {
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            self.quit(ctx);
            return;
        }
        let old = self.p.clone();
        for item in ctx.input(|i| i.raw.dropped_files.clone()) {
            if let Some(path) = item.path {
                self.open(path)
            }
        }
        for key in [
            Key::N,
            Key::O,
            Key::S,
            Key::W,
            Key::F,
            Key::H,
            Key::Comma,
            Key::G,
            Key::Tab,
            Key::Equals,
            Key::Minus,
            Key::Num0,
            Key::Plus,
        ] {
            let shift = ctx.input(|i| i.modifiers.shift);
            if ctx.input_mut(|i| {
                i.consume_key(
                    if shift {
                        Modifiers::CTRL | Modifiers::SHIFT
                    } else {
                        Modifiers::CTRL
                    },
                    key,
                )
            }) {
                self.action(ctx, key, shift)
            }
        }
        if !self.settings && !self.goto && ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.find = false;
            self.settings = false;
            self.editor.focus = true
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F3)) {
            self.search(false)
        }
        let d = &self.docs[self.at];
        let title = format!("{}{}  •  Folio", if d.dirty { "*" } else { "" }, d.name());
        if title != self.title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.title = title
        }

        self.updater.poll(ctx, self.p.updates);
        let c = Colors::animated(ctx, &self.p);
        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let rad = if max { 0 } else { 13 };
        CentralPanel::default()
            .frame(Frame::new().fill(c.bar).corner_radius(rad).inner_margin(4))
            .show(ctx, |ui| {
                self.chrome(ui, c, max);
            });
        self.preferences(ctx, c);
        self.picker.poll(&mut self.p);
        if old.fonts != self.p.fonts {
            self.picker.apply(ctx, &self.p);
            self.editor.invalidate();
        }
        self.diagnostics(ctx);
        if old != self.p {
            let path = config();
            if let Err(e) = std::fs::create_dir_all(path.parent().unwrap())
                .and_then(|_| file::write(&path, &serde_json::to_vec_pretty(&self.p).unwrap()))
            {
                file::error(e)
            }
            ctx.request_repaint();
        }
        if !max {
            chrome::resize(ctx)
        }
    }
}

#[test]
fn edit_save_and_reopen() {
    let ctx = Context::default();
    let mut app = App::new(&ctx);
    app.p = Prefs::default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("page.html");
    file::write(&path, b"").unwrap();
    app.open(path.clone());
    let run = |app: &mut App, events: Vec<Event>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1080., 710.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| {
            CentralPanel::default().show(ctx, |ui| app.chrome(ui, Colors::new(app.p.light), false));
        });
    };
    run(&mut app, vec![]);
    run(&mut app, vec![Event::Text("<h1>Café</h1>".into())]);
    assert_eq!(app.docs[0].text, "<h1>Café</h1>");
    assert!(app.docs[0].dirty);
    app.query = "Café".into();
    app.replacement = "World".into();
    app.search(true);
    run(&mut app, vec![]);
    assert_eq!(app.docs[0].selection, 5);
    app.action(&ctx, Key::S, false);
    assert!(!app.docs[0].dirty);
    app.close(0);
    app.open(path);
    assert_eq!(app.docs[0].lang(), "HTML");
    assert_eq!(app.docs[0].text, "<h1>World</h1>");
    app.p.light = true;
    app.settings = true;
    app.find = true;
    for motion in 0..6 {
        app.p.motion = motion;
        run(&mut app, vec![]);
    }
}
