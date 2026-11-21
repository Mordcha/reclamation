//! Small core for the Reclamation spike.
//!
//! The change log on disk is the record of truth. SQLite is an index rebuilt
//! from that log. Photos are JPEG files named by their SHA-256. Sync copies
//! each device's own new files to a WebDAV folder and merges by
//! last-writer-wins on a hybrid logical timestamp.

mod contrast;
mod error;
mod hlc;
mod index;
mod logstore;
mod maptiles;
mod photos;
mod webdav;

pub mod core;

pub use contrast::{contrast_ratio, palette_failures, test_screen_tones, Rgb, MIN_TAP_PX};
pub use core::{Core, OpenOptions, SyncReport, VERSION};
pub use error::{Error, Result};
pub use hlc::{Clock, HlcStamp, ManualClock, SystemClock, MAX_SKEW_MS};
pub use logstore::Event;
pub use maptiles::{latlon_to_tile, latlon_to_world_px, write_mbtiles, MapTiles};
pub use photos::{solid_jpeg, PhotoStore};
pub use webdav::WebDav;
