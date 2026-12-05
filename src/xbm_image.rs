use std::{path::Path, str::Lines};

use anyhow::{Context, Result, ensure};

const C_DEFINE_PREFIX: &'static str = "#define";
const C_STATIC_UNASIGNED_CHAR: &'static str = "static unsigned char";

/// An XBM image.
#[derive(Debug)]
pub struct XbmImage {
    /// The width of the image in pixels.
    pub width: usize,
    /// The height of the image in pixels.
    pub height: usize,
    /// The raw image bytes.
    pub image_bytes: Vec<u8>,
}

impl XbmImage {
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
}

/// Reads until the next defined int ending with `name`.
fn next_defined_usize<'a>(lines: &'a mut Lines<'_>, name: &'a str) -> Result<usize> {
    let line = next_line_starting_with(lines, C_DEFINE_PREFIX)
        .with_context(|| format!("Unable to find define with name {name}"))?;

    let mut split = line.split(" ");

    let start = split
        .next()
        .with_context(|| "Expected element after #define")?;

    ensure!(
        start.ends_with(name),
        "Unexpected define for {start}, expected to end with {name}"
    );

    let number = split
        .last()
        .with_context(|| "Expected number after define name")?;

    number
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
