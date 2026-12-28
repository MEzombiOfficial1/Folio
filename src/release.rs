use semver::Version;
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    fs,
    io::{self, Write},
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::Networking::WinHttp::*;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const OWNER: &str = "MEzombiOfficial1";
const MAX: u64 = 512 * 1024 * 1024;
struct Handle(*mut c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn handle(raw: *mut c_void) -> Result<Handle> {
    if raw.is_null() {
        Err(io::Error::last_os_error().into())
    } else {
        Ok(Handle(raw))
    }
}
fn ok(value: i32) -> Result<()> {
    if value == 0 {
        Err(io::Error::last_os_error().into())
    } else {
        Ok(())
    }
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn request(
    host: &str,
    path: &str,
    head: bool,
    limit: u64,
    mut write: impl FnMut(&[u8]) -> Result<()>,
) -> Result<String> {
    unsafe {
        let sess = handle(WinHttpOpen(
            wide(concat!(
                env!("CARGO_PKG_NAME"),
                "/",
                env!("CARGO_PKG_VERSION")
            ))
            .as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        ok(WinHttpSetTimeouts(sess.0, 8000, 10000, 15000, 30000))?;
        let conn = handle(WinHttpConnect(sess.0, wide(host).as_ptr(), 443, 0))?;
        let req = handle(WinHttpOpenRequest(
            conn.0,
            wide(if head { "HEAD" } else { "GET" }).as_ptr(),
            wide(path).as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        ok(WinHttpSendRequest(req.0, null(), 0, null_mut(), 0, 0, 0))?;
        ok(WinHttpReceiveResponse(req.0, null_mut()))?;
        let mut status = 0u32;
        let mut len = 4;
        ok(WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut status).cast(),
            &mut len,
            null_mut(),
        ))?;
        if status != 200 {
            return Err(format!("GitHub returned {status}").into());
        }
        if head {
            let mut url = [0u16; 2048];
            len = size_of_val(&url) as u32;
            ok(WinHttpQueryOption(
                req.0,
                WINHTTP_OPTION_URL,
                url.as_mut_ptr().cast(),
                &mut len,
            ))?;
            return Ok(String::from_utf16_lossy(&url)
                .trim_end_matches('\0')
                .to_owned());
        }
        let mut count = 0u64;
        let mut chunk = [0u8; 65536];
        loop {
            let mut n = 0;
            ok(WinHttpReadData(
                req.0,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut n,
            ))?;
            if n == 0 {
                break;
            }
            count += u64::from(n);
            if count > limit {
                return Err("Unexpected download size".into());
            }
            write(&chunk[..n as usize])?;
        }
        Ok(String::new())
    }
}
fn stable(tag: &str) -> Result<Version> {
    let v = Version::parse(tag.strip_prefix('v').unwrap_or(tag))?;
    if !v.pre.is_empty() || !v.build.is_empty() {
        return Err("Expected a stable version".into());
    }
    Ok(v)
}
pub fn latest(repo: &str) -> Result<Version> {
    let path = format!("/{OWNER}/{repo}/releases/latest");
    let url = request("github.com", &path, true, 0, |_| Ok(()))?;
    let (_, tag) = url
        .rsplit_once("/releases/tag/")
        .ok_or("Missing release tag")?;
    stable(tag)
}
pub struct Asset {
    pub version: Version,
    name: String,
    size: u64,
    hash: String,
    path: String,
}
impl Asset {
    fn select(repo: &str, data: &[u8], name: impl FnOnce(&Version) -> String) -> Result<Self> {
        let release: serde_json::Value = serde_json::from_slice(data)?;
        if release["draft"] != false || release["prerelease"] != false {
            return Err("Not a stable release".into());
        }
        let tag = release["tag_name"].as_str().ok_or("Missing version")?;
        let version = stable(tag)?;
        let name = name(&version);
        let asset = release["assets"]
            .as_array()
            .and_then(|a| a.iter().find(|f| f["name"] == name))
            .ok_or("Missing Windows download")?;
        let size = asset["size"]
            .as_u64()
            .filter(|n| (2..=MAX).contains(n))
            .ok_or("Invalid release size")?;
        let hash = asset["digest"]
            .as_str()
            .and_then(|s| s.strip_prefix("sha256:"))
            .filter(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
            .ok_or("Missing SHA-256")?
            .to_lowercase();
        let path = format!("/{OWNER}/{repo}/releases/download/{tag}/{name}");
        Ok(Self {
            version,
            name,
            size,
            hash,
            path,
        })
    }
    pub fn fetch(repo: &str, name: impl FnOnce(&Version) -> String) -> Result<Self> {
        let mut data = Vec::new();
        request(
            "api.github.com",
            &format!("/repos/{OWNER}/{repo}/releases/latest"),
            false,
            1024 * 1024,
            |b| {
                data.extend_from_slice(b);
                Ok(())
            },
        )?;
        Self::select(repo, &data, name)
    }
    pub fn download(self, folder: &Path, mut progress: impl FnMut(u8)) -> Result<Package> {
        fs::create_dir_all(folder)?;
        let mut file = tempfile::Builder::new()
            .prefix("staging-")
            .suffix(".exe")
            .tempfile_in(folder)?;
        let mut bytes = 0;
        let mut last = 0;
        request("github.com", &self.path, false, self.size, |chunk| {
            file.write_all(chunk)?;
            bytes += chunk.len() as u64;
            let part = (bytes * 100 / self.size) as u8;
            if part > last {
                last = part;
                progress(part)
            }
            Ok(())
        })?;
        file.as_file().sync_all()?;
        let package = Package {
            file: file.into_temp_path(),
            asset: self,
        };
        package.verify()?;
        Ok(package)
    }
}
pub struct Package {
    pub file: tempfile::TempPath,
    pub asset: Asset,
}
impl Package {
    pub fn verify(&self) -> Result<()> {
        use io::Read;
        let mut f = fs::File::open(&self.file)?;
        let mut mz = [0u8; 2];
        f.read_exact(&mut mz)?;
        if mz != *b"MZ" || f.metadata()?.len() != self.asset.size {
            return Err("Invalid Windows download".into());
        }
        let mut h = Sha256::new();
        h.update(mz);
        io::copy(&mut f, &mut h)?;
        if format!("{:x}", h.finalize()) != self.asset.hash {
            return Err(format!("{} checksum mismatch", self.asset.name).into());
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_versions() {
        assert!(stable("v1.10.0").unwrap() > stable("1.9.9").unwrap());
        for v in ["preview", "v1.0.0-rc.2", "../../test", "1.0.0+build"] {
            assert!(stable(v).is_err())
        }
    }
    #[test]
    fn asset_validation() {
        let mut json = serde_json::json!({"tag_name":"v2.0.0","draft":false,"prerelease":false,"assets":[{"name":"test.exe","size":4,"digest":format!("sha256:{:x}",Sha256::digest(b"MZok"))}]});
        let pick = |r: &serde_json::Value| {
            Asset::select("test", &serde_json::to_vec(r).unwrap(), |_| {
                "test.exe".into()
            })
        };
        let file = tempfile::NamedTempFile::new().unwrap().into_temp_path();
        fs::write(&file, b"MZok").unwrap();
        let p = Package {
            asset: pick(&json).unwrap(),
            file,
        };
        assert!(p.verify().is_ok());
        fs::write(&p.file, b"MZno").unwrap();
        assert!(p.verify().is_err());
        json["prerelease"] = true.into();
        assert!(pick(&json).is_err());
        json["prerelease"] = false.into();
        json["assets"][0]["digest"] = "".into();
        assert!(pick(&json).is_err());
    }
    #[test]
    #[ignore = "uses GitHub"]
    fn live() {
        let asset = Asset::fetch("Folio", |_| "Folio.exe".into()).unwrap();
        assert_eq!(latest("Folio").unwrap(), asset.version);
        let dir = tempfile::tempdir().unwrap();
        asset
            .download(dir.path(), |_| {})
            .unwrap()
            .verify()
            .unwrap();
    }
}
