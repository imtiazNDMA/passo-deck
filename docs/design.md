# Passo Deck: Design

Agreed 2026-12-07 in a planning (grilling) session. This is the reference for what we build and why. Change it when a decision changes, and say why in the commit.

## The car

- 2012 Toyota Passo **KGC30**: 1KR-FE 1.0 L, CVT (P R N D S B), key-free system with a rotary engine switch, VSC, **no Stop & Start**.
- The instrument panel has **no tachometer and no coolant-temperature gauge**, so rpm and coolant °C are the deck's headline readouts.
- The diagnostic socket is **standard OBD-II**: an ELM327 adapter already works with the Torque app (rpm, coolant temp).
- Car reference data (normal ranges, fault codes, fuses) lives in the separate Passo manuals wiki.

## Hard rules

1. **Reversible only.** No drilling, no cutting or splicing wires, no tampering with the car's electronics. Stick-on/clip-on mounts, cables tucked into panel gaps.
2. **Power from the accessory socket** via a good-quality 12 V USB charger (2.4 A+). The socket is live only at ACC/ON, 12 V, 10 A max, 15 A fuse (owner's manual).
3. **Glance-only while moving.** Anything interactive (page changes, clearing codes, settings) works only when the speed is 0.
4. **The deck never needs a phone.**
5. **The display comes with you when you park** (heat: 60–70 °C on the dash in summer; theft). Only the mount stays in the car.

## Budget

- **Rs 10,000 per month.**
- Buy only for the current phase; no stockpiling.
- Save across months for big items rather than buying cheap substitutes.
- Every purchase goes in [`parts-log.md`](parts-log.md) (item, shop, PKR).

## Phases

| # | Phase | Notes |
|---|-------|-------|
| 1 | **OBD dashboard** | This document's main subject |
| 2 | CVT temp + hidden Toyota values | Software only; probed first from the laptop in Python |
| 3 | Parking sensors | Ultrasonic modules on the spare ESP32 dev board; no-drill mounts |
| 4 | Rear camera, then 360° camera | Raspberry Pi bought here (saved up over months) |
| 5 | Offline navigation (GNSS + IMU) | On the Pi |
| 6 | Radar | Last: most expensive, least proven |

Each phase can be re-planned when we reach it. Each module runs on its own. From phase 3 they talk over **ESP-NOW**, and the Pi joins later through an ESP32 bridge.

## Phase 1: OBD dashboard

**Done when:** it runs in the car on every drive for **two weeks** without being touched.

### Hardware (month 1 shopping list, in priority order)

1. **Cheap Yellow Display**, ESP32-2432S028R (original ESP32, so it has Bluetooth Classic; 2.8" 320×240 ILI9341, XPT2046 resistive touch, microSD slot, speaker connector), ideally with its acrylic case
2. microSD card, 16 GB
3. 8 Ω speaker with the CYD speaker plug
4. Good-quality 12 V USB car charger, 2.4 A+
5. USB cable matching the CYD's socket
6. Air-vent / dash-pad mount (can slip to month 2; nothing is installed before the desk build works)

The existing ESP32 dev board is kept for phase 3.

### Software

| Part | Choice |
|------|--------|
| Language (in the car) | **Rust**, std, on ESP-IDF via `esp-idf-svc` (required for Bluetooth Classic) |
| Toolchain | `espup` + `espflash`, native Windows |
| Graphics | `embedded-graphics` + `mipidsi` (ILI9341); touch via `xpt2046` |
| OBD | **Our own** small ELM327/OBD layer (AT commands, PID requests, decoding) |
| Module messages | `serde` + `postcard`, with a leading version byte; defined now, sent from phase 3 |
| Language (laptop) | **Python**: log graphs, baseline ranges, probing hidden values (`python-OBD`), ELM327 emulator |

Repository layout:

```
passo-deck/
  deck-core/   plain Rust: OBD decoding, polling scheduler, thresholds, log format, message format. Tested with cargo test on the PC
  deck-cyd/    firmware: Bluetooth, display, touch, SD, speaker; calls into deck-core
  tools/       Python scripts (analysis, probing, emulator setup)
  docs/        this design, parts log
```

`deck-cyd` is **excluded** from the root Cargo workspace. It builds only for the ESP32 (target `xtensa-esp32-espidf`, `esp` toolchain), so it has its own `rust-toolchain.toml` and `.cargo/config.toml`, and uses `deck-core` through a path dependency. That keeps `cargo test` at the repo root a plain PC build of `deck-core`. (Changed 2026-12-07 from "one workspace with both crates", which would make every root `cargo test` try to build the firmware for the PC.)

### First milestone: the Bluetooth test

Week 1 is a single program: connect to the ELM327 over Bluetooth Classic (SPP) from Rust, send `ATZ`, and receive `ELM327 v…`. `esp-idf-svc` has an SPP module but no published examples, so this is the riskiest step. **Fallback** if it fails after about two weeks: switch to a **Wi-Fi ELM327** (plain TCP, well supported in Rust). The board and language stay the same.

### Behaviour

- **Start-up:** key to ACC → the deck boots and shows "Connecting…", then auto-connects to the adapter. **Live data within ~15 s.**
- **Dropouts:** silent auto-reconnect; the log marks the gap.
- **Adapter ownership:** the deck is the adapter's default connection. Torque's auto-connect is turned off; Torque is only used for deliberate comparisons.
- **Supported values:** asked from the ECU at connect time ("supported PIDs" query); tiles for unsupported values are hidden. Torque screenshots are a cross-check.
- **Pages:**
  - **Drive** (default, the only page while moving): rpm arc gauge, coolant °C (large), battery voltage, warning banner.
  - **Engine health:** short/long fuel trims, intake air temp, engine load, manifold pressure, ignition timing, distance with the check-engine light on.
  - **Faults:** stored codes with plain-English meanings; clear codes (stopped only).
  - A warning takes over the screen whatever page is showing.
- **Polling priorities:**
  - rpm about 5 times a second
  - coolant, voltage, load once a second
  - trims, intake temp, manifold pressure, timing every 2–3 s
  - fault codes at connect, then every minute
- **Alerts:** two levels (caution / stop now) with distinct beeps on the speaker. Thresholds start from the manual's normal ranges (e.g. coolant normal 80–102 °C) and are **set from the car's own two-week baseline**.
- **Logging:** one CSV per drive on microSD, every value once a second, flushed so a key-off power cut loses at most the last second.
- **Robustness:** hardware watchdog and brownout detection enabled; recovers to live data with no button presses.

### Development

- Day-to-day work happens at the desk against an **ELM327 emulator** on the laptop (Python `ELM327-emulator`), extended with replies recorded from the real car.
- The car is used for checkpoints.
- `deck-core` logic (decoding, scheduling, thresholds) is unit-tested on the PC with recorded adapter replies.

## Videos and privacy

- **Phase 1 episodes:**
  1. The plan, the rules, the budget
  2. "Rust talks to my car" (the Bluetooth test)
  3. Building the dashboard at the desk with the emulator
  4. In-car install + two weeks of data, with graphs
- Reels for small wins in between. Film from day one, failures included.
- Visual quality (clean case, good-looking dashboard) counts as a requirement.
- Blur the number plate and VIN. The repo gets **example logs only**, never real drive logs. Location data (from phase 5) is scrubbed near home before sharing.

## Licence

MIT OR Apache-2.0.
