//! Image converter for XBM (X BitMap) files.
//!
//! This crate can be used to convert XBM (X BitMap) files to Rust.
//!
//! Source: https://en.wikipedia.org/wiki/X_BitMap)
//!
//! This crate is inteded to be used as a library in a build script.
//!

#![deny(
    missing_docs,
    missing_copy_implementations,
    missing_debug_implementations,
    trivial_numeric_casts,
    unused,
    unsafe_code
)]

mod converted_xbm;
mod xbm_build_image;

use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};

pub use xbm_build_image::XbmBuildImage;
pub use xbm_image::Image;

use crate::converted_xbm::XbmConverterOutput;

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
    pub fn with_file<P: AsRef<Path>>(xbm_file: P, name: impl Into<String>) -> Self {
        let path: PathBuf = xbm_file.as_ref().to_owned();
        Self {
            xbm: FileOrString::File(path),
            name: name.into(),
        }
    }

    /// Creates an XBM convert from raw XBM data.
    pub fn with_string(xbm: &'a str, name: impl Into<String>) -> Self {
        Self {
            xbm: FileOrString::String(xbm),
            name: name.into(),
        }
    }

    /// Converts the provided input into an `XbmImage`.
    pub fn convert_xbm(&self) -> Result<XbmConverterOutput> {
        ensure!(
            is_valid_identifier(&self.name),
            "name is not a valid Rust identifier: {}",
            self.name
        );

        let xbm = match &self.xbm {
            FileOrString::File(file) => {
                let data = std::fs::read(file)
                    .with_context(|| format!("couldn't read XBM file from {file:?}"))?;

                let str = String::from_utf8_lossy(&data);
                XbmBuildImage::parse(&str)
            }
            FileOrString::String(str) => XbmBuildImage::parse(str),
        }
        .with_context(|| "couldn't parse XBM file".to_string())?;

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
