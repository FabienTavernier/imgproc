use image::Rgba;

use super::Img;

pub fn apply_sobel(img: &mut Img, threshold: f32) {
    let (width, height) = img.dimensions();

    let max_x = width - 1;
    let max_y = height - 1;

    // Source des lectures : copie de l'original
    let source = img.clone();

    // Calcul de toutes les luminances
    let mut lum = vec![0.0_f32; (width * height) as usize];
    for y in 0..height {
        for x in 0..width {
            lum[(y * width + x) as usize] = get_luminance(source.get_pixel(x, y));
        }
    }

    for y in 0..height {
        for x in 0..width {
            let alpha = source.get_pixel(x, y)[3];

            if x == 0 || y == 0 || x == max_x || y == max_y {
                img.put_pixel(x, y, Rgba([0, 0, 0, alpha]));
                continue;
            }

            let row_top = ((y - 1) * width) as usize;
            let row_mid = (y * width) as usize;
            let row_bot = ((y + 1) * width) as usize;
            let col_l = (x - 1) as usize;
            let col_r = (x + 1) as usize;

            let tl = lum[row_top + col_l];
            let tm = lum[row_top + x as usize];
            let tr = lum[row_top + col_r];
            let ml = lum[row_mid + col_l];
            let mr = lum[row_mid + col_r];
            let bl = lum[row_bot + col_l];
            let bm = lum[row_bot + x as usize];
            let br = lum[row_bot + col_r];

            // https://fr.wikipedia.org/wiki/Filtre_de_Sobel#Formulation
            let gx = -tl - 2.0 * ml - bl + tr + 2.0 * mr + br;
            let gy = -tl - 2.0 * tm - tr + bl + 2.0 * bm + br;
            let mag = (gx * gx + gy * gy).sqrt();

            let value = if threshold > 0.0 && mag < threshold {
                0
            } else {
                mag.min(255.0).round() as u8
            };

            img.put_pixel(x, y, Rgba([value, value, value, alpha]));
        }
    }
}

fn get_luminance(pixel: &Rgba<u8>) -> f32 {
    let r = pixel[0] as f32;
    let g = pixel[1] as f32;
    let b = pixel[2] as f32;

    0.2126 * r + 0.7152 * g + 0.0722 * b
}
