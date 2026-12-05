/// An image that we can draw.
///
/// Each row is stored as `BYTE_WIDTH` bytes with the least significant bit first, as in XBM.
///
/// IMAGE_WIDTH = The actual pixel width of the image.
/// BYTE_WIDTH = The number of bytes wide the image is, `IMAGE_WIDTH.div_ceil(8)`.
/// HEIGHT = the height of the image in pixels.
///
/// ```
/// use xbm_image::Image;
///
/// const IMAGE: Image<10, 2, 1> = Image {
///     rows: [[0b0000_0001, 0b0000_0010]],
/// };
///
/// let set: Vec<(usize, usize)> = IMAGE
///     .iter_pixels()
///     .filter(|&(_, _, on)| on)
///     .map(|(x, y, _)| (x, y))
///     .collect();
///
/// assert_eq!(set, vec![(0, 0), (9, 0)]);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Image<const IMAGE_WIDTH: usize, const BYTE_WIDTH: usize, const HEIGHT: usize> {
    /// The rows of pixels in the image.
    pub rows: [[u8; BYTE_WIDTH]; HEIGHT],
}

impl<const IMAGE_WIDTH: usize, const BYTE_WIDTH: usize, const HEIGHT: usize>
    Image<IMAGE_WIDTH, BYTE_WIDTH, HEIGHT>
{
    /// The width of the image in pixels.
    ///
    /// ```
    /// use xbm_image::Image;
    ///
    /// assert_eq!(Image::<10, 2, 1>::WIDTH, 10);
    /// ```
    pub const WIDTH: usize = IMAGE_WIDTH;

    /// The height of the image in pixels.
    ///
    /// ```
    /// use xbm_image::Image;
    ///
    /// assert_eq!(Image::<10, 2, 1>::HEIGHT, 1);
    /// ```
    pub const HEIGHT: usize = HEIGHT;

    /// Iterates over the bytes of the image as `(byte_column, row, byte)`.
    ///
    /// `byte_column` is the index of the byte within its row, not a pixel column.
    ///
    /// ```
    /// use xbm_image::Image;
    ///
    /// let image = Image::<10, 2, 1> {
    ///     rows: [[0x01, 0x02]],
    /// };
    ///
    /// let bytes: Vec<_> = image.iter().collect();
    /// assert_eq!(bytes, vec![(0, 0, 0x01), (1, 0, 0x02)]);
    /// ```
    pub fn iter(&self) -> Iter<'_> {
        Iter {
            byte_width: BYTE_WIDTH,
            index: 0,
            data: self.rows.as_flattened(),
        }
    }

    /// Iterates over the pixels of the image as `(x, y, on)`.
    ///
    /// `x` and `y` are pixel coordinates, starting at the top left. `on` is `true`
    /// when the pixel's bit is set. Padding bits at the end of each row are skipped.
    ///
    /// ```
    /// use xbm_image::Image;
    ///
    /// let image = Image::<3, 1, 1> { rows: [[0b101]] };
    ///
    /// let on: Vec<_> = image
    ///     .iter_pixels()
    ///     .filter(|&(_, _, on)| on)
    ///     .map(|(x, y, _)| (x, y))
    ///     .collect();
    /// assert_eq!(on, vec![(0, 0), (2, 0)]);
    /// ```
    pub fn iter_pixels(&self) -> IterPixels<'_> {
        IterPixels {
            width: IMAGE_WIDTH,
            height: HEIGHT,
            byte_width: BYTE_WIDTH,
            index: 0,
            data: self.rows.as_flattened(),
        }
    }
}

/// An iterator over the bytes of an image, yielding `(byte_column, row, byte)`.
///
/// Created by [`Image::iter`].
///
/// ```
/// use xbm_image::Image;
///
/// let image = Image::<8, 1, 1> { rows: [[0xff]] };
///
/// let mut bytes = image.iter();
/// assert_eq!(bytes.next(), Some((0, 0, 0xff)));
/// assert_eq!(bytes.next(), None);
/// ```
#[derive(Debug, Clone)]
pub struct Iter<'a> {
    byte_width: usize,
    index: usize,
    data: &'a [u8],
}

impl<'a> Iterator for Iter<'a> {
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
/// `on` is `true` when the pixel's bit is set. Created by [`Image::iter_pixels`].
///
/// ```
/// use xbm_image::Image;
///
/// let image = Image::<2, 1, 1> { rows: [[0b10]] };
///
/// let pixels: Vec<_> = image.iter_pixels().collect();
/// assert_eq!(pixels, vec![(0, 0, false), (1, 0, true)]);
/// ```
#[derive(Debug, Clone)]
pub struct IterPixels<'a> {
    width: usize,
    height: usize,
    byte_width: usize,
    index: usize,
    data: &'a [u8],
}

impl Iterator for IterPixels<'_> {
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

impl ExactSizeIterator for IterPixels<'_> {}
