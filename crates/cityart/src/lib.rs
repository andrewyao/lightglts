//! Sydney drawn: its ground, its skyline, and one Opera House shell, baked
//! from `lightcity`'s map into a file lightrender's `model` reads, and a
//! shader for the walls of the low buildings a game draws itself.
//!
//! Drawn from map data © OpenStreetMap contributors, under the ODbL. Show
//! that credit in any game that uses it.

/// The models in `SYDNEY`, in its order. Pass their `ModelInfo::plain` to
/// lightrender's `install` at the same place in the order of files.
///
/// `sydney` is the ground and every building `lightcity::sydney::in_model`
/// holds, in the map's metres about its origin, clear where there is water.
/// `shell` is one vault, 1 by 1 by 1, its foot at the origin, rising toward
/// +Z.
pub const MODELS: [&str; 2] = ["sydney", "shell"];

/// The model file, an LSPR.
pub const SYDNEY: &[u8] = include_bytes!("../assets/sydney.bin");

/// `fn custom_waterfront(s: CustomIn) -> CustomOut`: a low building's walls
/// as rows of windows, a storey each, some lit, and its roof as sheets of
/// tin. A game puts this in the WGSL it installs and calls it from its own
/// `custom_surface`. It lines the windows of neighbouring boxes up across
/// their joins, which takes a world at `lightcity::sydney::SCALE`.
pub const WATERFRONT: &str = include_str!("waterfront.wgsl");
