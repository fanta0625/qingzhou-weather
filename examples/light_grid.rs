//! Contact sheet of the eight lighting regression screenshots from --verify-ui.
use image::{Rgb, RgbImage, imageops};
fn main() -> image::ImageResult<()> {
    let mut page = RgbImage::from_pixel(4 * 360 + 5 * 6, 2 * 504 + 3 * 6, Rgb([20, 23, 26]));
    let mut windows = RgbImage::from_pixel(2 * 818 + 3 * 8, 2 * 516 + 3 * 8, Rgb([20, 23, 26]));
    for i in 0..8 {
        let screenshot = image::open(format!("target/ui-{}.png", 10 + i))?.into_rgb8();
        let (w, h) = screenshot.dimensions();
        if let Some(k) = [0, 2, 4, 5].iter().position(|&s| s == i) {
            let window = imageops::resize(&screenshot, 818, 516, imageops::FilterType::Lanczos3);
            imageops::replace(
                &mut windows,
                &window,
                8 + 826 * (k as i64 % 2),
                8 + 524 * (k as i64 / 2),
            );
        }
        let left = imageops::crop_imm(
            &screenshot,
            w * 7 / 1648,
            h * 88 / 1048,
            w * 680 / 1648,
            h * 953 / 1048,
        );
        let small = imageops::resize(&*left, 360, 504, imageops::FilterType::Lanczos3);
        imageops::replace(&mut page, &small, 6 + 366 * (i % 4), 6 + 510 * (i / 4));
    }
    windows.save("target/themes.png")?;
    page.save("target/light-grid.png")
}
