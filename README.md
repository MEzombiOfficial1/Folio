# Folio

A text editor for Windows 10 and 11, written in Rust.

[Download Setup.exe](https://github.com/MEzombiOfficial1/Folio/releases/latest/download/Setup.exe) · [Portable version](https://github.com/MEzombiOfficial1/Folio/releases/latest/download/Folio-portable.zip)

![Folio editing a Lua script in dark mode](assets/folio.png)

## Getting started

Run Setup.exe to install Folio for your Windows account. The installer adds a Start menu shortcut and registers Folio as an option for text files. To make it your default, open Windows Settings, go to Apps > Default apps and choose Folio for .txt.

Drop files on the window or press Ctrl+O. To save an HTML page, press Ctrl+Shift+S, choose All files and type a name like index.html. Folio writes the source exactly as you type it.

| Action | Shortcut |
| --- | --- |
| New tab | Ctrl+N |
| Next tab | Ctrl+Tab |
| Close tab | Ctrl+W |
| Save | Ctrl+S |
| Save as | Ctrl+Shift+S |
| Find and replace | Ctrl+F |
| Next match | F3 |
| Settings | Ctrl+, |
| Change text size | Ctrl with plus or minus |
| Reset text size | Ctrl+0 |

## Fonts and motion

The editor and interface have separate font pickers. Use an installed font or search 2,074 families from [Google Fonts](https://github.com/google/fonts/tree/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9). Selecting an online font downloads that style from GitHub and caches it locally. Documents stay on your machine.

Settings also lets you adjust transition speed, reduce motion and choose how the caret moves. Try Spring with a thin bar or Trail with an underline. Preferences and downloaded fonts live in `%LOCALAPPDATA%\Folio`.

## File support

Folio detects the language from the filename. Use View > Language to change it. Click a message at the bottom of the window to jump to the line.

Lua and JSON use parsers. HTML and XML get tag checks. Other code modes check delimiters. These checks can miss errors or flag valid code. Plain text and Markdown have no syntax checks. Checks pause above 500,000 bytes and highlighting pauses at 1,000,000 bytes. Large files can be slow because the editor lays out the full document.

New files use UTF-8 with Windows line endings. Folio also reads and preserves UTF-8 with a byte order mark and UTF-16 with a byte order mark. Closing a modified tab prompts you to save. There is no crash recovery.

## Build on Windows

Install stable Rust with the Windows build tools. For the installer, add NSIS 3 to your PATH. Run the following in the repository root.

```powershell
cargo test --release --locked
cargo build --release --locked
makensis setup.nsi
```

The editor is in `target\release\folio.exe`. The installer is in the repository root. The optional font download test runs with `cargo test --release --locked -- --include-ignored`.

## License

Folio uses the [MIT license](LICENSE). [Fredoka One](https://github.com/google/fonts/tree/701bd391b1a4b3238de193a8523009ecef1be42c/ofl/fredokaone) is bundled under the [SIL Open Font License](assets/OFL.txt). Other components retain their [own licenses](THIRD_PARTY.txt). See each font's directory in Google Fonts for its license.
