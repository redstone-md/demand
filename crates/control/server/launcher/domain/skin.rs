//! Skins and capes of players.

use std::io::Cursor;

use async_trait::async_trait;
use bytes::Bytes;
use image::{ImageFormat, ImageReader, Limits, RgbaImage, imageops};
use voltrs::prelude::*;

/// Larger than any real skin; editors add little to the pixels.
pub const MAX_FILE: usize = 256 * 1024;
/// Memory a file may take while it is read; its compressed notes can grow to much more than its pixels.
const MAX_DECODED: u64 = 1024 * 1024;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SkinPart {
    Skin,
    Cape,
}

impl SkinPart {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Skin => "skin",
            Self::Cape => "cape",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Skin, Self::Cape].into_iter().find(|part| part.as_str() == value)
    }

    /// An uploaded picture as every game of a player will get it: pixels and nothing else, in a size the game takes.
    pub fn picture(self, file: &[u8]) -> Result<Bytes> {
        let refused = |text: &str| Error::validation([("file", text.to_owned())]);
        if file.len() > MAX_FILE {
            return Err(refused("The picture is too large."));
        }
        let reader = || {
            let mut limits = Limits::default();
            limits.max_alloc = Some(MAX_DECODED);
            let mut reader = ImageReader::with_format(Cursor::new(file), ImageFormat::Png);
            reader.limits(limits);
            reader
        };
        // The size is read first: a few bytes can claim a picture that takes gigabytes.
        let size = reader().into_dimensions().map_err(|_| refused("Choose a PNG picture."))?;
        let fits = match self {
            Self::Skin => matches!(size, (64, 64) | (64, 32)),
            // 22 by 17 is the cape alone, as some editors save it.
            Self::Cape => matches!(size, (64, 32) | (22, 17)),
        };
        if !fits {
            return Err(refused(match self {
                Self::Skin => "A skin is 64 by 64 or 64 by 32 pixels.",
                Self::Cape => "A cape is 64 by 32 or 22 by 17 pixels.",
            }));
        }
        let drawn = reader().decode().map_err(|_| refused("The picture is damaged."))?.into_rgba8();
        let mut canvas = RgbaImage::new(64, size.1.max(32));
        imageops::replace(&mut canvas, &drawn, 0, 0);
        let mut png = Vec::new();
        canvas
            .write_to(&mut Cursor::new(&mut png), ImageFormat::Png)
            .map_err(|error| Error::internal(error.to_string()))?;
        Ok(png.into())
    }
}

/// What a player wears.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Texture {
    pub player_id: String,
    pub part: SkinPart,
    pub sha256: String,
    /// A skin with thin arms.
    pub slim: bool,
    /// Chosen for this player; otherwise the skin of players who chose none.
    pub own: bool,
}

#[async_trait]
pub trait TextureRepository: Send + Sync {
    /// Puts it on in place of what the player wore there.
    async fn put(&self, texture: &Texture, png: &[u8]) -> Result<()>;
    async fn take_off(&self, player_id: &str, part: SkinPart) -> Result<()>;
    async fn of(&self, player_ids: &[String]) -> Result<Vec<Texture>>;
    /// The picture, while somebody wears it.
    async fn picture(&self, sha256: &str) -> Result<Option<Bytes>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut out = Vec::new();
        let picture = RgbaImage::from_pixel(width, height, image::Rgba([1, 2, 3, 255]));
        picture.write_to(&mut Cursor::new(&mut out), ImageFormat::Png).unwrap();
        out
    }

    #[test]
    fn only_pictures_the_game_takes_are_worn() {
        let size = |part: SkinPart, file: &[u8]| {
            let picture = part.picture(file).ok()?;
            let picture = image::load_from_memory(&picture).unwrap().into_rgba8();
            Some((picture.dimensions(), picture.get_pixel(63, 31).0[3]))
        };
        assert_eq!(size(SkinPart::Skin, &png(64, 64)), Some(((64, 64), 255)));
        assert_eq!(size(SkinPart::Cape, &png(22, 17)), Some(((64, 32), 0)));
        assert_eq!(size(SkinPart::Cape, &png(64, 64)), None);
        assert_eq!(size(SkinPart::Skin, &png(128, 128)), None);
        assert_eq!(size(SkinPart::Skin, b"<svg/>"), None);
    }
}
