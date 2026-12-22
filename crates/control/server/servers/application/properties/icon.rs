//! `server-icon.png`, the picture beside a Minecraft Java server in the multiplayer list.

use std::io::Cursor;

use image::{ImageFormat, ImageReader};
use voltrs::{Error, Result};

use super::ICON_FILE;
use crate::machines::application::MachineService;
use crate::servers::application::ServerService;
use crate::servers::domain::Server;

/// The game loads only icons of this size.
const SIDE: u32 = 64;
/// More than such an icon can take.
pub const MAX_ICON: u64 = 256 * 1024;

/// A new icon, checked, or none.
pub enum IconChange {
    Set(Vec<u8>),
    Remove,
}

impl IconChange {
    /// Refuses what the game would not load. The browser cuts and scales the picture before it sends it.
    pub fn png(bytes: Vec<u8>) -> Result<Self> {
        let picture = || ImageReader::with_format(Cursor::new(&bytes), ImageFormat::Png);
        // The size comes first, so a small file cannot unpack into a huge picture.
        let fits = bytes.len() as u64 <= MAX_ICON
            && picture().into_dimensions().is_ok_and(|size| size == (SIDE, SIDE))
            && picture().decode().is_ok();
        if fits { Ok(Self::Set(bytes)) } else { Err(Error::bad_request("The icon must be a PNG of 64x64 pixels.")) }
    }
}

impl ServerService {
    pub(super) async fn change_icon(
        &self,
        server: &Server,
        machines: &MachineService,
        change: Option<IconChange>,
    ) -> Result<()> {
        match change {
            Some(IconChange::Set(bytes)) => {
                self.write_file(server, machines, ICON_FILE, bytes, MAX_ICON as usize).await
            }
            Some(IconChange::Remove) => self.delete_file(server, machines, ICON_FILE).await,
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_icon_the_game_loads_is_taken() {
        let png = |width, height| {
            let mut out = Cursor::new(Vec::new());
            image::RgbaImage::new(width, height).write_to(&mut out, ImageFormat::Png).unwrap();
            out.into_inner()
        };
        assert!(IconChange::png(png(64, 64)).is_ok());
        assert!(IconChange::png(png(128, 128)).is_err());
        assert!(IconChange::png(b"<svg/>".to_vec()).is_err());
        let mut torn = png(64, 64);
        torn.truncate(torn.len() / 2);
        assert!(IconChange::png(torn).is_err());
    }
}
