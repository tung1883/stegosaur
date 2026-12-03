//! Hide encrypted files inside images, audio and text.
//!
//! The secret is encrypted with ChaCha20-Poly1305 under a key derived from your passphrase with
//! scrypt, protected with Reed-Solomon error correction, and spread over places in the cover that the
//! key chooses.
//!
//! ```
//! use stegosaur::{container, Config, ImageCarrier};
//!
//! # fn main() -> stegosaur::Result<()> {
//! let mut cover = ImageCarrier::from_rgb(64, 64, vec![128; 64 * 64 * 3])?;
//! let config = Config::default();
//! container::embed_single(&mut cover, b"passphrase", b"attack at dawn", &config)?;
//! assert_eq!(container::extract_single(&cover, b"passphrase", &config)?, b"attack at dawn");
//! # Ok(())
//! # }
//! ```
//!
//! # What it does not protect against
//!
//! Nobody outside the project has audited this crate. Its built-in detectors are classical ones, and a
//! modern machine-learning detector can find more. Recompressing or resizing a file destroys the secret.
//!
//! # Stability
//!
//! Before 1.0 a new minor version may change the API. Files written by earlier versions keep opening;
//! the test suite holds frozen examples. The `app` feature and the modules hidden from these pages are
//! shared with Stegosaur's own programs and may change in any release.

pub mod analysis;
pub mod carrier;
pub mod container;
pub mod distribute;
pub mod error;
pub mod jpeg;
pub mod linguistic;

/// The service layer of Stegosaur's own programs. Not a stable API.
#[cfg(feature = "app")]
pub mod app;

#[doc(hidden)]
pub mod cancel;
#[doc(hidden)]
pub mod corpora;
#[doc(hidden)]
pub mod crypto;
#[doc(hidden)]
pub mod ecc;
#[doc(hidden)]
pub mod embed;
#[doc(hidden)]
pub mod overflow;
#[doc(hidden)]
pub mod shamir;
#[doc(hidden)]
pub mod tag;

mod gf;
mod stc;

pub use carrier::{AnyCarrier, Carrier, ImageCarrier, Mode, WavCarrier};
pub use container::{Config, Layout};
pub use crypto::KdfParams;
pub use error::{Error, MediaError, Result};
pub use jpeg::JpegCarrier;
