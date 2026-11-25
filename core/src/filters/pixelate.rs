use image::Rgba;

use super::Img;

pub fn apply_pixelate(img: &mut Img, block_size: u32) {
    assert!(block_size >= 1, "block_size doit être ≥ 1");

    let (width, height) = img.dimensions();
    let source = img.clone();

    // Itère sur les blocs, pas sur les pixels !
    let blocks_x = width.div_ceil(block_size);
    let blocks_y = height.div_ceil(block_size);

    for by in 0..blocks_y {
        for bx in 0..blocks_x {
            // zone réelle du bloc
            let x0 = bx * block_size;
            let x1 = (x0 + block_size).min(width);

            let y0 = by * block_size;
            let y1 = (y0 + block_size).min(height);

            // moyenne des couleurs du bloc
            let mut pixels_count: u64 = 0;

            let mut sum_r = 0;
            let mut sum_g = 0;
            let mut sum_b = 0;
            let mut sum_a = 0;

            for y in y0..y1 {
                for x in x0..x1 {
                    let px = source.get_pixel(x, y);

                    sum_r += px[0] as u64;
                    sum_g += px[1] as u64;
                    sum_b += px[2] as u64;
                    sum_a += px[3] as u64;

                    pixels_count += 1;
                }
            }

            let avg_r = (sum_r / pixels_count) as u8;
            let avg_g = (sum_g / pixels_count) as u8;
            let avg_b = (sum_b / pixels_count) as u8;
            let avg_a = (sum_a / pixels_count) as u8;

            // repeins TOUT le bloc dans `img`
            for y in y0..y1 {
                for x in x0..x1 {
                    img.put_pixel(x, y, Rgba([avg_r, avg_g, avg_b, avg_a]));
                }
            }
        }
    }
}
