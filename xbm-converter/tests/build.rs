use xbm_converter::XbmConverter;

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
