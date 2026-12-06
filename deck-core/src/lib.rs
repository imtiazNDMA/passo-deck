//! Hardware-free core of the Passo Deck.
//!
//! Everything here is plain Rust so it can be unit-tested on a PC with
//! `cargo test`, then used unchanged by the `deck-cyd` firmware.

pub mod obd;
