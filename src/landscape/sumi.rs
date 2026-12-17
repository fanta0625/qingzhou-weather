//! The original wash is shared across seasons. Light and mist are applied on the GPU.
use std::sync::LazyLock;

pub(super) fn painting(width: u32, height: u32) -> Vec<u8> {
    static PAINTING: LazyLock<image::RgbaImage> = LazyLock::new(|| {
        image::load_from_memory(include_bytes!("../../assets/sumi.png"))
            .expect("embedded ink landscape")
            .into_rgba8()
    });
    if PAINTING.dimensions() == (width, height) {
        return PAINTING.as_raw().clone();
    }
    image::imageops::resize(
        &*PAINTING,
        width,
        height,
        image::imageops::FilterType::Triangle,
    )
    .into_raw()
}
