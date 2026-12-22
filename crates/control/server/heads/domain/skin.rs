//! Cuts the head out of a skin file.

use std::io::Cursor;

use bytes::Bytes;
use image::{ImageFormat, ImageReader, RgbaImage, imageops};

use super::{HAT, HEIGHT, WIDTH, png};

/// The head and hat of a skin; `None` when the bytes are no skin. Files of the old format (64x32) have both at
/// the same place.
pub fn cut(skin: &[u8]) -> Option<Bytes> {
    let reader = || ImageReader::with_format(Cursor::new(skin), ImageFormat::Png);
    // The size is read first: a few bytes can claim a picture that takes gigabytes.
    let old = match reader().into_dimensions().ok()? {
        (64, 64) => false,
        (64, 32) => true,
        _ => return None,
    };
    let skin = reader().decode().ok()?.into_rgba8();
    let mut head = imageops::crop_imm(&skin, 0, 0, WIDTH, HEIGHT).to_image();
    // Like the game: the head itself has no holes, whatever the file says.
    for (_, _, pixel) in head.enumerate_pixels_mut().filter(|(x, _, _)| *x < HAT) {
        pixel.0[3] = 255;
    }
    // Editors of the old format could not store holes, so there a hat without any is an unused, filled area.
    if old && !has_holes(&skin) {
        for (_, _, pixel) in head.enumerate_pixels_mut().filter(|(x, _, _)| *x >= HAT) {
            pixel.0 = [0; 4];
        }
    }
    Some(png(&head))
}

fn has_holes(skin: &RgbaImage) -> bool {
    skin.enumerate_pixels().any(|(x, y, pixel)| x >= HAT && y < 32 && pixel.0[3] < 128)
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    fn skin(height: u32, hat: [u8; 4]) -> Vec<u8> {
        let mut skin = RgbaImage::from_pixel(64, height, Rgba([200, 150, 120, 0]));
        for (x, _, pixel) in skin.enumerate_pixels_mut() {
            if x >= HAT {
                *pixel = Rgba(hat);
            }
        }
        png(&skin).to_vec()
    }

    #[test]
    fn a_filled_hat_counts_only_in_the_new_format() {
        let head = |bytes: Vec<u8>| image::load_from_memory(&cut(&bytes).unwrap()).unwrap().into_rgba8();
        let (new, old) = (head(skin(64, [9, 9, 9, 255])), head(skin(32, [9, 9, 9, 255])));
        assert_eq!(new.dimensions(), (WIDTH, HEIGHT));
        assert_eq!(new.get_pixel(8, 8).0, [200, 150, 120, 255]);
        assert_eq!((new.get_pixel(40, 8).0[3], old.get_pixel(40, 8).0[3]), (255, 0));
        assert!(cut(b"\x89PNG\r\n\x1a\nrest").is_none());
        let large = png(&RgbaImage::new(128, 128));
        assert!(cut(&large).is_none());
    }
}
