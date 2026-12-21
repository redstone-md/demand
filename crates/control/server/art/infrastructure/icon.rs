//! Turns a game's icon file, or a part of its logo or cover, into a square PNG.

use std::io::Cursor;

use image::imageops::{FilterType, overlay, resize};
use image::{ImageFormat, ImageReader, Limits, Rgba, RgbaImage};

use crate::art::domain::SteamAsset;

/// Pixels a side: sharp at 96 px on a 2× screen, and no more than Steam's own icons have.
const SIDE: u32 = 256;
/// Memory one decode may take; Steam's largest logo needs about 4 MB.
const MAX_ALLOC: u64 = 64 * 1024 * 1024;

pub fn render(source: &[u8], asset: &SteamAsset) -> Result<Vec<u8>, String> {
    let source = if asset.file.ends_with(".ico") { largest_png(source).unwrap_or(source) } else { source };
    let format = image::guess_format(source).map_err(|error| error.to_string())?;
    let mut reader = ImageReader::with_format(Cursor::new(source), format);
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    // Of an .ico with bitmaps this is the largest frame.
    let mut picture = reader.decode().map_err(|error| error.to_string())?;
    if let Some([x, y, width, height]) = asset.crop {
        picture = picture.crop_imm(x, y, width, height);
    }
    let picture = picture.into_rgba8();
    let side = picture.width().max(picture.height());
    if side == 0 {
        return Err("the crop is outside the picture".into());
    }
    let mut square = RgbaImage::from_pixel(side, side, background(asset)?);
    overlay(&mut square, &picture, i64::from((side - picture.width()) / 2), i64::from((side - picture.height()) / 2));
    if side > SIDE {
        square = resize(&square, SIDE, SIDE, FilterType::Lanczos3);
    }
    let mut out = Cursor::new(Vec::new());
    square.write_to(&mut out, ImageFormat::Png).map_err(|error| error.to_string())?;
    Ok(out.into_inner())
}

/// The largest frame of an .ico when it is a PNG. The decoder of `image` reads such frames only in RGBA, and
/// Counter-Strike 2 has an indexed one.
fn largest_png(ico: &[u8]) -> Option<&[u8]> {
    let number = |bytes: &[u8]| bytes.iter().rev().fold(0, |value, byte| value << 8 | usize::from(*byte));
    let frames = ico.get(6..)?.as_chunks::<16>().0.iter().take(number(ico.get(4..6)?));
    // A width of 0 means 256.
    let largest = frames.max_by_key(|frame| if frame[0] == 0 { 256 } else { u32::from(frame[0]) })?;
    let start = number(&largest[12..16]);
    let frame = ico.get(start..start.checked_add(number(&largest[8..12]))?)?;
    matches!(image::guess_format(frame), Ok(ImageFormat::Png)).then_some(frame)
}

fn background(asset: &SteamAsset) -> Result<Rgba<u8>, String> {
    let Some(colour) = &asset.background else { return Ok(Rgba([0; 4])) };
    let mut rgba = [255; 4];
    hex::decode_to_slice(colour.trim_start_matches('#'), &mut rgba[..3]).map_err(|error| error.to_string())?;
    Ok(Rgba(rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_icon_with_a_png_frame_that_is_not_rgba_is_read() {
        let mut png = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(64, 64).write_to(&mut png, ImageFormat::Png).unwrap();
        let png = png.into_inner();
        let mut ico = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 24, 0];
        ico.extend(u32::try_from(png.len()).unwrap().to_le_bytes());
        ico.extend(22u32.to_le_bytes());
        ico.extend(png);
        let asset = SteamAsset { file: "x.ico".into(), crop: None, background: None };
        let icon = image::load_from_memory(&render(&ico, &asset).unwrap()).unwrap();
        assert_eq!((icon.width(), icon.height()), (64, 64));
    }
}
