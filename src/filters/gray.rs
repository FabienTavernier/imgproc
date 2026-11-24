use crate::filters::luminance;

use super::Img;

pub fn apply_grayscale(img: &mut Img) {
    for pixel in img.pixels_mut() {
        let gray = luminance(pixel).round() as u8;

        pixel[0] = gray;
        pixel[1] = gray;
        pixel[2] = gray;
    }
}
