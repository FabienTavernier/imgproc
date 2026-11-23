use image::Rgba;

use super::Img;

pub fn apply_sobel(img: &mut Img) {
    let (width, height) = img.dimensions();

    let max_x = width - 1;
    let max_y = height - 1;

    // Source des lectures : copie de l'original
    let source = img.clone();

    for y in 0..height {
        for x in 0..width {
            // TODO 1 : sauter le pourtour (x == 0 || y == 0 || x == width-1 || y == height-1)
            //          → garder le pixel tel quel (ou le mettre en noir, à toi de choisir)
            if x == 0 || y == 0 || x == max_x || y == max_y {
                let alpha = source.get_pixel(x, y)[3];
                img.put_pixel(x, y, Rgba([0, 0, 0, alpha]));
                continue;
            }

            // TODO 2 : pour chacun des 8 voisins, récupérer la luminance f32
            //          indice : source.get_pixel(x + dx, y + dy) → Rgba
            //          luminance = 0.2126*r + 0.7152*g + 0.0722*b

            // TODO 3 : convoluer avec Gx et Gy, puis magnitude
            //          gx = -tl -2*ml -bl + tr +2*mr +br    (t=top, m=middle, b=bottom, l/r=left/right)
            //          gy = -tl -2*mt -tr + bl +2*br +bm
            //          mag = (gx*gx + gy*gy).sqrt()

            // TODO 4 : écrire dans img : mag saturé à 255, sur les 3 canaux,
            //          alpha préservé. Saturer : mag.min(255.0) puis .round() as u8
        }
    }
}
