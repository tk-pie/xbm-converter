use std::str::{FromStr, Lines};

use anyhow::{Context, Result, ensure};
use proc_macro2::{Literal, TokenStream};
use quote::quote;
use rust_format::{Formatter, RustFmt};

const C_DEFINE_PREFIX: &'static str = "#define";
const C_STATIC_UNASIGNED_CHAR: &'static str = "static unsigned char";

/// An XBM image.
#[derive(Debug)]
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
    pub fn parse(xbm: &str) -> Result<Self> {
        // Very dumb parser of XBM files.
        let mut lines = xbm.lines();

        let width = next_defined_usize(&mut lines, "_width")?;
        let height = next_defined_usize(&mut lines, "_height")?;

        // Skip the declaration line.
        next_line_starting_with(&mut lines, C_STATIC_UNASIGNED_CHAR)?;

        let remaining = lines.collect::<String>();

        let pixels = remaining
            .strip_suffix("};")
            .with_context(|| "Expected XBM data to end with '};'")?;

        let image_bytes = pixels
            .replace("\n", "")
            .replace(" ", "")
            .split(",")
            .map(|h| h.trim_start_matches("0x"))
            .map(|hex_bits| {
                u8::from_str_radix(hex_bits, 16)
                    .with_context(|| format!("Failed to parse hex {hex_bits} to u8"))
            })
            .collect::<Result<Vec<u8>>>()?;

        ensure!(
            width > 0 && height > 0,
            "image width and height must be non-zero, got {width}x{height}"
        );

        let expected = width.div_ceil(8) * height;
        ensure!(
            image_bytes.len() == expected,
            "expected {expected} image bytes for {width}x{height} image, got {}",
            image_bytes.len()
        );

        Ok(Self {
            width,
            height,
            image_bytes,
        })
    }

    /// Returns the number of bytes per row in the image,
    /// if `self.width` is a multiple of 8, this is just `self.width / 8`,
    pub fn byte_width(&self) -> usize {
        (self.width + ((8 - (self.width % 8)) % 8)) / 8
    }

    /// Convert the stored XBM content to rust.
    pub fn to_rust(&self) -> Result<String> {
        let width = self.width;
        let height = self.height;
        let byte_width = self.byte_width();

        let rows: TokenStream = self
            .image_bytes
            .chunks_exact(byte_width)
            .map(|s| {
                let a = s
                    .iter()
                    .map(|u| {
                        // TODO: This is a workaround in order to get the literal in hexadecimal format but there should be a better way of doing this.
                        let lit = Literal::from_str(&format!("0x{u:02x}"))
                            .expect("String to be valid (we just created it?)");
                        quote! { #lit, }
                    })
                    .collect::<TokenStream>();
                quote! { [ #a ], }
            })
            .collect();

        let output = quote! {
            use xbm_image::Image;

            pub const IMAGE_DATA: Image<#width, #byte_width, #height> = Image {
                rows: [ #rows ]
            };
        }
        .to_string();

        let formatted_output = RustFmt::default()
            .format_str(&output)
            .expect("Failed to format output");

        Ok(formatted_output)
    }
}

/// Reads until the next defined int ending with `name`.
fn next_defined_usize<'a>(lines: &'a mut Lines<'_>, name: &'a str) -> Result<usize> {
    let line = next_line_starting_with(lines, C_DEFINE_PREFIX)
        .with_context(|| format!("Unable to find define with name {name}"))?;

    let mut split = line.split(" ").collect::<Vec<_>>();
    split.reverse();

    let define = split
        .pop()
        .with_context(|| "Define line to contain elements")?;
    ensure!(
        define == C_DEFINE_PREFIX,
        "Define should start with \"{C_DEFINE_PREFIX}\""
    );

    let define_name = split
        .pop()
        .with_context(|| "Define line to contain a second element")?;
    ensure!(
        define_name.ends_with(name),
        "define name should end with \"{name}\" got \"{define_name}\""
    );

    let value = split
        .pop()
        .with_context(|| "Expected value after define name")?;

    value
        .parse::<usize>()
        .with_context(|| "Expected number for {name} define")
}

/// Reads lines until it finds one that starts with `prefix`,
/// then returns that line, or an error if no such line could be found.
fn next_line_starting_with<'a>(lines: &'a mut Lines<'_>, prefix: &'static str) -> Result<&'a str> {
    while let Some(l) = lines.next() {
        if l.starts_with(prefix) {
            return Ok(l);
        }
    }

    anyhow::bail!("Unable to find line with expected prefix {prefix}");
}
