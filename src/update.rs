use super::*;
use crate::release::{self, Asset, Package, Result};
use semver::Version;
use std::{
    fs,
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};
const NAME: &str = "Folio";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
enum Event {
    Progress(u8),
    Finished(std::result::Result<Option<Package>, String>),
}

fn stage(current: &str, folder: &Path, progress: impl FnMut(u8)) -> Result<Option<Package>> {
    let installed = Version::parse(current)?;
    if release::latest(NAME)? <= installed {
        return Ok(None);
    }
    let asset = Asset::fetch(NAME, |_| format!("{NAME}.exe"))?;
    if asset.version <= installed {
        return Ok(None);
    }
    Ok(Some(asset.download(folder, progress)?))
}
fn replace(
    package: Package,
    exe: &Path,
    relaunch: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<()> {
    package.verify()?;
    let backup = tempfile::Builder::new()
        .prefix(&format!("{NAME}-previous-"))
        .tempfile_in(exe.parent().ok_or("Missing application folder")?)?
        .into_temp_path();
    fs::rename(exe, &backup)?;
    if let Err(e) = package.file.persist_noclobber(exe) {
        fs::rename(&backup, exe)?;
        return Err(e.error.into());
    }
    if let Err(e) = relaunch(exe) {
        fs::remove_file(exe)?;
        fs::rename(&backup, exe)?;
        return Err(e.into());
    }
    Ok(())
}
pub struct Updater {
    next: Instant,
    last: Option<Instant>,
    focused: bool,
    manual: bool,
    rx: Option<mpsc::Receiver<Event>>,
    package: Option<Package>,
    pub message: String,
}
impl Default for Updater {
    fn default() -> Self {
        Self {
            next: Instant::now() + Duration::from_secs(5),
            last: None,
            focused: false,
            manual: false,
            rx: None,
            package: None,
            message: format!("{NAME} {VERSION}"),
        }
    }
}
impl Updater {
    pub fn ready(&self) -> bool {
        self.package.is_some()
    }
    pub fn busy(&self) -> bool {
        self.rx.is_some()
    }
    pub fn ask(&mut self, ctx: &Context) {
        if !self.busy() && !self.ready() {
            self.manual = true;
            self.next = Instant::now();
            ctx.request_repaint()
        }
    }
    pub fn poll(&mut self, ctx: &Context, enabled: bool) {
        if !enabled && !self.manual {
            if self.busy() || self.ready() {
                *self = Self::default()
            }
            return;
        }
        let focused = ctx.input(|i| i.focused);
        if enabled
            && focused
            && !self.focused
            && self
                .last
                .is_some_and(|t| t.elapsed() > Duration::from_secs(60))
        {
            self.next = Instant::now();
        }
        self.focused = focused;
        while let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(Event::Progress(n)) => self.message = format!("Downloading update   {n}%"),
                Ok(Event::Finished(result)) => {
                    self.rx = None;
                    self.last = Some(Instant::now());
                    self.next = Instant::now() + Duration::from_secs(300);
                    self.message = match result {
                        Ok(Some(p)) => {
                            let msg = format!("Version {} is ready", p.asset.version);
                            self.package = Some(p);
                            msg
                        }
                        Ok(None) => format!("{NAME} {VERSION} is up to date"),
                        Err(e) => format!("Update check failed. {e}"),
                    };
                    if !self.ready() {
                        self.manual = false
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => {
                    self.rx = None;
                    self.manual = false;
                    self.message = "Update interrupted".into();
                    self.next = Instant::now() + Duration::from_secs(300);
                }
            }
        }
        if self.ready() || (!enabled && !self.manual) {
            return;
        }
        let wait = self.next.saturating_duration_since(Instant::now());
        if !wait.is_zero() {
            ctx.request_repaint_after(wait);
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.message = "Checking for updates".into();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<Option<Package>> {
                let exe = std::env::current_exe()?;
                stage(
                    VERSION,
                    exe.parent().ok_or("Missing application folder")?,
                    |n| {
                        let _ = tx.send(Event::Progress(n));
                        wake.request_repaint();
                    },
                )
            })();
            let _ = tx.send(Event::Finished(result.map_err(|e| e.to_string())));
            wake.request_repaint();
        });
    }
    pub fn install(&mut self, reopen: bool, args: &[std::path::PathBuf]) -> Result<()> {
        let exe = std::env::current_exe()?;
        let p = self.package.take().ok_or("No pending update")?;
        let version_text = p.asset.version.to_string();
        let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{NAME}");
        let installed = exe.with_file_name("Uninstall.exe").exists()
            && std::env::var_os("LOCALAPPDATA").is_some_and(|d| {
                exe.starts_with(std::path::PathBuf::from(d).join("Programs").join(NAME))
            });
        if installed
            && let Ok(v) = windows_registry::CURRENT_USER
                .open(&key)
                .and_then(|k| k.get_string("DisplayVersion"))
            && Version::parse(&v).is_ok_and(|v| v >= p.asset.version)
        {
            return Err("Another instance updated this app".into());
        }
        replace(p, &exe, |path| {
            if reopen {
                let mut cmd = std::process::Command::new(path);
                if NAME == "Sift" {
                    cmd.arg("--relaunch");
                }
                cmd.args(args).spawn()?;
            }
            Ok(())
        })?;
        if installed && let Ok(k) = windows_registry::CURRENT_USER.create(&key) {
            let _ = k.set_string("DisplayVersion", version_text);
        }
        Ok(())
    }
    pub fn controls(&mut self, ui: &mut Ui, enabled: &mut bool) {
        ui.heading(format!("{NAME} {VERSION}"));
        if motion::toggle(ui, "Automatic updates", enabled).changed() {
            *self = Self::default();
            ui.ctx().request_repaint()
        }
        ui.weak("Check every five minutes. Verified updates install when you exit or restart.");
        ui.label(&self.message);
        if ui
            .add_enabled(!self.busy() && !self.ready(), Button::new("Check now"))
            .animated(ui)
            .clicked()
        {
            self.ask(ui.ctx())
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabled_waits_for_manual_check() {
        let mut u = Updater {
            next: Instant::now(),
            ..Default::default()
        };
        let ctx = Context::default();
        u.poll(&ctx, false);
        assert!(!u.busy() && !u.ready());
        u.ask(&ctx);
        assert!(u.manual);
    }
    #[test]
    #[ignore = "uses the public release"]
    fn staged_update_rolls_back() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("test.exe");
        fs::write(&exe, b"old").unwrap();
        let p = Asset::fetch("Folio", |_| "Folio.exe".into())
            .unwrap()
            .download(dir.path(), |_| {})
            .unwrap();
        assert!(replace(p, &exe, |_| Err(std::io::Error::other("test"))).is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"old");
    }
}

impl App {
    pub fn restart(&mut self, ctx: &Context, reopen: bool) {
        if !self.updater.ready() || !self.docs.iter_mut().all(Doc::confirm) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            return;
        }
        let paths: Vec<_> = self
            .docs
            .iter()
            .filter_map(|d| d.path.as_ref())
            .filter(|p| p.exists())
            .cloned()
            .collect();
        match self.updater.install(reopen, &paths) {
            Ok(()) => {
                self.closing = true;
                ctx.send_viewport_cmd(ViewportCommand::Close)
            }
            Err(e) => {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.updater.message = e.to_string();
                file::error(e)
            }
        }
    }
}
