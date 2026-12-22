//! Heads for players without a skin of their own, drawn by Demand: the same name always gets the same face.

use bytes::Bytes;
use image::{Rgba, RgbaImage};
use sha2::{Digest, Sha256};

use super::{HAT, HEIGHT, WIDTH, png};

type Colour = [u8; 3];

const SKINS: [Colour; 6] =
    [[241, 199, 165], [224, 172, 132], [198, 141, 100], [160, 107, 72], [120, 78, 54], [88, 58, 42]];
const HAIRS: [Colour; 9] = [
    [43, 32, 26],
    [82, 53, 33],
    [125, 80, 43],
    [199, 152, 82],
    [168, 72, 38],
    [96, 96, 104],
    [62, 116, 150],
    [140, 74, 134],
    [70, 128, 86],
];
const EYES: [Colour; 6] = [[63, 94, 160], [74, 128, 82], [98, 66, 42], [96, 72, 150], [48, 122, 130], [52, 52, 60]];
const CAPS: [Colour; 5] = [[44, 134, 92], [178, 58, 52], [54, 90, 168], [214, 158, 52], [58, 60, 70]];

/// A face with its haircut. `H` hair, `h` darker hair, `W` the white of an eye, `E` its iris, `n` nose, `m`
/// mouth, `b` brow or beard, `.` skin.
struct Look {
    front: [&'static [u8; 8]; 8],
    /// Rows of hair at the sides and at the back.
    sides: u32,
    back: u32,
}

const LOOKS: [Look; 6] = [
    Look {
        front: [b"HHHHHHHH", b"HHHhHHHH", b"Hh....HH", b"........", b".WE..EW.", b"...nn...", b"..mmmm..", b"........"],
        sides: 3,
        back: 5,
    },
    Look {
        front: [b"HHHHHHHH", b"HHHHHHhH", b"HHHHh..H", b"Hh......", b".EW..WE.", b"........", b"...mm...", b"........"],
        sides: 4,
        back: 5,
    },
    Look {
        front: [b"HHHHHHHH", b"HHHhhHHH", b"HHh..hHH", b"H......H", b"HWE..EWH", b"H..nn..H", b"H..mm..H", b"Hh....hH"],
        sides: 8,
        back: 8,
    },
    Look {
        front: [b"........", b"........", b"........", b".bb..bb.", b".WE..EW.", b"b..nn..b", b"bbmmmmbb", b"bbbbbbbb"],
        sides: 0,
        back: 0,
    },
    Look {
        front: [b"HhHHhHHh", b"hHHhHHhH", b"Hh.hH.hH", b"h......h", b".WE..EW.", b"...nn...", b"...mm...", b"........"],
        sides: 5,
        back: 6,
    },
    Look {
        front: [b"HHHHHHHH", b"HHHHHHHH", b"H......H", b".bb..bb.", b".WE..EW.", b"...nn...", b".bbbbbb.", b"..bmmb.."],
        sides: 4,
        back: 5,
    },
];

/// What the hat around the head shows.
enum Extra {
    None,
    Cap(Colour),
    Glasses,
}

/// The head of a player called `name`; letter case makes no difference, as in the game.
pub fn draw(name: &str) -> Bytes {
    let hash = Sha256::digest(name.to_ascii_lowercase());
    let pick = |at: usize, count: usize| usize::from(hash[at]) % count;
    let (skin, hair, eye) = (SKINS[pick(0, SKINS.len())], HAIRS[pick(1, HAIRS.len())], EYES[pick(2, EYES.len())]);
    let look = &LOOKS[pick(3, LOOKS.len())];
    let extra = match pick(4, 8) {
        0 | 1 => Extra::Cap(CAPS[pick(5, CAPS.len())]),
        2 => Extra::Glasses,
        _ => Extra::None,
    };
    let mut picture = RgbaImage::new(WIDTH, HEIGHT);
    let mut put = |x: u32, y: u32, colour: Colour, light: i16| {
        // A little noise, as pixel artists shade hair and skin.
        let grain = i16::from(hash[((x * 7 + y * 13) % 32) as usize] % 13) - 6;
        let [r, g, b] = colour.map(|part| (i16::from(part) + grain + light).clamp(0, 255) as u8);
        picture.put_pixel(x, y, Rgba([r, g, b, 255]));
    };
    let bald = look.back == 0;
    for y in 0..8 {
        for x in 0..8 {
            put(8 + x, y, if bald { skin } else { hair }, 6);
            put(16 + x, y, skin, -34);
            for (side, rows) in [(0, look.sides), (16, look.sides), (24, look.back)] {
                // The hairline is one row lower next to the back.
                let rows = rows + u32::from(rows > 0 && rows < 8 && ((side == 0 && x < 3) || (side == 16 && x > 4)));
                let (colour, light) = if y < rows { (hair, -8) } else { (skin, -10) };
                put(side + x, 8 + y, colour, light);
            }
            let (colour, light) = match look.front[y as usize][x as usize] {
                b'H' => (hair, 0),
                b'h' | b'b' => (hair, -16),
                b'W' => ([242, 242, 246], 0),
                b'E' => (eye, 0),
                b'n' => (skin, -24),
                b'm' => ([skin[0] / 2 + 60, skin[1] / 2, skin[2] / 2], 0),
                _ => (skin, 0),
            };
            put(8 + x, 8 + y, colour, light);
        }
    }
    match extra {
        Extra::None => {}
        Extra::Cap(cap) => {
            for (x, y) in (0..8).flat_map(|x| (0..8).map(move |y| (x, y))) {
                put(HAT + 8 + x, y, cap, 10);
                if y < 3 {
                    for side in [0, 8, 16, 24] {
                        put(HAT + side + x, 8 + y, cap, if y == 2 { -26 } else { 0 });
                    }
                }
            }
            // The badge at the front.
            for x in [3, 4] {
                put(HAT + 8 + x, 8, [238, 238, 240], 0);
            }
        }
        Extra::Glasses => {
            for x in 0..8 {
                put(HAT + 8 + x, 12, [30, 32, 38], if matches!(x, 1 | 2 | 5 | 6) { 62 } else { 0 });
                put(HAT + x, 12, [30, 32, 38], 0);
                put(HAT + 16 + x, 12, [30, 32, 38], 0);
            }
        }
    }
    png(&picture)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_always_gets_its_own_face() {
        assert_eq!(draw("Steve_1"), draw("steve_1"));
        let faces: std::collections::HashSet<_> = (0..50).map(|index| draw(&format!("player{index}"))).collect();
        assert_eq!(faces.len(), 50);
    }
}
