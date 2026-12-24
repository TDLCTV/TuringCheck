# TuringCheck

[English](README.md)

Des checklists de tests manuels, partagées entre vous et votre assistant de développement.

Développé avec l’IA.

L'assistant liste ce que seul un humain peut vérifier. Vous testez, puis vous validez ou signalez un problème avec une note ou une capture. L'assistant lit vos retours, corrige et clôt la ligne.

- Fonctionne hors ligne : ni compte ni télémétrie. Seul le module facultatif de mise à jour, coupé tant que vous ne l'acceptez pas, contacte la page GitHub du projet.
- Interface en anglais et en français.
- Windows et Linux, installé ou portable.

## Installation

### Windows

- **Installeur :** lancez `TuringCheck-<version>-setup.exe`.
- **Portable :** décompressez `TuringCheck-<version>-windows-x64.zip` où vous voulez et lancez `TuringCheck.exe`.

Windows 10 ou 11 (64 bits) avec le composant Microsoft WebView2. Les programmes ne sont pas signés : Windows SmartScreen peut afficher un avertissement la première fois.

### Linux

- **Debian, Ubuntu et dérivés :** `sudo apt install ./TuringCheck-<version>-linux-x64.deb`.
- **Portable :** décompressez `TuringCheck-<version>-linux-x64.tar.gz` où vous voulez et lancez `./turingcheck`. WebKitGTK 4.1 est nécessaire (`libwebkit2gtk-4.1-0`, `webkit2gtk-4.1` ou `webkit2gtk4.1` selon la distribution).

PC 64 bits (x86_64), Ubuntu 22.04 ou plus récent, ou une autre distribution du même âge. Sur un bureau Wayland :

- TuringCheck passe par XWayland, pour que le widget épinglé puisse rester au premier plan. Lancez-le avec `GDK_BACKEND=wayland` pour changer cela.
- Les raccourcis globaux peuvent ne répondre que si une fenêtre X11 est active : c'est une limite de Wayland.
- Le système peut demander votre accord avant une capture d'écran.

Le flou derrière le widget épinglé n'existe que sous Windows.

## Utilisation

Ouvrez le dossier d'un projet. TuringCheck y garde ses checklists dans un dossier `turingcheck/`. Les réglages et les fichiers joints restent dans votre dossier utilisateur, ou à côté du programme pour la version portable.

Sélectionnez plusieurs éléments avec Ctrl ou Maj + clic, double-cliquez sur un texte pour le modifier, et tenez Ctrl avec la molette pour changer la taille des listes. Étiquettes, tailles et modules sont dans les paramètres.

Les assistants compatibles avec le Model Context Protocol peuvent utiliser `turingcheck-mcp` : voir [docs/MCP.md](docs/MCP.md).

## Compilation

### Windows

Prérequis :

- [Rust](https://rustup.rs) (stable) avec les outils de compilation C++ de Microsoft.
- [Inno Setup 6](https://jrsoftware.org/isinfo.php), seulement pour l'installeur.

Programmes, écrits dans `release/` :

```bat
build.bat
```

Version portable et installeur, écrits dans `dist/<version>/` :

```powershell
powershell -ExecutionPolicy Bypass -File tools/package.ps1
```

### Linux

Prérequis : [Rust](https://rustup.rs) (stable) et, sous Debian ou Ubuntu :

```bash
sudo apt install build-essential pkg-config libwebkit2gtk-4.1-dev libdbus-1-dev libwayland-dev
```

Programmes, écrits dans `release/`, puis paquets, écrits dans `dist/<version>/` (Debian ou Ubuntu seulement) :

```bash
./build.sh
tools/package.sh
```

### Tests

```powershell
cargo test --workspace
```

## Fichiers

| Dossier ou fichier | Rôle |
|---|---|
| `core/` | Moteur : checklists, notes, archive, journal, réglages, sauvegarde et mises à jour ; tests dans `core/tests/` |
| `app/` | Fenêtre du logiciel (Tauri) : fenêtre épinglée, raccourcis globaux, capture d'écran, notifications |
| `ui/` | Interface affichée par la fenêtre (HTML, CSS, JavaScript), en anglais et en français |
| `mcp/` | Outils pour les assistants (serveur Model Context Protocol) |
| `devserver/` | Serveur réservé aux tests, pour utiliser l'interface dans un navigateur |
| `installer/` | Installeur Windows et entrée de menu Linux |
| `tools/` | Scripts qui écrivent les paquets |
| `docs/` | Documentation des outils pour les assistants |
| `build.bat`, `build.sh` | Compilent les programmes sous Windows et Linux |

## Licence

GPL-3.0-or-later. Voir [LICENSE](LICENSE).
