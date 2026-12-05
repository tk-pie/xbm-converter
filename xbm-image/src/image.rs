/// An image that we can draw.
///
/// Each row is stored as `BYTE_WIDTH` bytes with the least significant bit first, as in XBM.
///
/// IMAGE_WIDTH = The actual pixel width of the image.
/// BYTE_WIDTH = The number of bytes wide the image is.
/// HEIGHT = the height of the image in pixels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image<const IMAGE_WIDTH: usize, const BYTE_WIDTH: usize, const HEIGHT: usize> {
    /// The rows of pixels in the image.
    pub rows: [[u8; BYTE_WIDTH]; HEIGHT],
}

impl<const IMAGE_WIDTH: usize, const BYTE_WIDTH: usize, const HEIGHT: usize>
    Image<IMAGE_WIDTH, BYTE_WIDTH, HEIGHT>
{
    /// The width of the image in pixels.
    pub const WIDTH: usize = IMAGE_WIDTH;

    /// The height of the image in pixels.
    pub const HEIGHT: usize = HEIGHT;

    /// Iterates over the bytes of the image as `(byte_column, row, byte)`.
    ///
    /// `byte_column` is the index of the byte within its row, not a pixel column.
    pub fn iter(&self) -> ImageIterator<'_> {
        ImageIterator {
            byte_width: BYTE_WIDTH,
            index: 0,
            data: self.rows.as_flattened(),
        }
    }

    /// Iterates over the pixels of the image as `(x, y, on)`.
    ///
    /// `x` and `y` are pixel coordinates, starting at the top left. `on` is `true`
    /// when the pixel's bit is set. Padding bits at the end of each row are skipped.
    pub fn pixels(&self) -> PixelIterator<'_> {
        PixelIterator {
            width: IMAGE_WIDTH,
            height: HEIGHT,
            byte_width: BYTE_WIDTH,
            index: 0,
            data: self.rows.as_flattened(),
        }
    }
}

/// An iterator over the bytes of an image, yielding `(byte_column, row, byte)`.
#[derive(Debug, Clone)]
pub struct ImageIterator<'a> {
    byte_width: usize,
    index: usize,
    data: &'a [u8],
}

impl<'a> Iterator for ImageIterator<'a> {
    type Item = (usize, usize, u8);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.data.len() {
            return None;
        }

        let b = self.data[self.index];

        let x = self.index % self.byte_width;
        let y = (self.index - x) / self.byte_width;

        self.index += 1;

        Some((x, y, b))
    }
}

/// An iterator over the pixels of an image, yielding `(x, y, on)`.
///
/// `on` is `true` when the pixel's bit is set.
#[derive(Debug, Clone)]
pub struct PixelIterator<'a> {
    width: usize,
    height: usize,
    byte_width: usize,
    index: usize,
    data: &'a [u8],
}

impl Iterator for PixelIterator<'_> {
    type Item = (usize, usize, bool);

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.width * self.height {
            return None;
        }

        let x = self.index % self.width;
        let y = self.index / self.width;

        let byte = self.data[y * self.byte_width + x / 8];
        let on = ((byte >> (x % 8)) & 1) == 1;

        self.index += 1;

        Some((x, y, on))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.width * self.height - self.index;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for PixelIterator<'_> {}
