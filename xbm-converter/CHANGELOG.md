# Changelog

All notable changes to this crate are documented in this file.

## [0.1.0] - Unreleased

### Added

- `XbmConverter` with `from_file` and `from_str` constructors and `convert_xbm`.
- `XbmConverterOutput` with `save` for writing the generated Rust code.
- `XbmBuildImage` for parsing XBM data and generating Rust code with `to_rust`.
- `Error` type for all failures, implementing `std::error::Error`.
