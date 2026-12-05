use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::XbmBuildImage;

/// Output after XBM has been converted.
#[derive(Debug)]
pub struct XbmConverterOutput {
    pub xbm: XbmBuildImage,
    pub name: String,
}

impl XbmConverterOutput {
    pub fn save<P: AsRef<Path>>(&self, output_directory: P) -> Result<()> {
        let file_name = self.name.to_ascii_lowercase();
        let file_path = output_directory
            .as_ref()
            .join(file_name)
            .with_extension("rs");

        let rust_code = self
            .xbm
            .to_rust()
            .with_context(|| "Failed to produce rust output")?;

        fs::write(file_path, rust_code)?;

        Ok(())
    }
}
