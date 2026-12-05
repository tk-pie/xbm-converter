# Changelog

## [0.2.0]
 - Bump xbm-image version to 0.2.0

## [0.1.0]

### Added

- `XbmConverter` with `from_file` and `from_str` constructors and `convert_xbm`.
- `XbmConverterOutput` with `save` for writing the generated Rust code.
- `XbmBuildImage` for parsing XBM data and generating Rust code with `to_rust`.
- `Error` type for all failures, implementing `std::error::Error`.
