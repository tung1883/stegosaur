//! The one error type of the library.

use thiserror::Error;

/// A failure inside the image or audio codec. Its text and source are kept; its type is not, so a new
/// codec version is not a breaking change here.
#[derive(Debug)]
pub struct MediaError(Box<dyn std::error::Error + Send + Sync>);

impl MediaError {
    pub(crate) fn new(error: impl std::error::Error + Send + Sync + 'static) -> Self {
        Self(Box::new(error))
    }
}

impl std::fmt::Display for MediaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for MediaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.0.source()
    }
}

/// Everything that can go wrong. More variants may be added.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A file could not be read or written.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    /// An image could not be decoded or encoded.
    #[error("image: {0}")]
    Image(MediaError),
    /// A WAV file could not be decoded or encoded.
    #[error("wav: {0}")]
    Wav(MediaError),
    /// The cover is too small for the secret.
    #[error("payload needs {needed} bytes but carrier holds {available}")]
    Capacity {
        /// bytes the secret takes once sealed
        needed: usize,
        /// bytes the cover can hold
        available: usize,
    },
    /// Nothing opened. A wrong passphrase looks the same as a file with nothing in it, on purpose.
    #[error("no payload found (wrong passphrase, wrong layout, or nothing embedded)")]
    NoPayload,
    /// The format or operation is not supported.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// An argument or file did not make sense.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// The caller asked the job to stop.
    #[error("stopped")]
    Cancelled,
    /// Encryption or decryption failed.
    #[error("crypto failure")]
    Crypto,
}

impl Error {
    pub(crate) fn image(error: image::ImageError) -> Self {
        Self::Image(MediaError::new(error))
    }

    pub(crate) fn wav(error: hound::Error) -> Self {
        Self::Wav(MediaError::new(error))
    }
}

/// `Result` with the library's [`Error`](enum@Error).
pub type Result<T> = std::result::Result<T, Error>;
