# TuringCheck

[Français](README.fr.md)

Manual test checklists, shared between you and your coding assistant.

Developed with AI.

The assistant lists what only a human can check. You test, then validate or report a problem with a note or a screenshot. The assistant reads your feedback, fixes and closes the line.

- Works offline: no account, no telemetry. Only the optional update module, off until you agree, contacts the GitHub page of the project.
- English and French interface.
- Windows and Linux, installed or portable.

## Install

### Windows

- **Installer:** run `TuringCheck-<version>-setup.exe`.
- **Portable:** unzip `TuringCheck-<version>-windows-x64.zip` anywhere and run `TuringCheck.exe`.

Windows 10 or 11 (64-bit) with the Microsoft WebView2 runtime. The programs are not signed, so Windows SmartScreen may show a warning the first time.

### Linux

- **Debian, Ubuntu and derivatives:** `sudo apt install ./TuringCheck-<version>-linux-x64.deb`.
- **Portable:** extract `TuringCheck-<version>-linux-x64.tar.gz` anywhere and run `./turingcheck`. It needs WebKitGTK 4.1 (`libwebkit2gtk-4.1-0`, `webkit2gtk-4.1` or `webkit2gtk4.1`, depending on the distribution).

64-bit PC (x86_64), Ubuntu 22.04 or newer, or another distribution of the same age. On a Wayland desktop:

- TuringCheck runs through XWayland, so that the pinned widget can stay on top. Start it with `GDK_BACKEND=wayland` to change that.
- Global shortcuts may only answer while an X11 window is active: this is a limit of Wayland.
- The system may ask for your permission before a screen capture.

The blur behind the pinned widget only exists on Windows.

## Use

Open a project folder. TuringCheck keeps its checklists in a `turingcheck/` folder inside it. Settings and attached files stay in your user folder, or next to the program for the portable version.

Select several elements with Ctrl or Shift + click, double-click a text to edit it, and hold Ctrl with the mouse wheel to resize the lists. Labels, sizes and modules are in the settings.

Assistants that support the Model Context Protocol can use `turingcheck-mcp`: see [docs/MCP.md](docs/MCP.md).

## Build

### Windows

Requirements:

- [Rust](https://rustup.rs) (stable) with the Microsoft C++ build tools.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), only to build the installer.

Programs, written to `release/`:

```bat
build.bat
```

Portable package and installer, written to `dist/<version>/`:

```powershell
powershell -ExecutionPolicy Bypass -File tools/package.ps1
```

### Linux

Requirements: [Rust](https://rustup.rs) (stable) and, on Debian or Ubuntu:

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libdbus-1-dev libwayland-dev
```

Programs, written to `release/`, then packages, written to `dist/<version>/` (Debian or Ubuntu only):

```bash
./build.sh
tools/package.sh
```

### Tests

```powershell
cargo test --workspace
```

## Files

| Folder or file | Role |
|---|---|
| `core/` | Engine: checklists, notes, archive, journal, settings, backup and updates; tests in `core/tests/` |
| `app/` | Desktop window (Tauri): pinned widget, global shortcuts, screen capture, notifications |
| `ui/` | Interface shown by the window (HTML, CSS, JavaScript), in English and French |
| `mcp/` | Tools for assistants (Model Context Protocol server) |
| `devserver/` | Test-only server, to use the interface in a browser |
| `installer/` | Windows installer and Linux desktop entry |
| `tools/` | Scripts that write the packages |
| `docs/` | Documentation of the assistant tools |
| `build.bat`, `build.sh` | Build the programs on Windows and Linux |

## Licence

GPL-3.0-or-later. See [LICENSE](LICENSE).
