//! compact-core : fondations du moteur Compact (sans interface graphique).
//!
//! Phase 02 : erreurs, détection de format par signature, limites de sécurité
//! et validation des chemins d'entrées (Zip Slip). Les moteurs de compression
//! et de réparation arrivent en Phase 03.

pub mod cancel;
pub mod error;
pub mod format;
pub mod iso_engine;
pub mod limits;
pub mod modify;
pub mod path;
pub mod profile;
pub mod secret;
pub mod ops;
pub mod sevenz;
pub mod tar_engine;
pub mod volumes;
pub mod zip_engine;
pub mod zip_repair;

pub use secret::Secret;
pub use error::{Error, Result};
pub use format::{detect, detect_bytes, Format};
pub use limits::Limits;
pub use path::{safe_join, sanitize_entry_path};








