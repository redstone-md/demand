use bytes::Bytes;
use image::{DynamicImage, ImageFormat};

use super::picture::check;
use super::preset_id;
use crate::art::domain::ArtSlot;

fn encoded(format: ImageFormat, width: u32, height: u32) -> Bytes {
    let mut out = std::io::Cursor::new(Vec::new());
    DynamicImage::new_rgb8(width, height).write_to(&mut out, format).unwrap();
    out.into_inner().into()
}

#[test]
fn a_picture_is_known_by_its_bytes_and_anything_else_is_refused() {
    let type_of = |bytes: Bytes| check(ArtSlot::Icon, bytes).map(|picture| picture.content_type).ok();
    assert_eq!(type_of(encoded(ImageFormat::Png, 4, 4)), Some("image/png"));
    assert_eq!(type_of(encoded(ImageFormat::Jpeg, 4, 4)), Some("image/jpeg"));
    assert_eq!(type_of(encoded(ImageFormat::WebP, 4, 4)), Some("image/webp"));
    for bad in ["<svg xmlns='http://www.w3.org/2000/svg'/>", "GIF89a\x01\0\x01\0\0\0\0", "<html>", "\u{89}PNG", ""] {
        assert_eq!(type_of(Bytes::from(bad)), None, "{bad}");
    }
    // Only the signature is right.
    assert_eq!(type_of(Bytes::from_static(b"\x89PNG\r\n\x1a\nrest")), None);
    assert_eq!(type_of(encoded(ImageFormat::Png, 9000, 1)), None);
}

#[test]
fn an_icon_has_a_smaller_limit_than_a_banner() {
    let mut bytes = encoded(ImageFormat::Png, 4, 4).to_vec();
    bytes.resize(2 * 1024 * 1024, 0);
    assert!(check(ArtSlot::Icon, bytes.clone().into()).is_err());
    assert!(check(ArtSlot::Banner, bytes.into()).is_ok());
}

#[test]
fn preset_ids_are_plain() {
    assert!(preset_id("deep-sea-2".into()).is_ok());
    for bad in ["", "Aurora", "a b", "../x", &"a".repeat(41)] {
        assert!(preset_id(bad.into()).is_err(), "{bad}");
    }
}
