use std::{fs, path::Path};

use crate::{Error, Result, XbmBuildImage};

/// Output after XBM has been converted.
#[derive(Debug)]
pub struct XbmConverterOutput {
    /// The parsed XBM image.
    pub xbm: XbmBuildImage,
    /// The name the output is saved under.
    pub name: String,
}

impl XbmConverterOutput {
    /// Writes the generated Rust code to `<output_directory>/<name>.rs`.
    ///
    /// # Errors
    ///
    /// Returns an error if the Rust code cannot be generated or the file cannot be written.
    pub fn save<P: AsRef<Path>>(&self, output_directory: P) -> Result<()> {
        let path = output_directory
            .as_ref()
            .join(&self.name)
            .with_extension("rs");

        let rust_code = self.xbm.to_rust()?;

        fs::write(&path, rust_code).map_err(|source| Error::Write { path, source })?;

        Ok(())
    }
}
