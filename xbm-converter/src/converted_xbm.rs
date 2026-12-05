use std::{fs, path::Path};

use crate::{Error, Result, XbmBuildImage};

/// Output after XBM has been converted.
///
/// Created with [`XbmConverter::convert_xbm`](crate::XbmConverter::convert_xbm).
///
/// ```
/// use xbm_converter::XbmConverter;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let output = XbmConverter::from_str(
///     "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff };",
///     "a",
/// )
/// .convert_xbm()?;
///
/// assert_eq!(output.name, "a");
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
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
    ///
    /// ```
    /// use xbm_converter::XbmConverter;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let output = XbmConverter::from_str(
    ///     "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff };",
    ///     "save_example",
    /// )
    /// .convert_xbm()?;
    ///
    /// let dir = std::env::temp_dir();
    /// output.save(&dir)?;
    /// assert!(dir.join("save_example.rs").exists());
    /// std::fs::remove_file(dir.join("save_example.rs"))?;
    /// # Ok(())
    /// # }
    /// ```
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
