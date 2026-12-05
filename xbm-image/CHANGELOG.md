# Changelog

All notable changes to this crate are documented in this file.

## [0.2.0]
 - Make crate no-std.

## [0.1.0]

### Added

- `Image<IMAGE_WIDTH, BYTE_WIDTH, HEIGHT>` with `WIDTH` and `HEIGHT` constants.
- `Image::iter` for iterating over bytes as `(byte_column, row, byte)`, returning `Iter`.
- `Image::iter_pixels` for iterating over pixels as `(x, y, on)`, returning `IterPixels`.
