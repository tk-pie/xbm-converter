use xbm_image::Image;

#[test]
fn dimensions_are_exposed_as_constants() {
    assert_eq!(Image::<10, 2, 1>::WIDTH, 10);
    assert_eq!(Image::<10, 2, 1>::HEIGHT, 1);
}

#[test]
fn byte_iterator_yields_bytes_with_position() {
    let image = Image::<10, 2, 2> {
        rows: [[0x01, 0x02], [0x03, 0x04]],
    };

    let bytes: Vec<_> = image.iter().collect();
    assert_eq!(
        bytes,
        vec![(0, 0, 0x01), (1, 0, 0x02), (0, 1, 0x03), (1, 1, 0x04)]
    );
}

#[test]
fn pixels_are_lsb_first() {
    let image = Image::<10, 2, 1> {
        rows: [[0b0000_0001, 0b0000_0010]],
    };

    let set: Vec<_> = image
        .iter_pixels()
        .filter(|&(_, _, on)| on)
        .map(|(x, y, _)| (x, y))
        .collect();
    assert_eq!(set, vec![(0, 0), (9, 0)]);
}

#[test]
fn pixels_skip_padding_bits() {
    let image = Image::<10, 2, 1> {
        rows: [[0xff, 0xff]],
    };

    let pixels: Vec<_> = image.iter_pixels().collect();
    assert_eq!(pixels.len(), 10);
    assert!(pixels.iter().all(|&(_, _, on)| on));
}

#[test]
fn pixels_cover_every_row() {
    let image = Image::<3, 1, 2> {
        rows: [[0b101], [0b010]],
    };

    let pixels: Vec<_> = image.iter_pixels().collect();
    assert_eq!(
        pixels,
        vec![
            (0, 0, true),
            (1, 0, false),
            (2, 0, true),
            (0, 1, false),
            (1, 1, true),
            (2, 1, false),
        ]
    );
}

#[test]
fn pixel_iterator_reports_exact_length() {
    let image = Image::<3, 1, 2> {
        rows: [[0b101], [0b010]],
    };

    let mut pixels = image.iter_pixels();
    assert_eq!(pixels.len(), 6);
    pixels.next();
    assert_eq!(pixels.len(), 5);
}

#[test]
fn image_can_be_constructed_and_copied() {
    let image = Image::<8, 1, 1> { rows: [[0xaa]] };
    let copy = image;

    assert_eq!(copy, image);
    assert_eq!(copy.rows, [[0xaa]]);
}
