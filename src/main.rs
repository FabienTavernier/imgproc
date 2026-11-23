fn main() {
    let path = "suzette.jpg";

    let img = image::open(path)
        .expect("Impossible de charger l'image")
        .to_rgba8();

    println!("Dimensions : {:?}", img.dimensions());
}
