# Passo Deck

A modular, fully reversible cyberdeck for a 2012 Toyota Passo (KGC30, 1KR-FE), built on a budget of Rs 10,000 a month and documented on YouTube and Instagram.

No drilling, no wiring changes, nothing touching the car's electronics. Everything plugs in, clips on and comes out again.

**Phase 1 (in progress):** an OBD-II dashboard on a Cheap Yellow Display (ESP32-2432S028R), written in Rust. It shows the values this car's instrument panel doesn't (rpm, coolant temperature, battery voltage, fuel trims and more), gives audible warnings, and logs every drive.

Later phases: hidden Toyota values (CVT temperature), parking sensors, 360° camera, offline navigation, radar.

- [Design](docs/design.md): decisions, rules and phase plan
- [Parts log](docs/parts-log.md): what was bought, where, for how much

## Building

| What | Needs | Command |
|------|-------|---------|
| Test the core logic on a PC | Rust (`rustup`) | `cargo test` (repo root) |
| Build and flash the firmware | `espup install`, `cargo install ldproxy espflash` | `cd deck-cyd` then `cargo run --release` |

The first firmware build downloads ESP-IDF (several GB) and takes a while.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT licence](LICENSE-MIT), at your option.
