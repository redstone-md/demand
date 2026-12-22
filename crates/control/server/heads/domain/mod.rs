//! Whom a head belongs to, how it is cut from a skin, and the heads Demand draws itself.

mod drawn;
mod player;
mod skin;

pub use drawn::draw;
pub use player::{Lookup, valid_name};
pub use skin::cut;

/// A head as a picture of its two cubes, the head and the hat around it, unfolded as in the upper part of a
/// skin file: 64x16 pixels, so every side is at the place skin tools know.
pub const WIDTH: u32 = 64;
pub const HEIGHT: u32 = 16;
/// Where the hat's sides start; the head's are at the same places from 0.
pub const HAT: u32 = 32;

/// Encodes a small picture; writing to memory does not fail for a valid size.
fn png(picture: &image::RgbaImage) -> bytes::Bytes {
    let mut out = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut out, image::ImageFormat::Png).expect("a PNG is written to memory");
    out.into_inner().into()
}
