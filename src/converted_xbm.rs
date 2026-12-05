use std::path::{Path, PathBuf};

use crate::XbmImage;

/// Output after XBM has been converted.
#[derive(Debug)]
pub struct XbmConverterOutput {
    pub xbm: XbmImage,
    pub name: String,
}

impl XbmConverterOutput {
    fn rust_file_path(&self, output_directory: &Path) -> PathBuf {
        let file_name = self.name.to_ascii_lowercase();
        output_directory.join(file_name).with_extension("rs")
    }
}
