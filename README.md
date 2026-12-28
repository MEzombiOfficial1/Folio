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
| Go to line | Ctrl+G |
| Settings | Ctrl+, |
| Change text size | Ctrl with plus or minus |
| Reset text size | Ctrl+0 |

## Fonts and motion

Open Settings > Fonts, choose Editor or Interface, then click a font to apply it. The preview changes immediately. Click Default to reset that selection. Use an installed font or search 2,074 families from [Google Fonts](https://github.com/google/fonts/tree/ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9). Selecting an online font downloads that style from GitHub and caches it locally. Documents stay on your machine.

Settings also lets you adjust transition speed, reduce motion and choose how the caret moves. Try Spring with a thin bar or Trail with an underline. Preferences and downloaded fonts live in `%LOCALAPPDATA%\Folio`.

## Updates

Folio checks the public GitHub release page when you open the app and every five minutes while it runs. Turn this off in Settings > Updates. Check now works even if automatic checks are off.

A newer stable build downloads in the background. Folio compares its size and SHA-256 checksum with GitHub's release metadata. Click Restart To Update to reopen your saved files in the new version, or close the app normally to apply it on exit. You can cancel at the save prompt. The executable is unsigned.

Folio 1.1 and earlier need a one-time manual upgrade using Setup.exe.

## File support

Folio recognizes 1,529 extensions and 780 language and format names. It also checks special filenames and script headers. Open text with any other extension as plain text. Search View > Language to override detection. Settings > Editor shows the current mode and encoding and lets you turn on word and character counts. Click a message at the bottom of the window to jump to the line.

Lua and JSON use parsers. HTML and XML get tag checks. Some other code modes check delimiters. Many formats use basic highlighting only. These checks can miss errors or flag valid code. Plain text and Markdown have no syntax checks. Checks pause above 500,000 bytes and highlighting pauses at 1,000,000 bytes. Large files can be slow because the editor lays out the full document.

New files use UTF-8 with Windows line endings. Folio preserves UTF-8, UTF-16, UTF-32 with a byte order mark and many legacy encodings. If a guess looks wrong, use File > Reopen with encoding before editing. File > Save a UTF-8 copy can preserve characters the original encoding cannot store. Binary files and formatted documents such as DOCX and PDF are outside the scope of the editor. Closing a modified tab prompts you to save. There is no crash recovery.

## Build on Windows

Install stable Rust with the Windows build tools. For the installer, add NSIS 3 to your PATH. Run the following in the repository root.

```powershell
cargo test --release --locked
cargo build --release --locked
makensis setup.nsi
```

The editor is in `target\release\folio.exe`. The installer is in the repository root. The optional font and update download tests run with `cargo test --release --locked -- --include-ignored`.

## License

Folio uses the [MIT license](LICENSE). File detection includes data adapted from [GitHub Linguist](https://github.com/github-linguist/linguist/blob/ebda35ed17a8c60935e25f0a9845507b1417e479/lib/linguist/languages.yml) under its [MIT license](assets/linguist-LICENSE.txt). [Fredoka One](https://github.com/google/fonts/tree/701bd391b1a4b3238de193a8523009ecef1be42c/ofl/fredokaone) is bundled under the [SIL Open Font License](assets/OFL.txt). Other components retain their [own licenses](THIRD_PARTY.txt). See each font's directory in Google Fonts for its license.
