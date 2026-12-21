use std::path::Path;

use color_quant::NeuQuant;
use image::{DynamicImage, Rgba, RgbaImage};
use resvg::tiny_skia::Pixmap;
use resvg::usvg::{Options, Resolvers, Tree};

use crate::error::{GenerationError, Result};
use crate::options::{Fit, GenerationOptions, RgbaColor};

#[derive(Clone, Debug)]
pub struct Source {
    pub image: DynamicImage,
    pub svg: Option<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub struct ProcessedImage {
    pub image: DynamicImage,
    pub color_count: Option<usize>,
}

impl Source {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = std::fs::read(path).map_err(|source| GenerationError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let svg = path
            .extension()
            .is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("svg"));
        let image = if svg {
            render_svg(path, &bytes, 1024)?
        } else {
            image::load_from_memory(&bytes).map_err(|source| GenerationError::Decode {
                path: path.to_path_buf(),
                source,
            })?
        };
        Ok(Self {
            image,
            svg: svg.then_some(bytes),
        })
    }
}

pub fn render_svg(path: &Path, input: &[u8], size: u32) -> Result<DynamicImage> {
    render_svg_fit(path, input, size, size, Fit::Contain)
}

fn render_svg_fit(
    path: &Path,
    input: &[u8],
    width: u32,
    height: u32,
    fit: Fit,
) -> Result<DynamicImage> {
    let tree =
        Tree::from_data(input, &Options::default(), &Resolvers::default()).map_err(|error| {
            GenerationError::Svg {
                path: path.to_path_buf(),
                message: error.to_string(),
            }
        })?;
    let source_size = tree.size();
    let mut pixmap = Pixmap::new(width, height).ok_or(GenerationError::EmptyImage)?;
    let scale_x = width as f32 / source_size.width();
    let scale_y = height as f32 / source_size.height();
    let (sx, sy) = match fit {
        Fit::Contain => {
            let scale = f32::min(scale_x, scale_y);
            (scale, scale)
        }
        Fit::Cover => {
            let scale = f32::max(scale_x, scale_y);
            (scale, scale)
        }
        Fit::Stretch => (scale_x, scale_y),
    };
    let rendered_width = source_size.width() * sx;
    let rendered_height = source_size.height() * sy;
    let transform = resvg::tiny_skia::Transform::from_translate(
        (width as f32 - rendered_width) / 2.0,
        (height as f32 - rendered_height) / 2.0,
    )
    .pre_scale(sx, sy);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(DynamicImage::from(
        RgbaImage::from_raw(width, height, pixmap.data().to_vec())
            .expect("pixmap dimensions and buffer length match"),
    ))
}

pub fn process(
    source: &Source,
    width: u32,
    height: u32,
    options: &GenerationOptions,
    opaque: bool,
    adaptive_background: bool,
    safe_padding: u8,
) -> Result<ProcessedImage> {
    if width == 0 || height == 0 || source.image.width() == 0 || source.image.height() == 0 {
        return Err(GenerationError::EmptyImage);
    }
    if adaptive_background {
        let pixel = Rgba(options.android_background.0);
        let image = DynamicImage::ImageRgba8(RgbaImage::from_pixel(width, height, pixel));
        return quantize(image, options.colors).map(force_opaque);
    }

    let background = if opaque {
        RgbaColor::white()
    } else {
        options.background
    };
    let mut canvas = DynamicImage::new_rgba8(width, height);
    canvas
        .as_mut_rgba8()
        .expect("new_rgba8 always returns RGBA8")
        .pixels_mut()
        .for_each(|pixel| *pixel = Rgba(background.0));

    let padding = options.padding.max(safe_padding);
    let padding_x = ((width as f64) * f64::from(padding) / 100.0).round() as u32;
    let padding_y = ((height as f64) * f64::from(padding) / 100.0).round() as u32;
    let inner_width = width.saturating_sub(padding_x * 2).max(1);
    let inner_height = height.saturating_sub(padding_y * 2).max(1);
    let max_dim = inner_width.max(inner_height);
    let resized = match (
        &source.svg,
        max_dim > source.image.width().max(source.image.height()),
    ) {
        (Some(bytes), true) => render_svg_fit(
            Path::new("source.svg"),
            bytes,
            inner_width,
            inner_height,
            options.fit,
        )?,
        _ => {
            let filter = options.filter.image_filter();
            match options.fit {
                Fit::Contain => source.image.resize(inner_width, inner_height, filter),
                Fit::Cover => source
                    .image
                    .resize_to_fill(inner_width, inner_height, filter),
                Fit::Stretch => source.image.resize_exact(inner_width, inner_height, filter),
            }
        }
    };
    let x = ((width - resized.width()) / 2) as i64;
    let y = ((height - resized.height()) / 2) as i64;
    image::imageops::overlay(&mut canvas, &resized, x, y);
    if opaque && canvas.color().has_alpha() {
        let mut flattened = RgbaImage::from_pixel(width, height, Rgba(background.0));
        image::imageops::overlay(&mut flattened, canvas.as_rgba8().unwrap(), 0, 0);
        canvas = DynamicImage::ImageRgba8(flattened);
    }
    let processed = quantize(canvas, options.colors)?;
    Ok(if opaque {
        force_opaque(processed)
    } else {
        processed
    })
}

fn force_opaque(mut processed: ProcessedImage) -> ProcessedImage {
    processed
        .image
        .as_mut_rgba8()
        .expect("processed images are RGBA8")
        .pixels_mut()
        .for_each(|pixel| pixel[3] = 255);
    processed
}

const MAX_QUANT_SAMPLE_PIXELS: usize = 65_536;
const QUANT_CACHE_SIZE: usize = 4096;

pub fn quantize(image: DynamicImage, colors: Option<usize>) -> Result<ProcessedImage> {
    let Some(colors) = colors else {
        return Ok(ProcessedImage {
            color_count: None,
            image,
        });
    };
    if !(2..=256).contains(&colors) {
        return Err(GenerationError::InvalidOption(
            "colors must be between 2 and 256".to_owned(),
        ));
    }
    let mut rgba = image.into_rgba8();
    let raw = rgba.as_raw();
    let pixel_count = raw.len() / 4;
    let quantizer = if pixel_count > MAX_QUANT_SAMPLE_PIXELS {
        let step = pixel_count / MAX_QUANT_SAMPLE_PIXELS;
        let mut sample = Vec::with_capacity((pixel_count / step + 1) * 4);
        for chunk in raw.as_chunks::<4>().0.iter().step_by(step) {
            sample.extend_from_slice(chunk);
        }
        NeuQuant::new(10, colors, &sample)
    } else {
        NeuQuant::new(10, colors, raw)
    };
    let palette = quantizer.color_map_rgba();
    let mut used = [false; 256];
    let mut cache: Vec<Option<(u32, u8)>> = vec![None; QUANT_CACHE_SIZE];
    for pixel in rgba.pixels_mut() {
        let key = u32::from_ne_bytes(pixel.0);
        let slot = (key.wrapping_mul(0x9e37_79b1) as usize) & (QUANT_CACHE_SIZE - 1);
        let index = match cache[slot] {
            Some((cached_key, cached_index)) if cached_key == key => cached_index as usize,
            _ => {
                let found = quantizer.index_of(&pixel.0);
                cache[slot] = Some((key, found as u8));
                found
            }
        };
        used[index] = true;
        let offset = index * 4;
        pixel.0.copy_from_slice(&palette[offset..offset + 4]);
    }
    let color_count = used
        .iter()
        .enumerate()
        .filter(|&(_, &is_used)| is_used)
        .map(|(index, _)| {
            let offset = index * 4;
            [
                palette[offset],
                palette[offset + 1],
                palette[offset + 2],
                palette[offset + 3],
            ]
        })
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    Ok(ProcessedImage {
        image: DynamicImage::ImageRgba8(rgba),
        color_count: Some(color_count),
    })
}

#[deprecated(note = "use process with GenerationOptions")]
pub fn render_svg_to_image(input: &[u8]) -> DynamicImage {
    render_svg(Path::new("icon.svg"), input, 32).unwrap_or_else(|_| panic!("Failed to parse SVG"))
}

#[deprecated(note = "use quantize")]
pub fn reduce_colors(image: &DynamicImage, colors: usize) -> DynamicImage {
    quantize(image.clone(), Some(colors))
        .expect("valid color count")
        .image
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::{Filter, Fit, OutputFormat, Platform};
    use image::GenericImageView;
    use std::path::PathBuf;
    use tempfile::tempdir;

    fn options() -> GenerationOptions {
        GenerationOptions {
            input: PathBuf::from("unused"),
            output: PathBuf::from("unused"),
            name: "app".to_owned(),
            short_name: None,
            platforms: vec![Platform::All],
            formats: vec![OutputFormat::All],
            colors: Some(16),
            fit: Fit::Cover,
            padding: 0,
            background: RgbaColor::transparent(),
            android_background: RgbaColor::white(),
            filter: Filter::Nearest,
            force: false,
            dry_run: false,
            flat: false,
            manifest_copy: None,
        }
    }

    #[test]
    fn loads_raster_and_svg_and_reports_bad_inputs() {
        let temp = tempdir().unwrap();
        let png = temp.path().join("source.png");
        DynamicImage::new_rgba8(2, 3).save(&png).unwrap();
        let source = Source::load(&png).unwrap();
        assert_eq!(source.image.dimensions(), (2, 3));
        assert!(source.svg.is_none());

        let svg = temp.path().join("source.svg");
        std::fs::write(
            &svg,
            br#"<svg width="20" height="10" xmlns="http://www.w3.org/2000/svg"><rect width="20" height="10" fill="red"/></svg>"#,
        )
        .unwrap();
        let source = Source::load(&svg).unwrap();
        assert_eq!(source.image.dimensions(), (1024, 1024));
        assert!(source.svg.is_some());

        let invalid = temp.path().join("invalid.svg");
        std::fs::write(&invalid, b"not svg").unwrap();
        assert!(matches!(
            Source::load(&invalid),
            Err(GenerationError::Svg { .. })
        ));
        assert!(matches!(
            Source::load(&temp.path().join("missing.png")),
            Err(GenerationError::Read { .. })
        ));
        let corrupt = temp.path().join("corrupt.png");
        std::fs::write(&corrupt, b"not png").unwrap();
        assert!(matches!(
            Source::load(&corrupt),
            Err(GenerationError::Decode { .. })
        ));
    }

    #[test]
    fn renders_svg_and_rejects_empty_viewboxes() {
        let valid = br#"<svg width="4" height="2" xmlns="http://www.w3.org/2000/svg"><rect width="4" height="2" fill="red"/></svg>"#;
        assert_eq!(
            render_svg(Path::new("x.svg"), valid, 8)
                .unwrap()
                .dimensions(),
            (8, 8)
        );
        assert!(render_svg(
            Path::new("x.svg"),
            br#"<svg width="0" height="2" xmlns="http://www.w3.org/2000/svg"/>"#,
            8
        )
        .is_err());
        assert!(matches!(
            render_svg(Path::new("x.svg"), valid, 0),
            Err(GenerationError::EmptyImage)
        ));
    }

    #[test]
    fn processes_fit_modes_padding_and_opaque_backgrounds() {
        let mut source_image = image::RgbaImage::new(2, 4);
        source_image.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        let source = Source {
            image: DynamicImage::ImageRgba8(source_image),
            svg: None,
        };
        let mut config = options();
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            config.fit = fit;
            config.padding = 10;
            let result = process(&source, 8, 8, &config, false, false, 20).unwrap();
            assert_eq!(result.image.dimensions(), (8, 8));
            assert!(result.color_count.unwrap() <= 16);
        }
        assert!(process(&source, 0, 8, &config, false, false, 0).is_err());
        config.colors = Some(1);
        assert!(process(&source, 8, 8, &config, false, false, 0).is_err());
        config.colors = Some(16);
        let opaque = process(&source, 8, 8, &config, true, false, 0).unwrap();
        assert!(opaque
            .image
            .to_rgba8()
            .pixels()
            .all(|pixel| pixel[3] == 255));
        let background = process(&source, 8, 8, &config, true, true, 0).unwrap();
        assert!(background
            .image
            .to_rgba8()
            .pixels()
            .all(|pixel| pixel.0 == config.android_background.0));

        // Upscaling raster inputs produces the requested dimensions even when larger than source.
        config.colors = None;
        let upscaled_raster = process(&source, 1080, 1080, &config, false, false, 0).unwrap();
        assert_eq!(upscaled_raster.image.dimensions(), (1080, 1080));

        // Upscaling SVG inputs re-renders directly at the target size for every fit mode.
        let svg_bytes =
            br#"<svg width="4" height="4" xmlns="http://www.w3.org/2000/svg"><rect width="4" height="4" fill="red"/></svg>"#
                .to_vec();
        let svg_source = Source {
            image: DynamicImage::new_rgba8(4, 4),
            svg: Some(svg_bytes),
        };
        for fit in [Fit::Contain, Fit::Cover, Fit::Stretch] {
            config.fit = fit;
            let upscaled_svg = process(&svg_source, 16, 12, &config, false, false, 0).unwrap();
            assert_eq!(upscaled_svg.image.dimensions(), (16, 12));
        }
        let bad_svg_source = Source {
            image: DynamicImage::new_rgba8(4, 4),
            svg: Some(b"not svg".to_vec()),
        };
        assert!(matches!(
            process(&bad_svg_source, 16, 16, &config, false, false, 0),
            Err(GenerationError::Svg { .. })
        ));
    }

    #[test]
    fn quantizes_rgba_and_supports_no_quantization() {
        let image = DynamicImage::ImageRgba8(image::RgbaImage::from_fn(8, 8, |x, _| {
            Rgba([x as u8, 1, 2, 3])
        }));
        let reduced = quantize(image.clone(), Some(2)).unwrap();
        assert!(reduced.color_count.unwrap() <= 2);
        assert!(reduced.image.to_rgba8().pixels().all(|pixel| pixel[3] == 3));
        let unchanged = quantize(image, None).unwrap();
        assert_eq!(unchanged.color_count, None);
        let large = DynamicImage::ImageRgba8(image::RgbaImage::from_fn(260, 260, |x, y| {
            Rgba([x as u8, y as u8, 2, 255])
        }));
        let large_reduced = quantize(large, Some(16)).unwrap();
        assert!(large_reduced.color_count.unwrap() <= 16);
        assert!(quantize(DynamicImage::new_rgba8(1, 1), Some(0)).is_err());
        assert!(quantize(DynamicImage::new_rgba8(1, 1), Some(257)).is_err());
    }

    #[test]
    #[allow(deprecated)]
    fn legacy_helpers_remain_available() {
        let svg = br#"<svg width="1" height="1" xmlns="http://www.w3.org/2000/svg"/>"#;
        assert_eq!(render_svg_to_image(svg).dimensions(), (32, 32));
        assert_eq!(
            reduce_colors(&DynamicImage::new_rgba8(2, 2), 2).dimensions(),
            (2, 2)
        );
    }

    #[test]
    #[should_panic(expected = "Failed to parse SVG")]
    #[allow(deprecated)]
    fn legacy_svg_helper_reports_invalid_input() {
        render_svg_to_image(b"invalid");
    }

    #[test]
    #[should_panic(expected = "valid color count")]
    #[allow(deprecated)]
    fn legacy_quantizer_reports_invalid_palette() {
        reduce_colors(&DynamicImage::new_rgba8(2, 2), 0);
    }
}
