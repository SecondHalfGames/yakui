pub const WIDTH: usize = 64;
pub const HEIGHT: usize = 64;
pub const BYTES_PER_ROW: usize = WIDTH * 4;

pub fn generate() -> Vec<u8> {
    let mut data = vec![0; WIDTH * HEIGHT * 4];

    for x in 0..WIDTH {
        for y in 0..HEIGHT {
            let value = ((x + y) % 16) as u8 * 16;

            let start = x * 4 + y * BYTES_PER_ROW;
            let end = start + 4;
            data[start..end].copy_from_slice(&[value, value, value, 255]);
        }
    }

    data
}
