use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder};
use sha2::{Digest, Sha256};

use crate::error::{GenerationError, Result};
use crate::manifest::{output_path, Artifact, IconManifest};
use crate::options::{GenerationOptions, OutputFormat, Platform};
use crate::pipeline::{process, Source};
use crate::specs::{png_assets, selected_formats, selected_platforms, WINDOWS_SIZES};

pub struct GenerationReport {
    pub output: PathBuf,
    pub artifacts: Vec<Artifact>,
}

pub fn generate(options: &GenerationOptions) -> Result<GenerationReport> {
    options.validate()?;
    let source = Source::load(&options.input)?;
    let platforms = selected_platforms(&options.platforms);
    let formats = selected_formats(&options.formats);
    let report = GenerationReport {
        output: options.output.clone(),
        artifacts: plan_artifacts(options, &source, &platforms, &formats),
    };
    if options.dry_run {
        return Ok(report);
    }
    prepare_output(&options.output, options.force)?;
    if let Err(error) = generate_into(options, &source, &platforms, &formats) {
        let _ = fs::remove_dir_all(&options.output);
        return Err(error);
    }
    Ok(report)
}

pub fn generate_legacy_ico(options: &GenerationOptions) -> Result<()> {
    options.validate()?;
    let source = Source::load(&options.input)?;
    let bytes =
        encode_ico(&source, options).expect("validated options and loaded image can form an ICO");
    match options.output.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            io_result(parent, fs::create_dir_all(parent))?;
        }
        Some(_) | None => {}
    }
    write_file(&options.output, &bytes)
}

fn prepare_output(output: &Path, force: bool) -> Result<()> {
    if output.exists() {
        let mut entries = io_result(output, output.read_dir())?;
        let has_entries = entries.next().is_some();
        if has_entries && !force {
            return Err(GenerationError::OutputExists(output.to_path_buf()));
        }
        if has_entries {
            io_result(output, fs::remove_dir_all(output))?;
        } else if force {
            io_result(output, fs::remove_dir(output))?;
        }
    }
    io_result(output, fs::create_dir_all(output))
}

fn generate_into(
    options: &GenerationOptions,
    source: &Source,
    platforms: &BTreeSet<Platform>,
    formats: &BTreeSet<OutputFormat>,
) -> Result<()> {
    let mut artifacts = Vec::new();
    let flat = options.flat;
    let png_specs = select_png_specs(png_assets(&options.name, platforms), flat);
    if formats.contains(&OutputFormat::Png) {
        artifacts.extend(generate_png_assets(options, source, &png_specs)?);
    }

    if platforms.contains(&Platform::Windows) && formats.contains(&OutputFormat::Ico) {
        let bytes = encode_ico(source, options)?;
        let path = output_path("windows/app.ico", flat);
        write_file(&options.output.join(&path), &bytes)?;
        artifacts.push(Artifact {
            path,
            platform: "windows".to_owned(),
            format: "ico".to_owned(),
            width: None,
            height: None,
            purpose: format!(
                "multi-resolution ICO ({})",
                WINDOWS_SIZES
                    .iter()
                    .map(u32::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            colors: options.colors,
            destination: "Windows executable or installer icon".to_owned(),
        });
    }

    let has_svg = source.svg.is_some()
        && formats.contains(&OutputFormat::Svg)
        && (platforms.contains(&Platform::Linux) || platforms.contains(&Platform::Web));
    if has_svg {
        let bytes = source.svg.as_deref().unwrap_or_default();
        let paths = [
            "icon.svg".to_owned(),
            format!("linux/hicolor/scalable/apps/{}.svg", options.name),
            "web/icons/icon.svg".to_owned(),
        ];
        for (path, platform) in [(&paths[0], "all"), (&paths[1], "linux"), (&paths[2], "web")] {
            if (platform == "linux" && !platforms.contains(&Platform::Linux))
                || (platform == "web" && !platforms.contains(&Platform::Web))
                || (flat && platform != "all")
            {
                continue;
            }
            let emitted_path = output_path(path, flat);
            write_file(&options.output.join(&emitted_path), bytes)?;
            artifacts.push(Artifact {
                path: emitted_path,
                platform: platform.to_owned(),
                format: "svg".to_owned(),
                width: None,
                height: None,
                purpose: "source SVG".to_owned(),
                colors: None,
                destination: if platform == "all" {
                    "shared scalable icon"
                } else {
                    "platform scalable icon"
                }
                .to_owned(),
            });
        }
    }

    if platforms.contains(&Platform::Macos) && formats.contains(&OutputFormat::Png) {
        let path = output_path("macos/AppIcon.appiconset/Contents.json", flat);
        write_file(
            &options.output.join(&path),
            &crate::manifest::macos_contents(flat),
        )?;
        artifacts.push(metadata_artifact(
            &path,
            Platform::Macos,
            "json",
            "Xcode asset catalog metadata",
        ));
    }
    if platforms.contains(&Platform::Ios) && formats.contains(&OutputFormat::Png) {
        let path = output_path("ios/AppIcon.appiconset/Contents.json", flat);
        write_file(
            &options.output.join(&path),
            &crate::manifest::ios_contents(flat),
        )?;
        artifacts.push(metadata_artifact(
            &path,
            Platform::Ios,
            "json",
            "Xcode asset catalog metadata",
        ));
    }
    if platforms.contains(&Platform::Android) && formats.contains(&OutputFormat::Png) {
        let xml = crate::manifest::android_launcher_xml();
        for logical in [
            "android/mipmap-anydpi-v26/ic_launcher.xml",
            "android/mipmap-anydpi-v26/ic_launcher_round.xml",
        ] {
            let path = output_path(logical, flat);
            write_file(&options.output.join(&path), &xml)?;
            artifacts.push(metadata_artifact(
                &path,
                Platform::Android,
                "xml",
                "adaptive launcher declaration",
            ));
        }
    }
    if platforms.contains(&Platform::Linux) && formats.contains(&OutputFormat::Png) {
        let path = output_path("linux/hicolor/index.theme", flat);
        write_file(
            &options.output.join(&path),
            &crate::manifest::linux_index_theme(&options.name, has_svg),
        )?;
        artifacts.push(metadata_artifact(
            &path,
            Platform::Linux,
            "ini",
            "Freedesktop icon theme metadata",
        ));
    }
    if platforms.contains(&Platform::Web) && formats.contains(&OutputFormat::Png) {
        let short_name = options.short_name.as_deref().unwrap_or(&options.name);
        let path = output_path("web/manifest.webmanifest", flat);
        write_file(
            &options.output.join(&path),
            &crate::manifest::web_manifest(&options.name, short_name, has_svg, flat),
        )?;
        artifacts.push(metadata_artifact(
            &path,
            Platform::Web,
            "json",
            "PWA icon manifest",
        ));
    }

    let manifest = IconManifest {
        schema_version: 1,
        generator: "chinenshichanaka".to_owned(),
        generator_version: env!("CARGO_PKG_VERSION").to_owned(),
        app_name: options.name.clone(),
        short_name: options.short_name.clone(),
        source_sha256: sha256(source.svg.as_deref().unwrap_or(&[]), &options.input)?,
        artifacts,
    };
    let manifest_bytes = crate::manifest::serialize_json(&manifest, "icon manifest")
        .expect("icon manifest is composed only of serializable primitives");
    write_file(&options.output.join("icon-manifest.json"), &manifest_bytes)?;
    if let Some(copy) = &options.manifest_copy {
        write_file(copy, &manifest_bytes)?;
    }
    Ok(())
}

fn plan_artifacts(
    options: &GenerationOptions,
    source: &Source,
    platforms: &BTreeSet<Platform>,
    formats: &BTreeSet<OutputFormat>,
) -> Vec<Artifact> {
    let mut artifacts = Vec::new();
    let flat = options.flat;
    if formats.contains(&OutputFormat::Png) {
        let png_specs = select_png_specs(png_assets(&options.name, platforms), flat);
        artifacts.extend(
            png_specs
                .iter()
                .map(|asset| Artifact::from_png(asset, options.colors, flat)),
        );
    }
    if platforms.contains(&Platform::Windows) && formats.contains(&OutputFormat::Ico) {
        artifacts.push(Artifact {
            path: output_path("windows/app.ico", flat),
            platform: "windows".to_owned(),
            format: "ico".to_owned(),
            width: None,
            height: None,
            purpose: "multi-resolution ICO".to_owned(),
            colors: options.colors,
            destination: "Windows executable or installer icon".to_owned(),
        });
    }
    if source.svg.is_some()
        && formats.contains(&OutputFormat::Svg)
        && (platforms.contains(&Platform::Linux) || platforms.contains(&Platform::Web))
    {
        artifacts.push(Artifact {
            path: output_path("icon.svg", flat),
            platform: "all".to_owned(),
            format: "svg".to_owned(),
            width: None,
            height: None,
            purpose: "source SVG".to_owned(),
            colors: None,
            destination: "shared scalable icon".to_owned(),
        });
    }
    artifacts
}

fn flat_spec_priority(spec: &crate::specs::PngAsset) -> (bool, bool, bool) {
    let is_background = spec.adaptive_layer && spec.path.ends_with("background.png");
    let is_padded = spec.safe_padding > 0;
    (is_background, is_padded, !spec.opaque)
}

fn select_png_specs(specs: Vec<crate::specs::PngAsset>, flat: bool) -> Vec<crate::specs::PngAsset> {
    if !flat {
        return specs;
    }
    let mut by_size: std::collections::BTreeMap<(u32, u32), crate::specs::PngAsset> =
        std::collections::BTreeMap::new();
    for spec in specs {
        let key = (spec.width, spec.height);
        let replace = by_size
            .get(&key)
            .is_none_or(|existing| flat_spec_priority(&spec) < flat_spec_priority(existing));
        if replace {
            by_size.insert(key, spec);
        }
    }
    by_size.into_values().collect()
}

fn emitted_png_path(spec: &crate::specs::PngAsset, flat: bool) -> String {
    if flat {
        format!("{}x{}.png", spec.width, spec.height)
    } else {
        spec.path.clone()
    }
}

fn generate_png_artifact(
    options: &GenerationOptions,
    source: &Source,
    spec: &crate::specs::PngAsset,
) -> Result<Artifact> {
    let processed = process(
        source,
        spec.width,
        spec.height,
        options,
        spec.opaque,
        spec.adaptive_layer && spec.path.ends_with("background.png"),
        spec.safe_padding,
    )?;
    let bytes = encode_png(&processed.image);
    let emitted_path = emitted_png_path(spec, options.flat);
    write_file(&options.output.join(&emitted_path), &bytes)?;
    Ok(Artifact::from_png(
        spec,
        processed.color_count,
        options.flat,
    ))
}

fn generate_png_assets(
    options: &GenerationOptions,
    source: &Source,
    png_specs: &[crate::specs::PngAsset],
) -> Result<Vec<Artifact>> {
    let parents: BTreeSet<PathBuf> = png_specs
        .iter()
        .map(|spec| {
            options
                .output
                .join(emitted_png_path(spec, options.flat))
                .parent()
                .expect("catalog PNG paths always have a parent directory")
                .to_path_buf()
        })
        .collect();
    for parent in parents {
        io_result(&parent, fs::create_dir_all(&parent))?;
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let worker_count = std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(1)
            .min(png_specs.len().max(1));
        let next = std::sync::atomic::AtomicUsize::new(0);
        let collected = std::sync::Mutex::new(Vec::with_capacity(png_specs.len()));
        std::thread::scope(|scope| {
            for _ in 0..worker_count {
                scope.spawn(|| loop {
                    let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(spec) = png_specs.get(index) else {
                        break;
                    };
                    let result = generate_png_artifact(options, source, spec);
                    collected.lock().unwrap().push((index, result));
                });
            }
        });
        let mut results: Vec<Option<Result<Artifact>>> =
            (0..png_specs.len()).map(|_| None).collect();
        for (index, result) in collected.into_inner().unwrap() {
            results[index] = Some(result);
        }
        results
            .into_iter()
            .map(|slot| slot.expect("every PNG spec was processed"))
            .collect()
    }
    #[cfg(target_family = "wasm")]
    {
        png_specs
            .iter()
            .map(|spec| generate_png_artifact(options, source, spec))
            .collect()
    }
}

fn encode_png(image: &image::DynamicImage) -> Vec<u8> {
    let mut bytes = Vec::new();
    let raw = image
        .as_rgba8()
        .expect("processed images are always RGBA8")
        .as_raw();
    PngEncoder::new_with_quality(&mut bytes, CompressionType::Fast, FilterType::Sub)
        .write_image(raw, image.width(), image.height(), ExtendedColorType::Rgba8)
        .expect("RGBA8 target images always have valid PNG dimensions");
    bytes
}

fn metadata_artifact(path: &str, platform: Platform, format: &str, purpose: &str) -> Artifact {
    Artifact {
        path: path.to_owned(),
        platform: crate::manifest::platform_name(platform).to_owned(),
        format: format.to_owned(),
        width: None,
        height: None,
        purpose: purpose.to_owned(),
        colors: None,
        destination: "platform-native metadata".to_owned(),
    }
}

fn encode_ico(source: &Source, options: &GenerationOptions) -> Result<Vec<u8>> {
    let mut frames = Vec::new();
    for size in WINDOWS_SIZES {
        let processed = process(source, *size, *size, options, false, false, 0)?;
        let rgba = processed.image.to_rgba8();
        frames.push(
            IcoFrame::as_png(rgba.as_raw(), *size, *size, ExtendedColorType::Rgba8)
                .expect("catalog ICO dimensions are between 1 and 256"),
        );
    }
    let mut output = Vec::new();
    IcoEncoder::new(&mut output)
        .encode_images(&frames)
        .expect("catalog always contains a valid nonempty ICO frame list");
    Ok(output)
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            io_result(parent, fs::create_dir_all(parent))?;
        }
    }
    io_result(path, fs::write(path, bytes))
}

fn sha256(source: &[u8], path: &Path) -> Result<String> {
    let data = if source.is_empty() {
        io_read(path, fs::read(path))?
    } else {
        source.to_vec()
    };
    Ok(Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

fn io_result<T>(path: &Path, result: std::io::Result<T>) -> Result<T> {
    result.map_err(|source| GenerationError::Write {
        path: path.to_path_buf(),
        source,
    })
}

fn io_read<T>(path: &Path, result: std::io::Result<T>) -> Result<T> {
    result.map_err(|source| GenerationError::Read {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::{Filter, Fit, RgbaColor};
    use image::{Rgba, RgbaImage};
    use tempfile::tempdir;

    fn options(input: PathBuf, output: PathBuf) -> GenerationOptions {
        GenerationOptions {
            input,
            output,
            name: "demo".to_owned(),
            short_name: Some("Demo".to_owned()),
            platforms: vec![Platform::All],
            formats: vec![OutputFormat::All],
            colors: Some(16),
            fit: Fit::Cover,
            padding: 0,
            background: RgbaColor::transparent(),
            android_background: RgbaColor::parse("#123456").unwrap(),
            filter: Filter::Nearest,
            force: false,
            dry_run: false,
            flat: false,
            manifest_copy: None,
        }
    }

    fn source(path: &Path) {
        RgbaImage::from_pixel(3, 2, Rgba([1, 2, 3, 255]))
            .save(path)
            .unwrap();
    }

    #[test]
    fn generates_and_plans_selected_assets() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let output = temp.path().join("icons");
        let mut config = options(input, output);
        config.colors = None;
        config.manifest_copy = Some(temp.path().join("copy.json"));
        let report = generate(&config).unwrap();
        assert!(report.output.is_dir());
        assert!(config.manifest_copy.unwrap().is_file());
        assert!(report
            .artifacts
            .iter()
            .any(|artifact| { artifact.destination == "Windows executable or installer icon" }));

        config = options(temp.path().join("missing.png"), temp.path().join("dry"));
        config.dry_run = true;
        assert!(generate(&config).is_err());
        config.input = temp.path().join("input.png");
        assert!(generate(&config).unwrap().output.ends_with("dry"));
        assert!(!config.output.exists());

        config.name.clear();
        assert!(generate(&config).is_err());
    }

    #[test]
    fn generates_flat_output_without_subdirectories() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let output = temp.path().join("flat-icons");
        let mut config = options(input, output.clone());
        config.colors = None;
        config.flat = true;

        let report = generate(&config).unwrap();
        assert!(report
            .artifacts
            .iter()
            .all(|artifact| !artifact.path.contains('/')));
        let png_paths: Vec<_> = report
            .artifacts
            .iter()
            .filter(|artifact| artifact.format == "png")
            .map(|artifact| artifact.path.as_str())
            .collect();
        let unique_png_paths: BTreeSet<_> = png_paths.iter().copied().collect();
        assert_eq!(png_paths.len(), unique_png_paths.len());
        assert!(unique_png_paths.contains("1080x1080.png"));
        assert!(unique_png_paths.contains("1024x1024.png"));
        assert!(unique_png_paths.contains("512x512.png"));
        assert!(unique_png_paths.len() < png_assets("demo", &selected_platforms(&[])).len());

        for entry in fs::read_dir(&output).unwrap() {
            assert!(entry.unwrap().file_type().unwrap().is_file());
        }
        for file in [
            "icon-manifest.json",
            "windows-app.ico",
            "1080x1080.png",
            "1024x1024.png",
            "512x512.png",
            "macos-AppIcon.appiconset-Contents.json",
            "ios-AppIcon.appiconset-Contents.json",
            "android-mipmap-anydpi-v26-ic_launcher.xml",
            "linux-hicolor-index.theme",
            "web-manifest.webmanifest",
        ] {
            assert!(output.join(file).is_file(), "missing flat file {file}");
        }
        // Opaque store sizes win deduplication over transparent icon variants.
        let store_1024 = image::open(output.join("1024x1024.png")).unwrap();
        assert!(store_1024.to_rgba8().pixels().all(|pixel| pixel[3] == 255));
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("icon-manifest.json")).unwrap()).unwrap();
        for artifact in manifest["artifacts"].as_array().unwrap() {
            let path = artifact["path"].as_str().unwrap();
            assert!(!path.contains('/'), "unexpected nested path {path}");
            assert!(output.join(path).is_file(), "missing artifact {path}");
        }
    }

    #[test]
    fn handles_output_replacement_and_failures() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let output = temp.path().join("icons");
        fs::create_dir(&output).unwrap();
        let mut config = options(input.clone(), output.clone());
        prepare_output(&output, false).unwrap();
        fs::write(output.join("keep"), b"x").unwrap();
        assert!(matches!(
            prepare_output(&output, false),
            Err(GenerationError::OutputExists(_))
        ));
        config.force = true;
        prepare_output(&output, true).unwrap();
        assert!(!output.join("keep").exists());

        let empty_file = temp.path().join("file");
        fs::write(&empty_file, b"x").unwrap();
        assert!(prepare_output(&empty_file, false).is_err());

        let parent_file = temp.path().join("parent");
        fs::write(&parent_file, b"x").unwrap();
        assert!(prepare_output(&parent_file.join("output"), false).is_err());
        assert!(write_file(&parent_file.join("file"), b"x").is_err());
        config.output = parent_file.join("icons");
        assert!(generate(&config).is_err());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            let locked = temp.path().join("locked");
            fs::create_dir(&locked).unwrap();
            let nonempty = locked.join("nonempty");
            fs::create_dir(&nonempty).unwrap();
            fs::write(nonempty.join("keep"), b"x").unwrap();
            let empty = locked.join("empty");
            fs::create_dir(&empty).unwrap();
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o500)).unwrap();
            assert!(prepare_output(&nonempty, true).is_err());
            assert!(prepare_output(&empty, true).is_err());
            fs::set_permissions(&locked, fs::Permissions::from_mode(0o700)).unwrap();
        }
    }

    #[test]
    fn cleans_up_partial_generation_after_write_error() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let output = temp.path().join("icons");
        let manifest_directory = temp.path().join("manifest-copy");
        fs::create_dir(&manifest_directory).unwrap();
        let mut config = options(input, output.clone());
        config.platforms = vec![Platform::Linux];
        config.formats = vec![OutputFormat::Png];
        config.manifest_copy = Some(manifest_directory);
        assert!(generate(&config).is_err());
        assert!(!output.exists());
    }

    #[test]
    fn supports_legacy_and_low_level_encoders() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let output = temp.path().join("app.ico");
        let config = options(input, output.clone());
        generate_legacy_ico(&config).unwrap();
        assert!(output.exists());
        let mut invalid = config.clone();
        invalid.name.clear();
        assert!(generate_legacy_ico(&invalid).is_err());
        invalid = config.clone();
        invalid.input = temp.path().join("missing.png");
        assert!(generate_legacy_ico(&invalid).is_err());
        invalid = config.clone();
        invalid.output = temp.path().join("missing-parent").join("out.ico");
        assert!(generate_legacy_ico(&invalid).is_ok());

        let image = image::DynamicImage::new_rgba8(1, 1);
        assert!(!encode_png(&image).is_empty());
        let source = Source { image, svg: None };
        assert!(!encode_ico(&source, &config).unwrap().is_empty());
        assert!(encode_ico(
            &Source {
                image: image::DynamicImage::new_rgba8(0, 0),
                svg: None,
            },
            &config
        )
        .is_err());
        let parent_file = temp.path().join("parent-file");
        fs::write(&parent_file, b"x").unwrap();
        invalid.output = parent_file.join("out.ico");
        assert!(generate_legacy_ico(&invalid).is_err());
        invalid.output = PathBuf::new();
        assert!(generate_legacy_ico(&invalid).is_err());
        invalid.output = PathBuf::from(std::path::MAIN_SEPARATOR.to_string());
        assert!(generate_legacy_ico(&invalid).is_err());
        write_file(Path::new("chinenshichanaka-relative-test.tmp"), b"x").unwrap();
        fs::remove_file("chinenshichanaka-relative-test.tmp").unwrap();
    }

    #[test]
    #[should_panic(expected = "RGBA8 target images always have valid PNG dimensions")]
    fn encoder_rejects_empty_png() {
        encode_png(&image::DynamicImage::new_rgba8(0, 0));
    }

    #[test]
    fn hashes_and_plans_svg_platform_variants() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.svg");
        fs::write(
            &input,
            br#"<svg width="1" height="1" xmlns="http://www.w3.org/2000/svg"/>"#,
        )
        .unwrap();
        let loaded = Source::load(&input).unwrap();
        assert_eq!(
            sha256(loaded.svg.as_deref().unwrap(), &input)
                .unwrap()
                .len(),
            64
        );
        assert_eq!(sha256(&[], &input).unwrap().len(), 64);
        assert!(sha256(&[], &temp.path().join("missing")).is_err());

        let mut config = options(input, temp.path().join("linux"));
        config.platforms = vec![Platform::Linux];
        config.formats = vec![OutputFormat::Svg];
        generate(&config).unwrap();
        assert!(config.output.join("icon.svg").exists());
        assert!(config
            .output
            .join("linux/hicolor/scalable/apps/demo.svg")
            .exists());
        assert!(!config.output.join("web/icons/icon.svg").exists());

        config.output = temp.path().join("web");
        config.platforms = vec![Platform::Web];
        generate(&config).unwrap();
        assert!(config.output.join("web/icons/icon.svg").exists());
        assert!(!config
            .output
            .join("linux/hicolor/scalable/apps/demo.svg")
            .exists());
    }

    #[test]
    fn propagates_each_generation_stage_error() {
        let temp = tempdir().unwrap();
        let input = temp.path().join("input.png");
        source(&input);
        let base = Source::load(&input).unwrap();
        let mut config = options(input.clone(), temp.path().join("output"));
        let empty = Source {
            image: image::DynamicImage::new_rgba8(0, 0),
            svg: None,
        };
        assert!(generate_into(
            &config,
            &empty,
            &[Platform::Windows].into_iter().collect(),
            &[OutputFormat::Png].into_iter().collect()
        )
        .is_err());

        let blocked_output = temp.path().join("blocked-output");
        fs::write(&blocked_output, b"x").unwrap();
        config.output = blocked_output.clone();
        assert!(generate_into(
            &config,
            &base,
            &[Platform::Windows].into_iter().collect(),
            &[OutputFormat::Png].into_iter().collect()
        )
        .is_err());

        let blocked_png_output = temp.path().join("blocked-png-output");
        fs::create_dir_all(blocked_png_output.join("windows/store/1080x1080.png")).unwrap();
        config.output = blocked_png_output;
        assert!(generate_into(
            &config,
            &base,
            &[Platform::Windows].into_iter().collect(),
            &[OutputFormat::Png].into_iter().collect()
        )
        .is_err());
        config.output = blocked_output.clone();
        assert!(generate_into(
            &config,
            &base,
            &[Platform::Windows].into_iter().collect(),
            &[OutputFormat::Ico].into_iter().collect()
        )
        .is_err());
        assert!(generate_into(
            &config,
            &empty,
            &[Platform::Windows].into_iter().collect(),
            &[OutputFormat::Ico].into_iter().collect()
        )
        .is_err());

        let svg_input = temp.path().join("input.svg");
        fs::write(
            &svg_input,
            br#"<svg width="1" height="1" xmlns="http://www.w3.org/2000/svg"/>"#,
        )
        .unwrap();
        let svg = Source::load(&svg_input).unwrap();
        let output_file = temp.path().join("output-file");
        fs::write(&output_file, b"x").unwrap();
        config.input = svg_input;
        config.output = output_file;
        assert!(generate_into(
            &config,
            &svg,
            &[Platform::Linux].into_iter().collect(),
            &[OutputFormat::Svg].into_iter().collect()
        )
        .is_err());

        for (platform, blocker) in [
            (Platform::Macos, "macos/AppIcon.appiconset/Contents.json"),
            (Platform::Ios, "ios/AppIcon.appiconset/Contents.json"),
            (
                Platform::Android,
                "android/mipmap-anydpi-v26/ic_launcher.xml",
            ),
            (Platform::Linux, "linux/hicolor/index.theme"),
            (Platform::Web, "web/manifest.webmanifest"),
        ] {
            config = options(
                input.clone(),
                temp.path().join(format!("block-{platform:?}")),
            );
            fs::create_dir_all(config.output.join(blocker)).unwrap();
            assert!(generate_into(
                &config,
                &base,
                &[platform].into_iter().collect(),
                &[OutputFormat::Png].into_iter().collect()
            )
            .is_err());
        }

        config = options(
            temp.path().join("missing-source"),
            temp.path().join("manifest-source-error"),
        );
        assert!(generate_into(&config, &base, &BTreeSet::new(), &BTreeSet::new()).is_err());

        config = options(input, temp.path().join("manifest-write-error"));
        fs::create_dir_all(config.output.join("icon-manifest.json")).unwrap();
        assert!(generate_into(&config, &base, &BTreeSet::new(), &BTreeSet::new()).is_err());
    }
}
