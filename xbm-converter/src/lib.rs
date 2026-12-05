//! Image converter for XBM (X BitMap) files.
//!
//! This crate converts XBM (X BitMap) files to Rust source code. It is intended to be used as a
//! library in a build script.
//!
//! The generated code uses the [`Image`] type from the `xbm-image` crate, so the crate using the
//! generated code must depend on `xbm-image`. Generated code is formatted with `rustfmt`, so
//! `rustfmt` must be installed.
//!
//! Source: <https://en.wikipedia.org/wiki/X_BitMap>
//!
//! # Example
//!
//! In `build.rs`:
//!
//! ```no_run
//! use std::path::PathBuf;
//! use xbm_converter::XbmConverter;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     println!("cargo:rerun-if-changed=assets/battery.xbm");
//!
//!     XbmConverter::from_file("assets/battery.xbm", "battery")
//!         .convert_xbm()?
//!         .save("./src/generated/")?;
//!
//!     Ok(())
//! }
//! ```

#![deny(
    missing_docs,
    missing_copy_implementations,
    missing_debug_implementations,
    trivial_numeric_casts,
    unused,
    unsafe_code
)]

mod converted_xbm;
mod error;
mod xbm_build_image;

use std::path::{Path, PathBuf};

pub use converted_xbm::XbmConverterOutput;
pub use error::{Error, Result};
pub use xbm_build_image::XbmBuildImage;
pub use xbm_image::Image;

#[derive(Debug)]
enum FileOrString<'a> {
    File(PathBuf),
    String(&'a str),
}

/// XBM image converter.
#[derive(Debug)]
pub struct XbmConverter<'a> {
    xbm: FileOrString<'a>,
    name: String,
}

impl<'a> XbmConverter<'a> {
    /// Creates an XBM converter from an XBM file.
    /// Name is used for the output filename when saved with [`save()`].
    pub fn from_file<P: AsRef<Path>>(xbm_file: P, name: impl Into<String>) -> Self {
        let path: PathBuf = xbm_file.as_ref().to_owned();
        Self {
            xbm: FileOrString::File(path),
            name: name.into(),
        }
    }

    /// Creates an XBM converter from raw XBM data.
    /// Name is used for the output filename when saved with [`save()`].
    pub fn from_str(xbm: &'a str, name: impl Into<String>) -> Self {
        Self {
            xbm: FileOrString::String(xbm),
            name: name.into(),
        }
    }

    /// Converts the provided input into an [`XbmConverterOutput`].
    ///
    /// # Errors
    ///
    /// Returns an error if the name is not a valid Rust identifier, if the file cannot be read,
    /// or if the XBM data cannot be parsed.
    pub fn convert_xbm(&self) -> Result<XbmConverterOutput> {
        if !is_valid_identifier(&self.name) {
            return Err(Error::InvalidName(self.name.clone()));
        }

        let xbm = match &self.xbm {
            FileOrString::File(file) => {
                let data = std::fs::read(file).map_err(|source| Error::Read {
                    path: file.clone(),
                    source,
                })?;

                let str = String::from_utf8_lossy(&data);
                XbmBuildImage::parse(&str)?
            }
            FileOrString::String(str) => XbmBuildImage::parse(str)?,
        };

        Ok(XbmConverterOutput {
            xbm,
            name: self.name.clone(),
        })
    }
}

fn is_valid_identifier(ident: &str) -> bool {
    ident.starts_with(|c: char| c.is_ascii_alphabetic())
        && ident.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
