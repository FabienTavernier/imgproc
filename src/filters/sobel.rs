use image::Rgba;

use crate::filters::luminance;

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
            lum[(y * width + x) as usize] = luminance(source.get_pixel(x, y));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filters::Img;
    use image::Rgba;

    fn create_img(width: u32, height: u32, value: [u8; 4]) -> Img {
        let mut img = Img::new(width, height);
        for p in img.pixels_mut() {
            *p = Rgba(value);
        }
        img
    }

    #[test]
    fn uniform_image_gives_black() {
        let mut img = create_img(10, 10, [128, 128, 128, 255]);
        apply_sobel(&mut img, 0.0);

        for p in img.pixels() {
            assert_eq!(p[0], 0, "gradient nul attendu sur image uniforme");
            assert_eq!(p[3], 255, "alpha préservé");
        }
    }

    #[test]
    fn half_split_gives_max_gradient_on_boundary() {
        let mut img = Img::new(10, 10);
        for (x, _, p) in img.enumerate_pixels_mut() {
            *p = if x < 5 {
                Rgba([0, 0, 0, 255])
            } else {
                Rgba([255, 255, 255, 255])
            };
        }
        apply_sobel(&mut img, 0.0);

        // au bord de la frontière (x = 4 et x = 5, ligne intérieure y = 5),
        // la magnitude est maximale
        for x in [4, 5] {
            let p = img.get_pixel(x, 5);
            assert_eq!(p[0], 255, "contour max attendu en ({x}, 5)");
        }
        // et loin de la frontière, rien
        assert_eq!(img.get_pixel(1, 1)[0], 0);
    }
}
