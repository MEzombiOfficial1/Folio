use super::*;
use semver::Version;
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::mpsc,
};
const REPO: &str = "MEzombiOfficial1/Folio";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const LIMIT: u64 = 64 * 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
#[derive(serde::Deserialize)]
struct Release {
    tag_name: String,
    prerelease: bool,
    draft: bool,
    assets: Vec<Asset>,
}
#[derive(serde::Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}
struct Package {
    version: Version,
    file: tempfile::NamedTempFile,
    digest: String,
}
fn newer(release: &Release, current: &str) -> Result<Option<Version>> {
    if release.draft || release.prerelease {
        return Ok(None);
    }
    let version = Version::parse(release.tag_name.trim_start_matches('v'))?;
    if !version.pre.is_empty() || !version.build.is_empty() || version <= Version::parse(current)? {
        return Ok(None);
    }
    Ok(Some(version))
}
fn verify(bytes: &[u8], digest: &str) -> Result<()> {
    if !bytes.starts_with(b"MZ") || format!("sha256:{:x}", Sha256::digest(bytes)) != digest {
        return Err("Update verification failed".into());
    }
    Ok(())
}
fn check(dir: &Path, current: &str) -> Result<Option<Package>> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("Folio/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .timeout(Duration::from_secs(60))
        .build()?;
    let resp = client
        .get(format!(
            "https://api.github.com/repos/{REPO}/releases/latest"
        ))
        .send()?
        .error_for_status()?;
    let release: Release = serde_json::from_reader(resp.take(1024 * 1024))?;
    let Some(version) = newer(&release, current)? else {
        return Ok(None);
    };
    let asset = release
        .assets
        .into_iter()
        .find(|a| a.name == "Folio.exe")
        .ok_or("No Windows update in the latest release")?;
    let digest = asset.digest.ok_or("Missing update checksum")?;
    if asset.size > LIMIT {
        return Err("Update exceeds 64 MB".into());
    }
    let url = format!("https://github.com/{REPO}/releases/download/v{version}/Folio.exe");
    let mut bytes = Vec::new();
    client
        .get(url)
        .send()?
        .error_for_status()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 != asset.size {
        return Err("Incomplete update".into());
    }
    verify(&bytes, &digest)?;
    let mut file = tempfile::Builder::new()
        .prefix("Folio-update-")
        .tempfile_in(dir)?;
    file.write_all(&bytes)?;
    file.as_file().sync_all()?;
    Ok(Some(Package {
        version,
        file,
        digest,
    }))
}
fn replace(
    package: Package,
    exe: &Path,
    relaunch: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<()> {
    verify(&fs::read(package.file.path())?, &package.digest)?;
    let backup = tempfile::Builder::new()
        .prefix("Folio-previous-")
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
#[derive(Default)]
pub struct Updater {
    next: f64,
    rx: Option<mpsc::Receiver<Result<Option<Package>>>>,
    ready: Option<Package>,
    message: String,
    manual: bool,
}
impl Updater {
    pub fn ready(&self) -> bool {
        self.ready.is_some()
    }
    pub fn poll(&mut self, ctx: &Context, enabled: bool) {
        if !enabled && !self.manual {
            self.ready = None;
            self.rx = None;
            self.next = 0.;
            self.message.clear();
            return;
        }
        let now = ctx.input(|i| i.time);
        if let Some(rx) = &self.rx {
            let result = match rx.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(e) => Err(e.into()),
            };
            self.rx = None;
            self.message = match result {
                Ok(Some(pkg)) => {
                    let text = format!("Version {} is ready", pkg.version);
                    self.ready = Some(pkg);
                    text
                }
                Ok(None) => "You have the latest version".into(),
                Err(e) => format!("Could not update. {e}"),
            };
            self.next = now + 21600.;
        }
        if self.ready.is_some() || (!enabled && self.next > 0.) {
            return;
        }
        if self.next > now {
            ctx.request_repaint_after(Duration::from_secs_f64(self.next - now));
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.message = "Checking GitHub…".into();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = std::env::current_exe()
                .map_err(Into::into)
                .and_then(|path| check(path.parent().ok_or("No installation folder")?, VERSION));
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }
    pub fn controls(&mut self, ui: &mut Ui, enabled: &mut bool) {
        ui.heading(format!("Folio {VERSION}"));
        ui.add_space(8.);
        if motion::toggle(ui, "Automatic updates", enabled).changed() {
            *self = Self::default();
            ui.ctx().request_repaint()
        }
        ui.label("Check GitHub at startup and every six hours. New versions download in the background and install when you restart Folio.");
        ui.add_space(8.);
        if ui
            .add_enabled(self.rx.is_none() && !self.ready(), Button::new("Check now"))
            .animated(ui)
            .clicked()
        {
            self.next = 0.;
            self.manual = true;
            ui.ctx().request_repaint()
        }
        if self.rx.is_some() {
            ui.spinner();
        }
        ui.label(&self.message);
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
            .collect();
        let result: Result<()> = std::env::current_exe().map_err(Into::into).and_then(|exe| {
            let pkg = self.updater.ready.take().unwrap();
            let version = pkg.version.to_string();
            replace(pkg, &exe, |path| {
                if reopen {
                    std::process::Command::new(path)
                        .args(paths)
                        .spawn()
                        .map(|_| ())
                } else {
                    Ok(())
                }
            })?;
            if exe
                .parent()
                .is_some_and(|p| p.join("Uninstall.exe").exists())
                && let Ok(key) = windows_registry::CURRENT_USER
                    .create(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio")
            {
                let _ = key.set_string("DisplayVersion", version);
            }
            Ok(())
        });
        match result {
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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions() {
        let mut release = Release {
            tag_name: "v1.12.0".into(),
            prerelease: false,
            draft: false,
            assets: vec![],
        };
        assert!(newer(&release, "1.9.9").unwrap().is_some());
        assert!(newer(&release, "1.12.0").unwrap().is_none());
        release.prerelease = true;
        assert!(newer(&release, "1.0.0").unwrap().is_none());
        assert!(verify(b"MZcorrupt", "sha256:wrong").is_err());
    }
    #[test]
    fn automatic_checks_can_be_disabled() {
        let ctx = Context::default();
        let mut updater = Updater::default();
        let _ = ctx.run(RawInput::default(), |ctx| updater.poll(ctx, false));
        assert!(updater.rx.is_none() && !updater.ready());
    }
    #[test]
    #[ignore = "uses the public GitHub release"]
    fn published_release() {
        let dir = tempfile::tempdir().unwrap();
        let package = check(dir.path(), "1.1.0").unwrap();
        if let Some(pkg) = package {
            assert!(pkg.version > Version::new(1, 1, 0));
            assert!(pkg.file.as_file().metadata().unwrap().len() > 1024);
        }
    }
    #[test]
    fn swap_and_rollback() {
        let dir = tempfile::tempdir().unwrap();
        let exe = dir.path().join("test.exe");
        fs::write(&exe, b"original").unwrap();
        for fail in [true, false] {
            let mut file = tempfile::NamedTempFile::new_in(dir.path()).unwrap();
            file.write_all(b"MZnew").unwrap();
            let pkg = Package {
                file,
                version: Version::new(1, 2, 3),
                digest: format!("sha256:{:x}", Sha256::digest(b"MZnew")),
            };
            let result = replace(pkg, &exe, |_| {
                if fail {
                    Err(std::io::Error::other("test"))
                } else {
                    Ok(())
                }
            });
            assert_eq!(result.is_err(), fail);
            assert_eq!(
                fs::read_to_string(&exe).unwrap(),
                if fail { "original" } else { "MZnew" }
            );
        }
    }
}
