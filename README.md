# 🌱 Planty
[![Pipeline status](https://gitlab.com/ex_nihilo/planty/badges/main/pipeline.svg)](https://gitlab.com/ex_nihilo/planty/-/pipelines)
[![Live demo](https://img.shields.io/badge/demo-Open%20Garden-brightgreen)](https://planty.keyi.dev/demo/)
[![Blog](https://img.shields.io/badge/blog-keyi.dev%2Fplanty-orange)](https://keyi.dev/planty)
[![Rust edition 2024](https://img.shields.io/badge/rust-edition%202024-informational?logo=rust)](https://doc.rust-lang.org/edition-guide/rust-2024/)

Planty is a full automatic robot for plants. It automates task from regular 
watering to seeding. It heavily optimizes the build cost compared to 
[similar projects](https://farm.bot). If you want to know more about the 
development, I report the current progress in more detail on
[my blog](https://keyi.dev/planty).

**Also try the [demo](https://planty.keyi.dev/demo/)!**

# Repository layout
| Directory      | Contents                                                        |
|----------------|-----------------------------------------------------------------|
| `Board/`       | Custom PCB (KiCad)                                              |
| `Models/`      | 3D models of the robot (FreeCAD)                                |
| `firmware/`    | Firmware for the ESP32 (`async`, `no_std` Rust)                 |
| `protocol/`    | Shared library for communication between app and robot |
| `open-garden/` | Control app, runs natively and in the browser (WebAssembly)     |

## Board
The electrical parts and their connections have become complex enough that a custom PCB makes sense. The design is still under development. Features:
- ESP32-S31 RISC-V dual core CPU (built-in WIFI)
- 4x stepper motor driver slots
- 2x generic purpose relay (one for the pump, one intended for later use)
- 1x USB-C OTG
- 1x USB-C debug
- 1x Micro SD Card reader (data logging and saving)
- 1x RS485 converter (for advanced sensors e.g. NPK)

## Design
Design files and 3D models are in `Models/` and can be opened in FreeCAD.

### Open Garden (desktop)
On Linux you need a few system libraries first, for example on Debian/Ubuntu:
 
```sh
sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```
 
Then run it from the repository root:
 
```sh
cargo run --release -p planty-open-garden
```
 
### Open Garden (web)
 
Install [Trunk](https://trunkrs.dev/) and the WebAssembly target, then serve
the app locally:
 
```sh
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
cd open-garden
trunk serve
```
 
The app is served under `/demo/` (see `Trunk.toml`), so open
<http://127.0.0.1:8080/demo/>.
 

### Firmware
 
The firmware needs the nightly toolchain, which is selected automatically by
`firmware/rust-toolchain.toml`. **Cargo has to be run from inside `firmware/`,
otherwise the build fails.**
 
```sh
cd firmware
cargo build --release
```
 
To flash a connected board, install [espflash](https://github.com/esp-rs/espflash)
and run:
 
```sh
cargo run --release
```


*(This is a new version, the old repo moved [here](https://gitlab.com/ex_nihilo/planty_legacy).)*
