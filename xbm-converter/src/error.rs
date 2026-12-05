use std::{num::ParseIntError, path::PathBuf};

use thiserror::Error;

/// A specialized `Result` type for `xbm-converter`.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur while converting XBM data to Rust.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// The name is not a valid Rust identifier.
    #[error("name is not a valid Rust identifier: {0}")]
    InvalidName(String),

    /// The XBM file could not be read.
    #[error("couldn't read XBM file from {path:?}")]
    Read {
        /// The path that could not be read.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The generated Rust file could not be written.
    #[error("couldn't write generated Rust file to {path:?}")]
    Write {
        /// The path that could not be written.
        path: PathBuf,
        /// The underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// A `#define` for the given suffix (e.g. `_width`) was not found.
    #[error("missing `#define` ending in `{0}`")]
    MissingDefine(&'static str),

    /// A `#define` line did not have the expected form.
    #[error("unexpected `#define` line: `{0}`")]
    UnexpectedDefine(String),

    /// The `static unsigned char` declaration of the image data was not found.
    #[error("missing `static unsigned char` declaration")]
    MissingDeclaration,

    /// The image data does not end with `};`.
    #[error("expected XBM data to end with `}};`")]
    UnterminatedData,

    /// A value in the image data is not a valid hexadecimal byte.
    #[error("invalid hex value `{value}`")]
    InvalidHex {
        /// The value that could not be parsed.
        value: String,
        /// The underlying parse error.
        #[source]
        source: ParseIntError,
    },

    /// The image width or height is zero.
    #[error("image width and height must be non-zero, got {width}x{height}")]
    ZeroDimensions {
        /// The image width in pixels.
        width: usize,
        /// The image height in pixels.
        height: usize,
    },

    /// The number of image bytes does not match the dimensions.
    #[error("expected {expected} image bytes for {width}x{height} image, got {actual}")]
    ByteCount {
        /// The image width in pixels.
        width: usize,
        /// The image height in pixels.
        height: usize,
        /// The number of bytes the dimensions require.
        expected: usize,
        /// The number of bytes found in the input.
        actual: usize,
    },

    /// A byte of the image could not be written as a Rust literal.
    #[error("invalid literal `{0}` in generated code")]
    InvalidLiteral(String),

    /// The generated Rust code could not be formatted.
    #[error("failed to format generated Rust code")]
    Format(#[from] rust_format::Error),
}
