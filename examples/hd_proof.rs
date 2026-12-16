//! Inspect the actual HD captures at fit-to-screen and at native detail.
use image::{Rgb, RgbImage, imageops};
fn main() -> image::ImageResult<()> {
    let mut proof = RgbImage::from_pixel(2 * 768 + 15, 3 * 432 + 20, Rgb([23, 26, 28]));
    for (k, n) in [0, 14, 15, 23, 24, 25].iter().enumerate() {
        let im = image::open(format!("target/hd-{n}.png"))?.into_rgb8();
        let (w, h) = im.dimensions();
        println!("HD {n} {w}x{h}");
        let thumb = imageops::resize(&im, 768, 432, imageops::FilterType::Lanczos3);
        imageops::replace(
            &mut proof,
            &thumb,
            5 + 773 * (k as i64 % 2),
            5 + 437 * (k as i64 / 2),
        );
        if *n == 23 && w >= 1920 {
            let detail =
                imageops::crop_imm(&im, w * 45 / 100, h * 56 / 100, 960, 600.min(h * 44 / 100));
            detail.to_image().save("target/hd-detail.png")?;
        }
    }
    proof.save("target/hd-proof.png")
}
