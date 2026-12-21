use assert_cmd::Command;
use image::{ImageFormat, Rgba, RgbaImage};
use std::fs;
use std::path::Path;
use tempfile::tempdir;

fn source_png(path: &Path) {
    RgbaImage::from_fn(4, 3, |x, y| Rgba([x as u8 * 60, y as u8 * 60, 180, 255]))
        .save_with_format(path, ImageFormat::Png)
        .unwrap();
}

fn source_svg(path: &Path) {
    fs::write(
        path,
        br##"<svg width="12" height="8" xmlns="http://www.w3.org/2000/svg"><rect width="12" height="8" fill="#1267ab"/></svg>"##,
    )
    .unwrap();
}

#[test]
fn generates_complete_raster_iconset() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.png");
    let output = temp.path().join("icons");
    source_png(&input);

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .arg("--name")
        .arg("demo")
        .assert()
        .success();

    for path in [
        "windows/app.ico",
        "windows/store/300x300.png",
        "windows/store/1080x1080.png",
        "windows/store/1920x1080.png",
        "windows/store/3840x2160.png",
        "linux/hicolor/48x48/apps/demo.png",
        "linux/hicolor/index.theme",
        "macos/AppIcon.appiconset/Contents.json",
        "macos/store/1024x1024.png",
        "macos/store/2880x1800.png",
        "macos/store/3840x1646.png",
        "ios/AppIcon.appiconset/Contents.json",
        "ios/AppIcon.appiconset/1024.png",
        "android/mipmap-anydpi-v26/ic_launcher.xml",
        "android/play-store-512.png",
        "web/manifest.webmanifest",
        "icon-manifest.json",
    ] {
        assert!(output.join(path).is_file(), "missing {path}");
    }
    let ms_box = image::open(output.join("windows/store/1080x1080.png")).unwrap();
    assert_eq!((ms_box.width(), ms_box.height()), (1080, 1080));
    // Default fit mode is `cover`, so corners must be filled with the source image (no letterboxing).
    assert_eq!(ms_box.to_rgba8().get_pixel(0, 0)[3], 255);
    assert_eq!(ms_box.to_rgba8().get_pixel(1079, 1079)[3], 255);
    let mac_store = image::open(output.join("macos/store/1024x1024.png")).unwrap();
    assert_eq!((mac_store.width(), mac_store.height()), (1024, 1024));
    assert!(mac_store.to_rgba8().pixels().all(|pixel| pixel[3] == 255));
    assert!(!output.join("icon.svg").exists());
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("icon-manifest.json")).unwrap()).unwrap();
    assert!(manifest["artifacts"].as_array().unwrap().len() >= 40);
    for artifact in manifest["artifacts"].as_array().unwrap() {
        if artifact["format"] == "png" {
            assert!(artifact["colors"].as_u64().unwrap() <= 256);
        }
    }
}

#[test]
fn svg_input_emits_svg_and_respects_platform_selection() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.svg");
    let output = temp.path().join("icons");
    source_svg(&input);

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args(["--platform", "linux", "--platform", "web"])
        .args(["--format", "png", "--format", "svg"])
        .assert()
        .success();

    assert!(output.join("icon.svg").is_file());
    assert!(output.join("linux/hicolor/scalable/apps/app.svg").is_file());
    assert!(output.join("web/icons/icon.svg").is_file());
    assert!(!output.join("windows/app.ico").exists());
    let web: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("web/manifest.webmanifest")).unwrap())
            .unwrap();
    assert_eq!(web["icons"].as_array().unwrap().len(), 4);
}

#[test]
fn flat_flag_puts_all_files_directly_in_output_directory() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.svg");
    let output = temp.path().join("flat");
    source_svg(&input);

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args([
            "--platform",
            "windows",
            "--platform",
            "macos",
            "--platform",
            "web",
        ])
        .args(["--flat", "--no-quantize"])
        .assert()
        .success();

    for entry in fs::read_dir(&output).unwrap() {
        let entry = entry.unwrap();
        assert!(
            entry.file_type().unwrap().is_file(),
            "expected flat file, found {:?}",
            entry.path()
        );
    }
    for file in [
        "icon-manifest.json",
        "icon.svg",
        "windows-app.ico",
        "1080x1080.png",
        "1024x1024.png",
        "192x192.png",
        "512x512.png",
        "macos-AppIcon.appiconset-Contents.json",
        "web-manifest.webmanifest",
    ] {
        assert!(output.join(file).is_file(), "missing {file}");
    }
    assert!(!output.join("web-icons-icon.svg").exists());
    let web: serde_json::Value =
        serde_json::from_slice(&fs::read(output.join("web-manifest.webmanifest")).unwrap())
            .unwrap();
    assert_eq!(web["icons"][0]["src"], "192x192.png");
    assert_eq!(web["icons"][2]["src"], "512x512.png");
    assert_eq!(web["icons"][3]["src"], "icon.svg");
    let png_count = fs::read_dir(&output)
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .unwrap()
                .path()
                .extension()
                .is_some_and(|ext| ext == "png")
        })
        .count();
    // 48 raw PNG specs (windows 27 + macos 18 + web 3) deduplicate to 38 unique sizes.
    assert_eq!(png_count, 38);
}

#[test]
fn legacy_ico_output_contains_multiple_frames() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.png");
    let output = temp.path().join("favicon.ico");
    source_png(&input);

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .assert()
        .success();

    let bytes = fs::read(&output).unwrap();
    assert_eq!(image::guess_format(&bytes).unwrap(), ImageFormat::Ico);
    assert_eq!(u16::from_le_bytes([bytes[4], bytes[5]]), 14);
}

#[test]
fn handles_dry_run_force_and_errors() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.png");
    let output = temp.path().join("icons");
    source_png(&input);

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args(["--platform", "web", "--dry-run", "--verbose"])
        .assert()
        .success();
    assert!(!output.exists());

    fs::create_dir_all(&output).unwrap();
    fs::write(output.join("keep"), b"x").unwrap();
    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args(["--platform", "web"])
        .assert()
        .failure();
    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args(["--platform", "web", "--force", "--quiet"])
        .assert()
        .success();

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .arg(temp.path().join("missing.png"))
        .assert()
        .failure();
    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([input.as_os_str(), output.as_os_str()])
        .args(["--platform", "windows", "--format", "svg"])
        .assert()
        .failure();
}

#[test]
fn validates_cli_ranges_and_colors() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("input.png");
    source_png(&input);
    for args in [
        vec!["--colors", "1"],
        vec!["--colors", "many"],
        vec!["--padding", "46"],
        vec!["--padding", "many"],
        vec!["--background", "#123"],
        vec!["--name", "../bad"],
    ] {
        Command::cargo_bin("chinenshichanaka")
            .unwrap()
            .arg(&input)
            .args(args)
            .assert()
            .failure();
    }

    Command::cargo_bin("chinenshichanaka")
        .unwrap()
        .args([
            temp.path().join("missing.png").as_os_str(),
            temp.path().join("missing.ico").as_os_str(),
        ])
        .assert()
        .failure();
}
