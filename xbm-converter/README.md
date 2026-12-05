# xbm-converter

Converts XBM (X BitMap) files into Rust source code. It is intended to be used
as a build-only dependency, generating Rust files from XBM images at build time.

The generated code uses the `Image` type from [`xbm-image`](https://crates.io/crates/xbm-image),
so your crate also needs `xbm-image` as a dependency. Generated code is formatted with
`rustfmt`, so `rustfmt` must be installed.

## Usage

In `build.rs`:

```rust
use std::path::PathBuf;
use xbm_converter::XbmConverter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=assets/battery.xbm");

    XbmConverter::from_file("assets/battery.xbm", "battery")
        .convert_xbm()?
        .save("./src/generated/")?;

    // Rust version of the image should now exist at ./src/generated/battery.rs

    Ok(())
}
```

## License

Licensed under the Mozilla Public License 2.0. See [LICENSE](LICENSE).
