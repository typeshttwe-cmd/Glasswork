//! Platform-independent logic for Glasswork: the settings model and its
//! persistence, presets and themes, the Spotlight calculator, fuzzy matching,
//! duration parsing and the extension manifest format.
//!
//! Nothing here touches Windows APIs, so all of it is unit-tested on any host.

pub mod calc;
pub mod duration;
pub mod environments;
pub mod superkey;
pub mod keys;
pub mod tiling;
pub mod extensions;
pub mod fuzzy;
pub mod profiles;
pub mod settings;
pub mod spectrum;
pub mod store;
pub mod studio;
pub mod themes;
pub mod units;

pub use settings::Settings;
