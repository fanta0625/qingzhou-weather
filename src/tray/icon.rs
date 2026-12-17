use super::Sky;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Glyph {
    Logo,
    Sky(Sky, bool),
    Number(i32),
}
type Color = [u8; 4];
const GOLD: Color = [255, 192, 53, 255];
const WHITE: Color = [238, 249, 255, 255];
const INK: Color = [26, 52, 69, 255];
const BLUE: Color = [68, 183, 255, 255];

impl Glyph {
    pub(super) fn rgba(self) -> Vec<u8> {
        let mut data = Vec::with_capacity(4096);
        for y in 0..32 {
            for x in 0..32 {
                let dx = (x - 16_i32).abs();
                let dy = (y - 16_i32).abs();
                let c = if dx > 11 && dy > 11 && (dx - 11).pow(2) + (dy - 11).pow(2) > 25 {
                    [0; 4]
                } else {
                    match self {
                        Glyph::Number(n) => number(n, x, y),
                        Glyph::Logo => match () {
                            _ if (x - 21).pow(2) + (y - 9).pow(2) < 25 => [224, 80, 51, 255],
                            _ if y >= 26
                                || (22..=24).contains(&y) && dx + y - 22 < 9
                                || (18..22).contains(&y) && dx < 5 =>
                            {
                                INK
                            }
                            _ if y >= 17 => [156, 197, 192, 255],
                            _ if y >= 8 + x / 2 || y >= 10 + (31 - x) / 2 => [51, 89, 97, 255],
                            _ => [255, 226, 176, 255],
                        },
                        Glyph::Sky(s, night) => weather(s, night, x, y),
                    }
                };
                data.extend(c)
            }
        }
        data
    }
}

fn weather(s: Sky, night: bool, x: i32, y: i32) -> Color {
    let circle = |a: i32, b: i32, r: i32| (x - a).pow(2) + (y - b).pow(2) <= r * r;
    if matches!(s, Sky::Clear | Sky::Cloud) {
        let (a, b) = if s == Sky::Clear { (16, 16) } else { (11, 11) };
        let u = (x - a).abs();
        let v = (y - b).abs();
        let sun = if night {
            circle(a, b, 11) && !circle(a + 5, b - 5, 10)
        } else {
            circle(a, b, 8)
                || circle(a, b, 14) && !circle(a, b, 10) && (u < 2 || v < 2 || (u - v).abs() < 3)
        };
        if sun && (s == Sky::Clear || y < 15 && !circle(19, 18, 8)) {
            return if night { WHITE } else { GOLD };
        }
    }
    if s == Sky::Clear {
        return INK;
    }
    let b = if s == Sky::Cloud { 21 } else { 13 };
    if circle(9, b, 5)
        || circle(16, b - 4, 7)
        || circle(23, b, 5)
        || ((9..24).contains(&x) && (b - 3..=b + 5).contains(&y))
    {
        return WHITE;
    }
    match s {
        Sky::Rain if (21..=27).contains(&y) && (5..27).contains(&x) && (x + y / 2) % 7 < 3 => BLUE,
        Sky::Storm if (19..=29).contains(&y) && (x + y / 2 - 28).abs() <= 3 => GOLD,
        Sky::Fog if (y == 22 || y == 23 || y == 26 || y == 27) && (6..26).contains(&x) => WHITE,
        Sky::Snow if circle(8, 24, 2) || circle(16, 26, 2) || circle(24, 24, 2) => WHITE,
        _ => INK,
    }
}

fn number(n: i32, x: i32, y: i32) -> Color {
    // Three columns per digit, five rows. Reserve a column group for the sign.
    const DIGITS: [u16; 10] = [
        0b111_101_101_101_111,
        0b010_110_010_010_111,
        0b111_001_111_100_111,
        0b111_001_111_001_111,
        0b101_101_111_001_001,
        0b111_100_111_001_111,
        0b111_100_111_101_111,
        0b111_001_010_010_010,
        0b111_101_111_101_111,
        0b111_101_111_001_111,
    ];
    let t = n.unsigned_abs().min(99) as usize;
    let len = 1 + i32::from(t >= 10) + i32::from(n < 0);
    let w = if len == 3 { 2 } else { 4 };
    let left = (32 - (len * 4 - 1) * w) / 2;
    if x < left || !(6..26).contains(&y) {
        return INK;
    }
    let col = (x - left) / w;
    let pos = len - 1 - col / 4;
    if pos < 0 || col % 4 == 3 {
        return INK;
    }
    let digit = match pos {
        0 => DIGITS[t % 10],
        1 if t >= 10 => DIGITS[t / 10],
        _ => 0b111 << 6,
    };
    if digit & (1 << (14 - (y - 6) / 4 * 3 - col % 4)) != 0 {
        if n < 0 { BLUE } else { WHITE }
    } else {
        INK
    }
}
