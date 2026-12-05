use std::str::{FromStr, Lines};

use crate::{Error, Result};
use proc_macro2::{Literal, TokenStream};
use quote::quote;
use rust_format::{Formatter, RustFmt};

const C_DEFINE_PREFIX: &str = "#define";
const C_STATIC_UNASIGNED_CHAR: &str = "static unsigned char";

/// An XBM image.
///
/// Created with [`XbmBuildImage::parse`].
///
/// ```
/// use xbm_converter::XbmBuildImage;
///
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let image = XbmBuildImage::parse(
///     "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff };",
/// )?;
///
/// assert_eq!(image.byte_width(), 1);
/// assert!(image.to_rust()?.contains("IMAGE_DATA"));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XbmBuildImage {
    width: usize,
    height: usize,
    image_bytes: Vec<u8>,
}

impl XbmBuildImage {
    /// Parses an xbm image from the provided `xbm`.
    ///
    /// Expects the width to be defined before the height,
    /// not sure if this is necessarily always the case for XBM files.
    ///
    /// Also, we don't currently support hotspots, they are merely ignored.
    ///
    /// # Errors
    ///
    /// Returns an error if the width or height is missing, malformed, or zero, if the
    /// declaration or data is missing or malformed, or if the number of bytes does not match
    /// the dimensions.
    ///
    /// ```
    /// use xbm_converter::XbmBuildImage;
    ///
    /// assert!(XbmBuildImage::parse("").is_err());
    /// ```
    pub fn parse(xbm: &str) -> Result<Self> {
        // Very dumb parser of XBM files.
        let mut lines = xbm.lines();

        let width = next_defined_usize(&mut lines, "_width")?;
        let height = next_defined_usize(&mut lines, "_height")?;

        // Skip the declaration line.
        lines
            .find(|l| l.starts_with(C_STATIC_UNASIGNED_CHAR))
            .ok_or(Error::MissingDeclaration)?;

        let remaining = lines.collect::<String>();

        let pixels = remaining
            .strip_suffix("};")
            .ok_or(Error::UnterminatedData)?;

        let cleaned: String = pixels.chars().filter(|c| !c.is_whitespace()).collect();
        let cleaned = cleaned.strip_suffix(',').unwrap_or(&cleaned);

        let image_bytes = cleaned
            .split(",")
            .map(|h| h.trim_start_matches("0x"))
            .map(|hex_bits| {
                u8::from_str_radix(hex_bits, 16).map_err(|source| Error::InvalidHex {
                    value: hex_bits.to_string(),
                    source,
                })
            })
            .collect::<Result<Vec<u8>>>()?;

        if width == 0 || height == 0 {
            return Err(Error::ZeroDimensions { width, height });
        }

        let expected = width.div_ceil(8) * height;
        if image_bytes.len() != expected {
            return Err(Error::ByteCount {
                width,
                height,
                expected,
                actual: image_bytes.len(),
            });
        }

        Ok(Self {
            width,
            height,
            image_bytes,
        })
    }

    /// Returns the number of bytes per row in the image,
    /// if `self.width` is a multiple of 8, this is just `self.width / 8`,
    ///
    /// ```
    /// use xbm_converter::XbmBuildImage;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let image = XbmBuildImage::parse(
    ///     "#define a_width 10\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff, 0x03 };",
    /// )?;
    ///
    /// assert_eq!(image.byte_width(), 2);
    /// # Ok(())
    /// # }
    /// ```
    pub fn byte_width(&self) -> usize {
        (self.width + ((8 - (self.width % 8)) % 8)) / 8
    }

    /// Convert the stored XBM content to rust.
    ///
    /// # Errors
    ///
    /// Returns an error if the generated code cannot be formatted with `rustfmt`.
    ///
    /// ```
    /// use xbm_converter::XbmBuildImage;
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let image = XbmBuildImage::parse(
    ///     "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff };",
    /// )?;
    ///
    /// let generated = image.to_rust()?;
    /// assert!(generated.contains("IMAGE_DATA"));
    /// # Ok(())
    /// # }
    /// ```
    pub fn to_rust(&self) -> Result<String> {
        let width = self.width;
        let height = self.height;
        let byte_width = self.byte_width();

        let rows: TokenStream = self
            .image_bytes
            .chunks_exact(byte_width)
            .map(|s| -> Result<TokenStream> {
                let a = s
                    .iter()
                    .map(|u| -> Result<TokenStream> {
                        // TODO: This is a workaround in order to get the literal in hexadecimal format but there should be a better way of doing this.
                        let text = format!("0x{u:02x}");
                        let lit =
                            Literal::from_str(&text).map_err(|_| Error::InvalidLiteral(text))?;
                        Ok(quote! { #lit, })
                    })
                    .collect::<Result<TokenStream>>()?;
                Ok(quote! { [ #a ], })
            })
            .collect::<Result<TokenStream>>()?;

        let output = quote! {
            use xbm_image::Image;

            pub const IMAGE_DATA: Image<#width, #byte_width, #height> = Image {
                rows: [ #rows ]
            };
        }
        .to_string();

        let formatted_output = RustFmt::default().format_str(&output)?;

        Ok(formatted_output)
    }
}

/// Reads until the next defined int ending with `name`.
fn next_defined_usize(lines: &mut Lines<'_>, name: &'static str) -> Result<usize> {
    let line = lines
        .find(|l| l.starts_with(C_DEFINE_PREFIX))
        .ok_or(Error::MissingDefine(name))?;

    let unexpected = || Error::UnexpectedDefine(line.to_string());

    let mut parts = line.split_whitespace();
    let (Some(define), Some(define_name), Some(value)) = (parts.next(), parts.next(), parts.next())
    else {
        return Err(unexpected());
    };

    if define != C_DEFINE_PREFIX || !define_name.ends_with(name) {
        return Err(unexpected());
    }

    value.parse::<usize>().map_err(|_| unexpected())
}
