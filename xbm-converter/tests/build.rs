use xbm_converter::{Error, XbmBuildImage, XbmConverter};

#[test]
fn file_generates_expected_output() {
    let converted = XbmConverter::from_file("./tests/xbm_input/battery_half.xbm", "battery_half")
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

    let converted = XbmConverter::from_str(raw, "battery_quarter")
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
    assert!(matches!(
        err,
        Error::ByteCount {
            expected: 4,
            actual: 2,
            ..
        }
    ));
    assert!(err.to_string().contains("expected 4 image bytes"), "{err}");
}

#[test]
fn too_many_bytes_is_an_error() {
    let raw = "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xfe, 0x7f };";

    let err = XbmBuildImage::parse(raw).expect_err("extra data should fail");
    assert!(matches!(
        err,
        Error::ByteCount {
            expected: 1,
            actual: 2,
            ..
        }
    ));
}

#[test]
fn zero_width_is_an_error() {
    let raw =
        "#define a_width 0\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00 };";

    let err = XbmBuildImage::parse(raw).expect_err("zero width should fail");
    assert!(matches!(
        err,
        Error::ZeroDimensions {
            width: 0,
            height: 1
        }
    ));
}

#[test]
fn non_numeric_define_value_is_an_error() {
    let raw =
        "#define a_width 8\n#define a_height x\nstatic unsigned char a_bits[] = {\n   0x00 };";

    let err = XbmBuildImage::parse(raw).expect_err("non-numeric height should fail");
    assert!(matches!(err, Error::UnexpectedDefine(_)));
    assert_eq!(
        err.to_string(),
        "unexpected `#define` line: `#define a_height x`"
    );
}

#[test]
fn trailing_comma_is_accepted() {
    let raw = "#define a_width 8\n#define a_height 2\nstatic unsigned char a_bits[] = {\n   0x00, 0xff, };";

    let image = XbmBuildImage::parse(raw).expect("trailing comma should parse");
    let generated = image.to_rust().expect("Rust conversion failed");
    assert!(generated.contains("0xff"));
}

#[test]
fn double_trailing_comma_is_an_error() {
    let raw =
        "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00,, };";

    let err = XbmBuildImage::parse(raw).expect_err("doubled trailing comma should fail");
    assert!(matches!(err, Error::InvalidHex { ref value, .. } if value.is_empty()));
}

#[test]
fn tab_separated_defines_are_accepted() {
    let raw =
        "#define\ta_width\t8\n#define  a_height   1\nstatic unsigned char a_bits[] = {\n   0x00 };";

    let image = XbmBuildImage::parse(raw).expect("tab and repeated-space defines should parse");
    assert_eq!(image.byte_width(), 1);
}

#[test]
fn missing_terminator_is_an_error() {
    let raw = "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00 ";

    let err = XbmBuildImage::parse(raw).expect_err("missing `};` should fail");
    assert!(matches!(err, Error::UnterminatedData));
}

#[test]
fn invalid_name_is_an_error() {
    let err = XbmConverter::from_str("", "1battery")
        .convert_xbm()
        .expect_err("name starting with a digit should fail");

    assert!(matches!(err, Error::InvalidName(ref name) if name == "1battery"));
}

#[test]
fn missing_file_is_a_read_error() {
    let err = XbmConverter::from_file("./tests/xbm_input/does_not_exist.xbm", "missing")
        .convert_xbm()
        .expect_err("missing file should fail");

    assert!(matches!(err, Error::Read { .. }));
}

#[test]
fn save_writes_file_with_exact_name() {
    let dir = std::env::temp_dir().join(format!("xbm-converter-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");

    XbmConverter::from_file("./tests/xbm_input/battery_half.xbm", "Battery_Half")
        .convert_xbm()
        .expect("Conversion failed")
        .save(&dir)
        .expect("Save failed");

    let saved = std::fs::read_to_string(dir.join("Battery_Half.rs")).expect("saved file exists");
    let expected = include_str!("./expected_output/battery_half.rs");
    std::fs::remove_dir_all(&dir).expect("remove temp dir");

    assert_eq!(saved, expected);
}

#[test]
fn width_not_multiple_of_eight_generates_padded_rows() {
    let raw = "#define a_width 10\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0xff, 0x03 };";

    let generated = XbmBuildImage::parse(raw)
        .expect("valid data should parse")
        .to_rust()
        .expect("Rust conversion failed");
    assert!(
        generated.contains("Image<10usize, 2usize, 1usize>"),
        "{generated}"
    );
}

#[test]
fn wrong_define_name_is_an_error() {
    let raw =
        "#define a_depth 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00 };";

    let err = XbmBuildImage::parse(raw).expect_err("wrong define name should fail");
    assert!(matches!(err, Error::UnexpectedDefine(_)));
}

#[test]
fn invalid_identifiers_are_errors() {
    for name in ["", "bat-tery", "bat tery"] {
        let err = XbmConverter::from_str("", name)
            .convert_xbm()
            .expect_err("invalid identifier should fail");
        assert!(matches!(err, Error::InvalidName(_)), "{name}");
    }
}

#[test]
fn keyword_names_are_accepted() {
    let raw =
        "#define a_width 8\n#define a_height 1\nstatic unsigned char a_bits[] = {\n   0x00 };";

    XbmConverter::from_str(raw, "type")
        .convert_xbm()
        .expect("keyword names are valid file names");
}
