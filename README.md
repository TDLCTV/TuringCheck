# TuringCheck

[Français](README.fr.md)

Manual test checklists, shared between you and your coding assistant.

Developed with AI.

The assistant lists what only a human can check. You test, then validate or report a problem with a note or a screenshot. The assistant reads your feedback, fixes and closes the line.

- Works offline: no account, no telemetry.
- English and French interface.
- Windows installer or portable version.

## Install

- **Installer:** run `TuringCheck-<version>-setup.exe`.
- **Portable:** unzip `TuringCheck-<version>-windows-x64.zip` anywhere and run `TuringCheck.exe`.

Windows 10 or 11 (64-bit) with the Microsoft WebView2 runtime. The programs are not signed, so Windows SmartScreen may show a warning the first time.

## Use

Open a project folder. TuringCheck keeps its checklists in a `turingcheck/` folder inside it. Settings and attached files stay next to the program, or in your user folder.

Assistants that support the Model Context Protocol can use `turingcheck-mcp.exe`: see [docs/MCP.md](docs/MCP.md).

## Build

Requirements:

- [Rust](https://rustup.rs) (stable) with the Microsoft C++ build tools.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), only to build the installer.

Programs, written to `release/`:

```bat
build.bat
```

Portable package and installer, written to `dist/`:

```powershell
powershell -ExecutionPolicy Bypass -File tools/package.ps1
```

Tests:

```powershell
cargo test --workspace
```

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE).
