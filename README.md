# Planty
*(This is a new version, the old repo moved [here](https://gitlab.com/ex_nihilo/planty_legacy).)*

Planty is a full automatic robot for plants. It automates task from regular 
watering to seeding. It heavily optimizes on build costs. If you want to know
more about the development, I'll intent to report the progress more detailed
[here](https://keyi.dev/planty).

# Structure
As a large project there are several intertwined components.

## Board
The electrical parts and their connections have gotten so complex that we've
decided that a custom PCB is useful. The PCB design files (KiCad) are located in
board and are under development. The board features include
- ESP32-S31 RISC-V dual core CPU (built-in WIFI)
- 4x stepper motor driver slots
- 2x generic purpose relay (one for the pump, one intended for later use)
- 1x USB-C OTG
- 1x USB-C debug
- 1x Micro SD Card reader (for data logging and saving)
- 1x RS485 converter (for advanced sensors e.g. NPK)

## Design
Design files and 3D models can be found in the models directory. These can be
opened in FreeCAD.

## Firmware
The firmware is written in `async` `no-std` Rust. To build the firmware you need
to run cargo in the corresponding directory, else the build will fail!
