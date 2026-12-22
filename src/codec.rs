use encoding_rs::Encoding;
pub const LEGACY: &[&str] = &[
    "windows-1252",
    "windows-1250",
    "windows-1251",
    "windows-1253",
    "windows-1254",
    "windows-1255",
    "windows-1256",
    "windows-1257",
    "windows-1258",
    "windows-874",
    "IBM866",
    "ISO-8859-2",
    "ISO-8859-3",
    "ISO-8859-4",
    "ISO-8859-5",
    "ISO-8859-6",
    "ISO-8859-7",
    "ISO-8859-8",
    "ISO-8859-10",
    "ISO-8859-13",
    "ISO-8859-14",
    "ISO-8859-15",
    "ISO-8859-16",
    "KOI8-R",
    "KOI8-U",
    "macintosh",
    "x-mac-cyrillic",
    "Shift_JIS",
    "EUC-JP",
    "ISO-2022-JP",
    "GBK",
    "gb18030",
    "Big5",
    "EUC-KR",
];
pub fn decode(raw: &[u8], forced: Option<&'static str>) -> Result<(&'static str, String), String> {
    let binary = "This file looks binary or contains invalid text.";
    let (name, text) = if let Some(tag) = forced {
        let codec = Encoding::for_label(tag.as_bytes()).ok_or("Unknown encoding")?;
        (
            tag,
            codec
                .decode_without_bom_handling_and_without_replacement(raw)
                .ok_or("Invalid text for this encoding")?
                .into_owned(),
        )
    } else if raw.starts_with(&[255, 254, 0, 0]) || raw.starts_with(&[0, 0, 254, 255]) {
        let le = raw[0] == 255;
        if !raw.len().is_multiple_of(4) {
            return Err("Incomplete UTF-32 file".into());
        }
        let text = raw[4..]
            .chunks_exact(4)
            .map(|p| {
                let bytes = p.try_into().unwrap();
                char::from_u32(if le {
                    u32::from_le_bytes(bytes)
                } else {
                    u32::from_be_bytes(bytes)
                })
                .ok_or(binary)
            })
            .collect::<Result<String, _>>()?;
        (if le { "UTF-32 LE" } else { "UTF-32 BE" }, text)
    } else {
        let sample = &raw[..raw.len().min(4096)];
        let bom = matches!(raw, [255, 254, ..] | [254, 255, ..]);
        let zeros = |n| {
            sample
                .iter()
                .skip(n)
                .step_by(2)
                .filter(|&&b| b == 0)
                .count()
        };
        let guess = sample.len() >= 4
            && raw.len().is_multiple_of(2)
            && (zeros(1).max(zeros(0)) * 3 >= sample.len())
            && zeros(1).min(zeros(0)) == 0;
        if bom || guess {
            let le = if bom {
                raw[0] == 255
            } else {
                zeros(1) > zeros(0)
            };
            if !raw.len().is_multiple_of(2) {
                return Err("Incomplete UTF-16 file".into());
            }
            let bytes = &raw[if bom { 2 } else { 0 }..];
            let words = bytes.chunks_exact(2).map(|p| {
                if le {
                    u16::from_le_bytes([p[0], p[1]])
                } else {
                    u16::from_be_bytes([p[0], p[1]])
                }
            });
            let text = char::decode_utf16(words)
                .collect::<Result<String, _>>()
                .map_err(|_| binary)?;
            (
                match (le, bom) {
                    (true, true) => "UTF-16 LE",
                    (false, true) => "UTF-16 BE",
                    (true, false) => "UTF-16 LE raw",
                    _ => "UTF-16 BE raw",
                },
                text,
            )
        } else if let Some(data) = raw.strip_prefix(b"\xef\xbb\xbf") {
            (
                "UTF-8 BOM",
                String::from_utf8(data.to_vec()).map_err(|_| binary)?,
            )
        } else if let Ok(s) = std::str::from_utf8(raw) {
            ("UTF-8", s.into())
        } else {
            if sample.contains(&0) {
                return Err(binary.into());
            }
            let mut detector = chardetng::EncodingDetector::new();
            detector.feed(raw, true);
            let codec = detector.guess(None, false);
            let s = codec
                .decode_without_bom_handling_and_without_replacement(raw)
                .ok_or(binary)?;
            (codec.name(), s.into_owned())
        }
    };
    if text.contains('\0')
        || text
            .chars()
            .take(2048)
            .filter(|c| c.is_control() && !c.is_whitespace() && *c != '\u{1b}')
            .count()
            > 4
    {
        return Err(binary.into());
    }
    if !name.starts_with("UTF-") && encode(name, &text)? != raw {
        return Err("This encoding cannot be saved losslessly. Try another encoding.".into());
    }
    Ok((name, text))
}
pub fn encode(name: &str, text: &str) -> Result<Vec<u8>, String> {
    let bom = std::iter::once('\u{feff}').filter(|_| !name.ends_with("raw"));
    Ok(match name {
        "UTF-8" => text.as_bytes().to_vec(),
        "UTF-8 BOM" => [b"\xef\xbb\xbf", text.as_bytes()].concat(),
        "UTF-16 LE" | "UTF-16 LE raw" => bom
            .map(|c| c as u16)
            .chain(text.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect(),
        "UTF-16 BE" | "UTF-16 BE raw" => bom
            .map(|c| c as u16)
            .chain(text.encode_utf16())
            .flat_map(u16::to_be_bytes)
            .collect(),
        "UTF-32 LE" => bom
            .chain(text.chars())
            .flat_map(|c| (c as u32).to_le_bytes())
            .collect(),
        "UTF-32 BE" => bom
            .chain(text.chars())
            .flat_map(|c| (c as u32).to_be_bytes())
            .collect(),
        _ => {
            let codec = Encoding::for_label(name.as_bytes()).ok_or("Unsupported encoding")?;
            let (bytes, _, loss) = codec.encode(text);
            if loss
                || codec
                    .decode_without_bom_handling_and_without_replacement(&bytes)
                    .as_deref()
                    != Some(text)
            {
                return Err(format!(
                    "Some characters cannot be saved as {name}. Choose File > Save a UTF-8 copy."
                ));
            }
            bytes.into_owned()
        }
    })
}
#[test]
fn legacy() {
    for name in LEGACY {
        assert!(Encoding::for_label(name.as_bytes()).is_some())
    }
    for (name, s) in [
        ("windows-1250", "árvíz"),
        ("Shift_JIS", "日本語"),
        ("windows-1251", "Москва"),
        ("Big5", "中文"),
    ] {
        let data = encode(name, s).unwrap();
        assert_eq!(decode(&data, Some(name)).unwrap().1, s);
    }
    assert!(encode("windows-1252", "🪐").is_err());
}
