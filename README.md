<div align="center">

# Dragon Ball Z: Budokai Tenkaichi 3 
PlayStation Portable 

<img width="1573" height="508" alt="Dragon Ball Z Budokai Tenkaichi 3 — PSP banner" src="https://github.com/user-attachments/assets/ab349eb3-c838-4b5f-bcc3-6b8fff89f793">

**An experimental native PlayStation Portable port of the PS2 classic** — built from the USA release's game code and adapted for PSP hardware.

[![Platform](https://img.shields.io/badge/platform-PSP-003791?logo=playstation&logoColor=white)](#)
[![Renderer](https://img.shields.io/badge/renderer-native%20PSP%20GE-2ea44f)](#)
[![Toolchain](https://img.shields.io/badge/toolchain-PSPSDK-orange)](https://pspdev.github.io/)
[![Language](https://img.shields.io/badge/language-C-00599C?logo=c&logoColor=white)](#)
[![Status](https://img.shields.io/badge/status-in%20development-yellow)](#current-status)
[![License](https://img.shields.io/badge/license-AGPL--3.0-blueviolet)](LICENSE)

</div>

---

> [!IMPORTANT]
> **No game files are included here or in the releases.** You need your own legally obtained copy of the USA PS2 release, **SLUS-21678**. Do not share or redistribute game files or builds containing them.

> A work-in-progress native port of **Dragon Ball Z: Budokai Tenkaichi 3** (PlayStation 2, USA release, SLUS-21678). The project builds on [z3xox's Tenkaichi3Decomp](https://github.com/z3xox/Tenkaichi3Decomp) and adapts the matching game code for PSP hardware.

This is an unofficial project and is not affiliated with or endorsed by Bandai Namco, Spike, or the Tenkaichi3Decomp project.

<p align="center">
</p>

## ✨ Current status

The native PSP port is under active development. Current work includes:

- PSP platform and graphics glue, with a native renderer path
- GE-ready geometry caching and repeated fighter-part/stage-mesh handling
- Stage culling and native fast-path stand-ins
- Renderer and decompression self-tests, with PPSSPP used for development and validation

This is **not a finished release**. Features from the Vita/PC ports should not be assumed to work here unless documented and tested in this PSP port. See [CHANGELOG.md](CHANGELOG.md) for recent implementation notes.

## 🎮 Controls

PSP controls are mapped to the PlayStation 2 game's inputs as follows:

| PS2 input | PSP input | Notes |
|---|---|---|
| R2 | D-pad Down | Use Down on the PSP in place of R2. |
| L2 | L | The PSP's L shoulder button acts as L2. |
| R3 | R + L together | Press both shoulder buttons at the same time. |

## 📦 Game files

Use files from your own copy of the **USA release, SLUS-21678**. PAL and Japanese releases are not supported. The port does not distribute the game executable, disc image, models, textures, audio, or other game data.

The current PSP data layout is being developed; the expected layout follows:

```text
ms0:/PSP/GAME/BT3PSP/DATA/SLUS_216.78
ms0:/PSP/GAME/BT3PSP/DATA/BIN/DBZP.BIN
ms0:/PSP/GAME/BT3PSP/DATA/DATA/PZS3US0.AFS
ms0:/PSP/GAME/BT3PSP/DATA/DATA/PZS3US1.AFS
ms0:/PSP/GAME/BT3PSP/DATA/DATA/PZS3US2.AFS
```

Exact runtime paths may change during development. Check the current build and its documentation before installing or packaging a build.

## 🚀 Installation

When an installable build is available:

1. Download it from the [Releases](../../releases) page.
2. Copy the homebrew files to the PSP Memory Stick under `PSP/GAME/` as directed by that release.
3. Copy your own USA disc files into the location required by the build.
4. Launch **Dragon Ball Z: BT3** from the PSP Game menu.

Release availability and installation steps depend on the current development build.

## 🔨 Building

### Requirements

- PSP SDK / [PSPSDK toolchain](https://pspdev.github.io/)
- `psp-gcc`, `psp-g++`, `psp-ar`, and `psp-ld`
- Python 3 and libclang
- `make` or Ninja, depending on the build script
- Your own copy of the USA PS2 disc for game-data-dependent builds

### Build from source

From the repository root, start with the setup and PSP build scripts:

```sh
python3 configure.py
python3 port/psp/build.py
```

The build commands and requirements may evolve. Consult `port/psp/` and the scripts in the repository for the current entry points. Some renderer and host-side tests do not require game disc data.

## 🧪 Testing

The project includes PSP and host-side tests for areas such as:

- PPSSPP renderer output
- `V4-32` unpacking
- Vector-library fast-path stand-ins
- Display-list processing
- Geometry caching and stage culling

Test code is organized under directories such as `port/psp/test/` and `port/tests/`.

## 🗂️ Repository layout

| Path | Contents |
|---|---|
| `port/psp/` | PSP build scripts, linker setup, platform implementation and tests |
| `port/src/` | Shared port compatibility and platform-independent port features |
| `src/` | Game and decompilation sources |
| `include/` | Game headers |
| `docs/` | Decompilation and port documentation |
| `scripts/` | Build and analysis tools |
| `CHANGELOG.md` | Development history and implementation notes |

## 🛣️ Roadmap / limitations

Do not assume these are implemented just because they exist in another port:

- Complete menus, overlays and all game modes
- Full effects and graphics parity with the PS2
- Save-card integration parity
- Mods and external stages
- Widescreen presentation
- Ad hoc or infrastructure multiplayer
- A polished public release package

## 🐛 Troubleshooting and bug reports

- **Game data is not found:** confirm you are using the USA `SLUS-21678` files and the paths expected by your build.
- **The PSP SDK cannot be found:** check that the SDK tools are installed and on `PATH`, and that your PSP SDK environment variables are set correctly.
- **The game freezes or crashes:** include `log.txt`, a PPSSPP log or trace, your PSP model, firmware, and the build version when reporting the problem.
- **A PAL or Japanese disc is rejected:** only the USA release is supported by this port.

## 🙏 Credits

- [z3xox](https://github.com/z3xox) and the contributors to [Tenkaichi3Decomp](https://github.com/z3xox/Tenkaichi3Decomp)
- The authors and contributors of the BT3-Decompiled project
- Spike, developer of Dragon Ball Z: Budokai Tenkaichi 3
- Contributors to the Vita and PC port implementations used as technical references
- Third-party code and data are credited in [THIRD_PARTY.md](THIRD_PARTY.md)

## ⚖️ License and disclaimer

The project is licensed under the [GNU Affero General Public License, version 3](LICENSE); separately licensed compatibility code remains covered by its own notice in [LICENSE-MIT](LICENSE-MIT).

The game's code, executable data, models, textures, audio, and artwork belong to their respective rights holders. This project is unofficial, does not distribute game data, and is not affiliated with or endorsed by the rights holders. You must provide your own legally obtained copy of the game.
