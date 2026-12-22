use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

pub fn error(e: impl ToString) {
    MessageDialog::new()
        .set_title("Folio")
        .set_level(MessageLevel::Error)
        .set_description(e.to_string())
        .show();
}
pub fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let path = if path.exists() {
        path.canonicalize()?
    } else {
        path.to_owned()
    };
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap_or(Path::new(".")))?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}
#[derive(Default)]
pub struct Doc {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub text: String,
    pub saved: String,
    pub dirty: bool,
    pub encoding: &'static str,
    pub crlf: bool,
    pub language: Option<&'static str>,
    pub line: usize,
    pub col: usize,
    pub selection: usize,
    pub issue: Option<(usize, String)>,
    pub check: Option<f64>,
    pub revision: u64,
}
impl Doc {
    pub fn new(id: u64) -> Self {
        Self {
            id,
            encoding: "UTF-8",
            crlf: true,
            line: 1,
            col: 1,
            ..Default::default()
        }
    }
    pub fn name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| format!("Untitled {}", self.id))
    }
    pub fn lang(&self) -> &'static str {
        self.language
            .unwrap_or_else(|| crate::syntax::identify(self.path.as_deref(), &self.text))
    }
    pub fn load(id: u64, path: PathBuf) -> Result<Self, String> {
        Self::load_as(id, path, None)
    }
    pub fn load_as(id: u64, path: PathBuf, forced: Option<&'static str>) -> Result<Self, String> {
        let raw = fs::read(&path).map_err(|e| format!("{}\n{e}", path.display()))?;
        let (encoding, s) = crate::codec::decode(&raw, forced)?;
        let crlf = s.contains("\r\n") && !s.replace("\r\n", "").contains('\n');
        let text = if crlf { s.replace("\r\n", "\n") } else { s };
        Ok(Self {
            encoding,
            crlf,
            saved: text.clone(),
            text,
            path: Some(path),
            check: Some(0.),
            ..Self::new(id)
        })
    }
    fn bytes(&self, s: &str) -> Result<Vec<u8>, String> {
        let converted;
        let s = if self.crlf {
            converted = s.replace("\n", "\r\n");
            &converted
        } else {
            s
        };
        crate::codec::encode(self.encoding, s)
    }
    pub fn save_utf8(&mut self) {
        let old = self.encoding;
        self.encoding = "UTF-8";
        if !self.save(true) {
            self.encoding = old
        }
    }
    pub fn save(&mut self, as_new: bool) -> bool {
        let path = if as_new || self.path.is_none() {
            let mut dialog = rfd::FileDialog::new()
                .set_file_name(self.name())
                .add_filter("All files", &["*"])
                .add_filter("Text", &["txt"])
                .add_filter("HTML", &["html", "htm"])
                .add_filter("Lua", &["lua"])
                .add_filter("JSON", &["json"]);
            if let Some(parent) = self.path.as_ref().and_then(|p| p.parent()) {
                dialog = dialog.set_directory(parent)
            }
            let Some(p) = dialog.save_file() else {
                return false;
            };
            p
        } else {
            self.path.clone().unwrap()
        };
        if self.path.as_ref() == Some(&path)
            && fs::read(&path).ok() != self.bytes(&self.saved).ok()
            && MessageDialog::new()
                .set_title("File changed on disk")
                .set_description("Overwrite the external changes?")
                .set_buttons(MessageButtons::YesNo)
                .show()
                != MessageDialogResult::Yes
        {
            return false;
        }
        let bytes = match self.bytes(&self.text) {
            Ok(v) => v,
            Err(e) => {
                error(e);
                return false;
            }
        };
        if let Err(e) = write(&path, &bytes) {
            error(e);
            return false;
        }
        if self.path.as_ref() != Some(&path) {
            self.language = None
        }
        self.path = Some(path);
        self.saved.clone_from(&self.text);
        self.dirty = false;
        self.changed(0.);
        true
    }
    pub fn changed(&mut self, time: f64) {
        self.dirty = self.saved != self.text;
        self.revision += 1;
        self.issue = None;
        self.check = Some(time)
    }
    pub fn confirm(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        match MessageDialog::new()
            .set_title("Folio")
            .set_description(format!("Save changes to {}?", self.name()))
            .set_buttons(MessageButtons::YesNoCancel)
            .show()
        {
            MessageDialogResult::Yes => self.save(false),
            MessageDialogResult::No => true,
            _ => false,
        }
    }
}
#[test]
fn round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("test.custom");
    for encoding in [
        "UTF-8",
        "UTF-8 BOM",
        "UTF-16 LE",
        "UTF-16 BE",
        "UTF-32 LE",
        "UTF-32 BE",
    ] {
        for crlf in [true, false] {
            let mut d = Doc::new(1);
            d.encoding = encoding;
            d.crlf = crlf;
            let bytes = d.bytes("Kő 🌱\nline\n").unwrap();
            write(&p, &bytes).unwrap();
            let read = Doc::load(2, p.clone()).unwrap();
            assert_eq!(read.text, "Kő 🌱\nline\n");
            assert_eq!(read.bytes(&read.text).unwrap(), bytes);
        }
    }
    write(&p, b"\0binary").unwrap();
    assert!(Doc::load(1, p).is_err());
}
