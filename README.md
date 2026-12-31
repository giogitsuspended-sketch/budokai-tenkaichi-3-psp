<div align="center">

# Dragon Ball Z: Budokai Tenkaichi 3 — PSP 

<img width="1573" height="508" alt="Dragon Ball Z Budokai Tenkaichi 3 — PSP banner" src="https://github.com/user-attachments/assets/ab349eb3-c838-4b5f-bcc3-6b8fff89f793">

[![Platform](https://img.shields.io/badge/platform-PSP-003791?logo=playstation&logoColor=white)](#)
[![Renderer](https://img.shields.io/badge/renderer-native%20PSP%20GE-2ea44f)](#)
[![Toolchain](https://img.shields.io/badge/toolchain-PSPSDK-orange)](https://pspdev.github.io/)
[![Language](https://img.shields.io/badge/language-C-00599C?logo=c&logoColor=white)](#)
[![Language](https://img.shields.io/badge/language-Rust-000000?logo=rust&logoColor=white)](#)
[![Status](https://img.shields.io/badge/status-in%20development-yellow)](#current-status)
[![License](https://img.shields.io/badge/license-AGPL--3.0-blueviolet)](LICENSE)

</div>

---

> [!IMPORTANT]
> This repository does not include the PS2 game executable, disc image, models, textures, audio, video, or other copyrighted game data. You must provide your own legally obtained copy of the USA release (**SLUS-21678**).

## ✨ What this project is

**Designed for the fans, the competitive community, and every member of the PSP community.** From the beginning, this project has aimed to include PSP 1000, 2000, and 3000 users, as well as PPSSPP users, in one shared experience—without leaving anyone out.

The goal is to preserve the essential elements of the other versions of the game, including local multiplayer over ad hoc and online multiplayer with a room-based server for players anywhere. Experimental mod support gives the community room to create and share its own ideas. Multiple interface languages help make the experience accessible to more players.

The combat and platform mechanics are being ported to Rust and C to reduce memory risks and keep the game as smooth as possible on the console. It is a long road, with more optimizations still to come, and community feedback is essential to helping perfect this version over time.

The port is built from two related projects that are compiled separately and joined into one PSP package:

| Project | Purpose |
|---|---|
| `BT3 Port v2/MenuPSP/` | C code for menus, videos, saved settings, PSP features, and online-versus support |
| `BT3 Port v2/RemakePSPAlpha/` | Rust code for combat, effects, character animation, stages, rendering, and audio |

The main build script produces the menu and combat EBOOT packages, exports data from the user's own USA PS2 disc, and combines everything into a PSP game directory.

This is a work in progress. Some parts are only implemented in the development or simulation environments and have not been verified on physical PSP hardware.

## 🗂️ Repository layout

The source snapshot is kept under `BT3 Port v2/`:

- `MenuPSP/` — PSP menu, shared transfer code, combat-facing integration, and host-side tests
- `RemakePSPAlpha/` — combat engine, graphics, data extraction, and battle simulation
- `Conversor/` — Windows scene and model conversion tools
- `generar_todo.sh` — builds the menu, combat code, data, and final package
- `LEEME_PRIMERO.md` — setup and build instructions
- `LEEME_ACTUALIZACION.md` — summary of the latest source snapshot
- `Instrucciones.md` — development notes and remaining work

Additional progress and compatibility documentation is included in `Porcentaje de elementos portados.md`, `Información Historia.md`, and the `Docs/` directories.

## 🚧 Current status

Development has covered large portions of the menu and combat flow, including battle rendering, character animation and forms, stage data, effects, sound, saved settings, and local/online versus infrastructure.

The project also includes:

- Host-side battle and menu tests
- PPSSPP-focused rendering tests
- Data conversion and performance scripts
- An extraction pipeline for a legally owned USA PS2 disc

Not every documented feature has been tested on a real PSP. The source itself clearly identifies unfinished features and validation gaps.

## 🔨 Building

Read `BT3 Port v2/LEEME_PRIMERO.md` before building. The expected environment is Ubuntu under WSL with:

- PSP SDK / pspdev
- Rust nightly `2026-04-13`
- `cargo-psp`
- Python 3 and common build utilities
- Your own USA PS2 disc files

The basic build entry point is:

```sh
cd "BT3 Port v2"
sh generar_todo.sh todo "/path/to/usa-disc-files"
```

After a normal source change, the project can rebuild a single target:

```sh
sh generar_todo.sh pelea
sh generar_todo.sh menu
sh generar_todo.sh union
sh generar_todo.sh juntar
```

See the instructions in `BT3 Port v2/` for exact requirements and the complete build flow.

## 🧪 Testing

```sh
cd BT3 Port\ v2/RemakePSPAlpha/Scripts/simulador_batalla
cargo test

cd BT3 Port\ v2/MenuPSP
sh Logic/construir.sh pc
```

PPSSPP is also used for manual rendering and emulator validation.

## ⚖️ License

The repository source is provided under the license identified by [LICENSE](LICENSE). Separately licensed compatibility code is covered by [LICENSE-MIT](LICENSE-MIT).

## ⚠️ Disclaimer

This is an unofficial community project and is not affiliated with or endorsed by Bandai Namco or Spike. Dragon Ball Z: Budokai Tenkaichi 3 and its game assets belong to their respective rights holders.
