use super::Img;

pub fn apply_grayscale(img: &mut Img) {
    for pixel in img.pixels_mut() {
        let r = pixel[0] as f32;
        let g = pixel[1] as f32;
        let b = pixel[2] as f32;

        // https://fr.wikipedia.org/wiki/Niveau_de_gris#:~:text=recommandation%20709
        let gray = (0.2126 * r + 0.7152 * g + 0.0722 * b).round() as u8;

        pixel[0] = gray;
        pixel[1] = gray;
        pixel[2] = gray;
    }
}
