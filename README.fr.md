# TuringCheck

[English](README.md)

Des checklists de tests manuels, partagées entre vous et votre assistant de développement.

Développé avec l’IA.

L'assistant liste ce que seul un humain peut vérifier. Vous testez, puis vous validez ou signalez un problème avec une note ou une capture. L'assistant lit vos retours, corrige et clôt la ligne.

- Fonctionne hors ligne : ni compte ni télémétrie.
- Interface en anglais et en français.
- Installeur Windows ou version portable.

## Installation

- **Installeur :** lancez `TuringCheck-<version>-setup.exe`.
- **Portable :** décompressez `TuringCheck-<version>-windows-x64.zip` où vous voulez et lancez `TuringCheck.exe`.

Windows 10 ou 11 (64 bits) avec le composant Microsoft WebView2. Les programmes ne sont pas signés : Windows SmartScreen peut afficher un avertissement la première fois.

## Utilisation

Ouvrez le dossier d'un projet. TuringCheck y garde ses checklists dans un dossier `turingcheck/`. Les réglages et les fichiers joints restent à côté du programme, ou dans votre dossier utilisateur.

Les assistants compatibles avec le Model Context Protocol peuvent utiliser `turingcheck-mcp.exe` : voir [docs/MCP.md](docs/MCP.md).

## Compilation

Prérequis :

- [Rust](https://rustup.rs) (stable) avec les outils de compilation C++ de Microsoft.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), seulement pour l'installeur.

Programmes, écrits dans `release/` :

```bat
build.bat
```

Version portable et installeur, écrits dans `dist/` :

```powershell
powershell -ExecutionPolicy Bypass -File tools/package.ps1
```

Tests :

```powershell
cargo test --workspace
```

## Licence

GPL-3.0-or-later. Voir [LICENSE](LICENSE).
