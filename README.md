# XBM Converter

Small crate for converting XBM (X BitMap) files into Rust.
Intended to be used in a build script to generate rust files at build time from XBM images.

## Crates
Contains 2 crates:
 - xbm-converter: crate for converting XBM into rust format.
 - xbm-image: XBM image format, used by the generated rust code in xbm-converter.

 Ideal setup is to have xbm-converter as build-only dependency and xbm-image as a dev-dependency in your crate.
