fn main() {
    let mut ico = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for x in [
        40u32 + 64 * 64 * 4 + 512,
        22,
        40,
        64,
        128,
        0x200001,
        0,
        16384,
        0,
        0,
        0,
        0,
    ] {
        ico.extend(x.to_le_bytes());
    }
    let mut rgba = Vec::new();
    for y in 0i32..64 {
        for x in 0i32..64 {
            let d = (x - x.clamp(15, 48)).pow(2) + (y - y.clamp(15, 48)).pow(2);
            let [r, g, b, a] = if d > 196 {
                [0u8; 4]
            } else if (16..25).contains(&x) && (15..50).contains(&y)
                || (15..23).contains(&y) && (16..49).contains(&(x + y / 4 - 4))
                || (29..37).contains(&y) && (16..43).contains(&(x + y / 4 - 7))
            {
                [255, 255, 255, 255]
            } else {
                [150 - y as u8, 108 - y as u8, 255, 255]
            };
            rgba.extend([r, g, b, a]);
        }
    }
    for row in rgba.chunks(256).rev() {
        for p in row.chunks(4) {
            ico.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    ico.extend([0; 512]);
    let dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(dir.join("icon.rgba"), rgba).unwrap();
    let path = dir.join("folio.ico");
    std::fs::write(&path, ico).unwrap();
    if cfg!(target_env = "gnu") {
        std::fs::write(dir.join("folio.rc"), r#"1 ICON "folio.ico""#).unwrap();
        assert!(
            std::process::Command::new("windres")
                .current_dir(&dir)
                .args(["folio.rc", "folio.o"])
                .status()
                .unwrap()
                .success()
        );
        println!("cargo:rustc-link-arg={}", dir.join("folio.o").display());
    } else {
        winresource::WindowsResource::new()
            .set_icon(path.to_str().unwrap())
            .set("FileDescription", "Folio")
            .compile()
            .unwrap();
    }
    println!("cargo:rerun-if-changed=build.rs");
}
