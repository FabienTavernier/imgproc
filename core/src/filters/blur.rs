use image::Rgba;

use super::Img;

/// Box blur : chaque pixel devient la moyenne de son voisinage carré (2r+1)².
/// Deux passes 1D (le box blur est séparable) : horizontale puis verticale.
/// Bords : clamp (le pixel du bord se réplique — pas de bord noir type sobel).
pub fn apply_blur(img: &mut Img, radius: u32) {
    assert!(radius >= 1, "radius doit être ≥ 1");

    let (width, height) = img.dimensions();
    let w = width as i32;
    let h = height as i32;
    let r = radius as i32;

    let source = img.clone();

    // Buffer intermédiaire f32, 4 canaux, indexation plate (x + y*w) * 4 + c
    // — même mécanique que le buffer de luminance de sobel
    let mut buffer = vec![0.0f32; (width * height * 4) as usize];

    // ---- Passe horizontale : source → buffer ----
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 4];

            for i in -r..=r {
                let xi = (x + i).clamp(0, w - 1) as u32;
                let px = source.get_pixel(xi, y as u32);

                for c in 0..4 {
                    sum[c] += px[c] as f32;
                }
            }

            // Base de l'index plat
            let base = ((x + y * w) * 4) as usize;

            for c in 0..4 {
                buffer[base + c] = sum[c] / (2 * r + 1) as f32;
            }
        }
    }

    // ---- Passe verticale : buffer → img ----
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 4];

            for j in -r..=r {
                let yi = (y + j).clamp(0, h - 1);
                let base = ((x + yi * w) * 4) as usize;

                for c in 0..4 {
                    sum[c] += buffer[base + c];
                }
            }

            let px = Rgba([
                (sum[0] / (2 * r + 1) as f32).round() as u8,
                (sum[1] / (2 * r + 1) as f32).round() as u8,
                (sum[2] / (2 * r + 1) as f32).round() as u8,
                (sum[3] / (2 * r + 1) as f32).round() as u8,
            ]);
            img.put_pixel(x as u32, y as u32, px);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uniform(w: u32, h: u32, rgba: [u8; 4]) -> Img {
        image::ImageBuffer::from_fn(w, h, |_, _| Rgba(rgba))
    }

    #[test]
    fn uniform_image_is_unchanged() {
        let mut img = uniform(16, 16, [120, 34, 200, 255]);
        apply_blur(&mut img, 3);
        assert!(img.pixels().all(|p| p.0 == [120, 34, 200, 255]));
    }

    #[test]
    fn small_image_survives_radius_larger_than_size() {
        let mut img = uniform(3, 3, [10, 20, 30, 255]);
        apply_blur(&mut img, 10);
        assert!(img.pixels().all(|p| p.0 == [10, 20, 30, 255]));
    }
}
