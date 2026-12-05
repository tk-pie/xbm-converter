//! An image representation in Rust.

#![deny(
    missing_docs,
    missing_copy_implementations,
    missing_debug_implementations,
    trivial_numeric_casts,
    unused,
    unsafe_code
)]

mod image;

pub use image::{Image, ImageIterator, PixelIterator};
