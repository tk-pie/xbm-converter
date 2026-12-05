use xbm_converter::{XbmBuildImage, XbmConverter};

#[test]
fn file_generates_expected_output() {
    let converted = XbmConverter::with_file("./tests/xbm_input/battery_half.xbm", "battery_half")
        .convert_xbm()
        .expect("Conversion failed");

    let generated = converted.xbm.to_rust().expect("Rust conversion failed");
    let expected = include_str!("./expected_output/battery_half.rs");

    assert_eq!(generated, expected);
}

#[test]
fn text_generates_expected_output() {
    let raw = r"#define battery_quarter_width 16
#define battery_quarter_height 8
static unsigned char battery_quarter_bits[] = {
   0xfe, 0x7f, 0x01, 0xc0, 0x0d, 0xc0, 0x0d, 0xc0, 0x0d, 0xc0, 0x0d, 0xc0,
   0x01, 0xc0, 0xfe, 0x7f };";

    let converted = XbmConverter::with_string(raw, "battery_quarter")
        .convert_xbm()
        .expect("Conversion failed");

    let generated = converted.xbm.to_rust().expect("Rust conversion failed");
    let expected = include_str!("./expected_output/battery_quarter.rs");

    assert_eq!(generated, expected);
}

#[test]
fn too_few_bytes_is_an_error() {
    let raw = "#define a_width 16\n#define a_height 2\nstatic unsigned char a_bits[] = {\n   0xfe, 0x7f };";

    let err = XbmBuildImage::parse(raw).expect_err("short data should fail");
    assert!(err.to_string().contains("expected 4 image bytes"), "{err}");
}

#[test]
fn too_many_bytes_is_an_error() {
    let raw = "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xfe, 0x7f };";

    let err = XbmBuildImage::parse(raw).expect_err("extra data should fail");
    assert!(err.to_string().contains("expected 1 image bytes"), "{err}");
}

#[test]
fn zero_width_is_an_error() {
    let raw = "#define a_width 0\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00 };";

    let err = XbmBuildImage::parse(raw).expect_err("zero width should fail");
    assert!(err.to_string().contains("non-zero"), "{err}");
}
