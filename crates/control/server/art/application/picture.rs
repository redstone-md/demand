//! Checks an uploaded picture. Its type comes from its first bytes, never from the name or the type the
//! browser sent: SVG and HTML would run scripts on the panel's own address.

use std::io::Cursor;

use bytes::Bytes;
use image::{ImageFormat, ImageReader};
use voltrs::{Error, Result};

use crate::art::domain::{ArtSlot, Picture};

const MIB: usize = 1024 * 1024;
/// Pixels a side; a small file can unpack into a picture that takes the browser gigabytes.
const MAX_SIDE: u32 = 8192;

impl ArtSlot {
    fn max_bytes(self) -> usize {
        match self {
            Self::Banner => 4 * MIB,
            Self::Icon => MIB,
        }
    }
}

/// The type of a PNG, JPEG or WebP by its first bytes; `None` for anything else.
pub fn sniff(bytes: &[u8]) -> Option<(ImageFormat, &'static str)> {
    let format = image::guess_format(bytes).ok()?;
    matches!(format, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::WebP).then(|| (format, format.to_mime_type()))
}

pub(super) fn check(slot: ArtSlot, bytes: Bytes) -> Result<Picture> {
    let refuse = |message: String| Err(Error::validation([("file", message)]));
    if bytes.len() > slot.max_bytes() {
        return refuse(format!("The picture is larger than {} MB", slot.max_bytes() / MIB));
    }
    let Some((format, content_type)) = sniff(&bytes) else {
        return refuse("Choose a PNG, JPEG or WebP picture".into());
    };
    match ImageReader::with_format(Cursor::new(&bytes), format).into_dimensions() {
        Ok((width, height)) if width.max(height) <= MAX_SIDE => Ok(Picture { content_type, bytes }),
        Ok(_) => refuse(format!("The picture is larger than {MAX_SIDE} pixels a side")),
        Err(_) => refuse("The picture is damaged".into()),
    }
}
