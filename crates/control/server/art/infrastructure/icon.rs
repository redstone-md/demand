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
    let format = if asset.file.ends_with(".ico") { Some(ImageFormat::Ico) } else { image::guess_format(source).ok() };
    let mut reader = ImageReader::with_format(Cursor::new(source), format.ok_or("not a picture")?);
    let mut limits = Limits::default();
    limits.max_alloc = Some(MAX_ALLOC);
    reader.limits(limits);
    // Of an .ico this is the largest frame.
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

fn background(asset: &SteamAsset) -> Result<Rgba<u8>, String> {
    let Some(colour) = &asset.background else { return Ok(Rgba([0; 4])) };
    let mut rgba = [255; 4];
    hex::decode_to_slice(colour.trim_start_matches('#'), &mut rgba[..3]).map_err(|error| error.to_string())?;
    Ok(Rgba(rgba))
}
