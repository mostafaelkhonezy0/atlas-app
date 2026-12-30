//! The pairing address as a QR code: the picture a phone's camera reads when the two machines have never met.
//!
//! WHY the encoder is here and not a dependency: the program ships as one binary, and the one thing it needs is a single payload
//! at a fixed size, so the whole of it is version 5 at error correction L with mask 0 - one block, one alignment pattern, no
//! version search and no mask search. `matrix` is the standard algorithm; the test at the bottom holds a matrix another
//! implementation produced for the same payload, so a change to this file that breaks a scan shows up before it ships.

/// The version: 37 by 37 modules, 108 data codewords, 26 of error correction, one block.
pub const VERSION: usize = 5;
pub const SIZE: usize = 4 * VERSION + 17;
/// The bytes a payload may hold: the data codewords less the mode and the count, less the terminator's room.
pub const CAPACITY: usize = 106;
const DATA_CW: usize = 108;
const ECC_CW: usize = 26;
/// Error correction level L, mask 0, as the format bits carry them.
const ECC_BITS: u32 = 1;
const MASK: u32 = 0;

/// Multiplication in GF(256) with the QR code's polynomial (x^8 + x^4 + x^3 + x^2 + 1), the form that keeps to 8 bits.
fn mul(x: u8, y: u8) -> u8 {
    let mut z: u8 = 0;
    for i in (0..8).rev() {
        z = (z << 1) ^ ((z >> 7) * 0x1D);
        z ^= ((y >> i) & 1) * x;
    }
    z
}

/// The generator polynomial of `degree` factors, as its coefficients.
fn divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0u8; degree - 1];
    result.push(1);
    let mut root: u8 = 1;
    for _ in 0..degree {
        for j in 0..degree {
            result[j] = mul(result[j], root);
            if j + 1 < degree {
                result[j] ^= result[j + 1];
            }
        }
        root = mul(root, 0x02);
    }
    result
}

/// The error correction codewords for `data`.
fn remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0u8; divisor.len()];
    for &b in data {
        let factor = b ^ result[0];
        result.remove(0);
        result.push(0);
        for (slot, &d) in result.iter_mut().zip(divisor.iter()) {
            *slot ^= mul(d, factor);
        }
    }
    result
}

fn push_bits(bits: &mut Vec<bool>, val: u32, n: usize) {
    for i in (0..n).rev() {
        bits.push((val >> i) & 1 == 1);
    }
}

/// The data codewords for `payload`: byte mode, the count, the bytes, the terminator, and the two pad bytes by turns.
fn codewords(payload: &[u8]) -> Vec<u8> {
    let cap = DATA_CW * 8;
    let mut bits: Vec<bool> = Vec::with_capacity(cap);
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, payload.len() as u32, 8);
    for &b in payload {
        push_bits(&mut bits, b as u32, 8);
    }
    // (the counts are worked out before the borrow: `push_bits(&mut bits, .., bits.len())` cannot be written in one line)
    let terminator = (cap - bits.len()).min(4);
    push_bits(&mut bits, 0, terminator);
    let to_byte = (8 - bits.len() % 8) % 8;
    push_bits(&mut bits, 0, to_byte);
    let mut pad = 0xECu8;
    while bits.len() < cap {
        push_bits(&mut bits, pad as u32, 8);
        pad ^= 0xEC ^ 0x11;
    }
    let mut data: Vec<u8> = bits.chunks(8).map(|c| c.iter().fold(0u8, |acc, &b| (acc << 1) | u8::from(b))).collect();
    let ecc = remainder(&data, &divisor(ECC_CW));
    data.extend(ecc);
    data
}

/// A function pattern's module: drawn once, never overwritten by data.
fn setf(modules: &mut [Vec<bool>], fixed: &mut [Vec<bool>], x: i32, y: i32, dark: bool) {
    if x < 0 || y < 0 || x as usize >= SIZE || y as usize >= SIZE {
        return;
    }
    modules[y as usize][x as usize] = dark;
    fixed[y as usize][x as usize] = true;
}

/// The payload as modules, `true` for a dark one: `SIZE` rows of `SIZE`. `None` when the payload does not fit this version.
pub fn matrix(payload: &[u8]) -> Option<Vec<Vec<bool>>> {
    if payload.len() > CAPACITY {
        return None;
    }
    let cw = codewords(payload);
    let mut modules = vec![vec![false; SIZE]; SIZE];
    let mut fixed = vec![vec![false; SIZE]; SIZE];
    let n = SIZE as i32;

    // the timing lines, then the three finders over their ends
    for i in 0..n {
        setf(&mut modules, &mut fixed, 6, i, i % 2 == 0);
        setf(&mut modules, &mut fixed, i, 6, i % 2 == 0);
    }
    for (fx, fy) in [(3i32, 3i32), (n - 4, 3), (3, n - 4)] {
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let dist = dx.abs().max(dy.abs());
                setf(&mut modules, &mut fixed, fx + dx, fy + dy, dist != 2 && dist != 4);
            }
        }
    }
    // the one alignment pattern this version has
    for dy in -2..=2i32 {
        for dx in -2..=2i32 {
            setf(&mut modules, &mut fixed, 30 + dx, 30 + dy, dx.abs().max(dy.abs()) != 1);
        }
    }
    // the format bits: the level, the mask, and the bits that check them, in both places they are read from
    let data = (ECC_BITS << 3) | MASK;
    let mut rem = data;
    for _ in 0..10 {
        rem = ((rem << 1) ^ ((rem >> 9) * 0x537)) & 0x7FF;
    }
    let bits = ((data << 10) | rem) ^ 0x5412;
    let bit = |i: usize| (bits >> i) & 1 == 1;
    for i in 0..6 {
        setf(&mut modules, &mut fixed, 8, i as i32, bit(i));
    }
    setf(&mut modules, &mut fixed, 8, 7, bit(6));
    setf(&mut modules, &mut fixed, 8, 8, bit(7));
    setf(&mut modules, &mut fixed, 7, 8, bit(8));
    for i in 9..15 {
        setf(&mut modules, &mut fixed, 14 - i as i32, 8, bit(i));
    }
    for i in 0..8 {
        setf(&mut modules, &mut fixed, n - 1 - i as i32, 8, bit(i));
    }
    for i in 8..15 {
        setf(&mut modules, &mut fixed, 8, n - 15 + i as i32, bit(i));
    }
    setf(&mut modules, &mut fixed, 8, n - 8, true);

    // the data, two columns at a time from the right, up and down by turns
    let mut stream: Vec<bool> = Vec::with_capacity(cw.len() * 8);
    for &b in &cw {
        for i in (0..8).rev() {
            stream.push((b >> i) & 1 == 1);
        }
    }
    let mut idx = 0usize;
    let mut right = n - 1;
    while right >= 1 {
        if right == 6 {
            right = 5;
        }
        for vert in 0..SIZE {
            for j in 0..2 {
                let x = (right - j) as usize;
                let upward = ((right + 1) & 2) == 0;
                let y = if upward { SIZE - 1 - vert } else { vert };
                if !fixed[y][x] && idx < stream.len() {
                    modules[y][x] = stream[idx];
                    idx += 1;
                }
            }
        }
        right -= 2;
    }
    // the mask: every other module flipped, which is what keeps a page of one colour from looking like a finder
    for y in 0..SIZE {
        for x in 0..SIZE {
            if !fixed[y][x] && (x + y) % 2 == 0 {
                modules[y][x] = !modules[y][x];
            }
        }
    }
    Some(modules)
}

/// Percent-encoded for a query value: the server's address carries a colon and slashes.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// What the phone reads: the code (which carries the key), the server the two machines meet on, and this device's own name.
pub fn payload(code: &str, server: &str, device: &str) -> String {
    format!("freezer://pair?c={}&s={}&d={}", escape(code), escape(server), escape(device))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same payload as a matrix another implementation produced (Python's `qrcode`, version 5, L, mask 0): if this changes,
    /// a phone stops reading the picture.
    #[test]
    fn matches_a_known_matrix() {
        let payload = "freezer://pair?c=7K4Q92XM3BZ8&s=https%3A%2F%2Ffreezer-share.workers.dev&d=0123456789abcdef";
        let known = "\
#######..#..#.##..##.#.#.###..#######
#.....#...###..#.###...###.##.#.....#
#.###.#.###.#..##.##..#...#...#.###.#
#.###.#..###..##..#...##..#.#.#.###.#
#.###.#...#...##..###.##...##.#.###.#
#.....#..#...################.#.....#
#######.#.#.#.#.#.#.#.#.#.#.#.#######
........###.##.#.##..#####...........
###.#####.##.#..##...#..##...##...#..
##.#.#..#.##.#..###.###.###.##.....##
##....##..#......#..###.#...#..#.####
#..###.##..#.###.#...#...#..#.#....##
..##.##...#.##.#.##..##..#..#.##.#...
###.##.###.###...#..#...###...##.#..#
#...#.#..#.###..##......#.#.#####..##
####...##.#.##.#.#.####.##.#.#..##...
.##.###.####..##.#..##..##.#.###.#.##
##..#..#...#.....#..###.###....#.####
.##..##..##..#.......##.###.#.##...##
#.#..#..#..#....##...##.###....#.#...
...######.#.#....#####..####..#....##
.##.....######....#.#..###.##.#...###
..#.#.#######.#.#...#.#.#...#..#.#.##
.......#.##.###.###..#...##.....##.##
###.#.#...##..#..##..#...##.#.##....#
.###.#....##..#..##.##...####.##..#.#
#.#..##..##..#....#...#..##...#..#.##
.##.##.#.#.#...###..#######..###...##
#.....##.##.#....#####..#...######.##
........#..###...##.###..#..#...##.##
#######.##.##.#.#.#..##.#.###.#.#.###
#.....#.###.#######.##..#####...#..##
#.###.#.####..#..##..#..###.#####....
#.###.#...##..#..##.##.###......##...
#.###.#.#....#...##.#...#..#.########
#.....#.##.#.....#..###..###.##....#.
#######.###.#....######..####.#....##";
        let m = matrix(payload.as_bytes()).expect("the pairing payload fits");
        let got: Vec<String> = m.iter().map(|row| row.iter().map(|&d| if d { '#' } else { '.' }).collect()).collect();
        assert_eq!(got.join("\n"), known);
    }

    #[test]
    fn a_payload_too_long_is_refused() {
        assert!(matrix(&[b'x'; CAPACITY + 1]).is_none());
        assert!(matrix(&[b'x'; CAPACITY]).is_some());
    }
}
