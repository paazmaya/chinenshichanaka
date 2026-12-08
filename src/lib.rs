mod error;
mod generator;
mod manifest;
mod options;
mod pipeline;
mod specs;

use image::ImageEncoder;

pub use error::{GenerationError, Result};
pub use generator::{generate, generate_legacy_ico, GenerationReport};
pub use options::{Filter, Fit, GenerationOptions, OutputFormat, Platform, RgbaColor};
#[deprecated(note = "use quantize or generate")]
#[allow(deprecated)]
pub use pipeline::reduce_colors;
#[deprecated(note = "use Source::load and target-size generation")]
#[allow(deprecated)]
pub use pipeline::render_svg_to_image;

pub fn convert(image: image::DynamicImage) -> Vec<u8> {
    let mut output = Vec::new();
    image::codecs::ico::IcoEncoder::new(&mut output)
        .write_image(
            image.to_rgb8().as_raw(),
            image.width(),
            image.height(),
            image::ExtendedColorType::Rgb8,
        )
        .expect("legacy conversion must remain available");
    output
}

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_convert_produces_ico_bytes() {
        let bytes = super::convert(image::DynamicImage::new_rgb8(1, 1));
        assert_eq!(
            image::guess_format(&bytes).unwrap(),
            image::ImageFormat::Ico
        );
    }

    #[test]
    #[should_panic]
    fn legacy_convert_rejects_empty_images() {
        super::convert(image::DynamicImage::new_rgb8(0, 0));
    }
}
