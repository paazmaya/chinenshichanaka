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
        "linux/hicolor/48x48/apps/demo.png",
        "linux/hicolor/index.theme",
        "macos/AppIcon.appiconset/Contents.json",
        "ios/AppIcon.appiconset/Contents.json",
        "ios/AppIcon.appiconset/1024.png",
        "android/mipmap-anydpi-v26/ic_launcher.xml",
        "android/play-store-512.png",
        "web/manifest.webmanifest",
        "icon-manifest.json",
    ] {
        assert!(output.join(path).is_file(), "missing {path}");
    }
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
