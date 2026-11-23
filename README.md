# Planty
*(This is a new version, the old repo moved [here](https://gitlab.com/ex_nihilo/planty_legacy).)*

Planty is a full automatic robot for plants. It automates task from regular 
watering to seeding. It heavily optimizes the build cost compared to 
[similar projects](https://farm.bot). If you want to know more about the 
development, I (more or less regularly) report the progress in more detail
[on my blog](https://keyi.dev/planty).

# Structure
The Project consists of the Robot itself (including 3D-Models), a custom PCB,
the firmware, and an application to control it.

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
