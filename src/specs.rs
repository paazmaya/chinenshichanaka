use std::collections::BTreeSet;

use crate::options::{OutputFormat, Platform};

pub const WINDOWS_SIZES: &[u32] = &[16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256];
pub const LINUX_SIZES: &[u32] = &[16, 22, 24, 32, 48, 64, 96, 128, 256, 512];
pub const MACOS_ASSETS: &[(u32, &str, &str)] = &[
    (16, "16x16", "1x"),
    (32, "16x16", "2x"),
    (32, "32x32", "1x"),
    (64, "32x32", "2x"),
    (128, "128x128", "1x"),
    (256, "128x128", "2x"),
    (256, "256x256", "1x"),
    (512, "256x256", "2x"),
    (512, "512x512", "1x"),
    (1024, "512x512", "2x"),
];
pub const ANDROID_LEGACY: &[(&str, u32)] = &[
    ("ldpi", 36),
    ("mdpi", 48),
    ("hdpi", 72),
    ("xhdpi", 96),
    ("xxhdpi", 144),
    ("xxxhdpi", 192),
];
pub const ANDROID_ADAPTIVE: &[(&str, u32)] = &[
    ("mdpi", 108),
    ("hdpi", 162),
    ("xhdpi", 216),
    ("xxhdpi", 324),
    ("xxxhdpi", 432),
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PngAsset {
    pub platform: Platform,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub purpose: String,
    pub opaque: bool,
    pub adaptive_layer: bool,
    pub safe_padding: u8,
}

pub fn selected_platforms(selected: &[Platform]) -> BTreeSet<Platform> {
    if selected.is_empty() || selected.contains(&Platform::All) {
        [
            Platform::Windows,
            Platform::Linux,
            Platform::Macos,
            Platform::Ios,
            Platform::Android,
            Platform::Web,
        ]
        .into_iter()
        .collect()
    } else {
        selected.iter().copied().collect()
    }
}

pub fn selected_formats(selected: &[OutputFormat]) -> BTreeSet<OutputFormat> {
    if selected.is_empty() || selected.contains(&OutputFormat::All) {
        [OutputFormat::Png, OutputFormat::Svg, OutputFormat::Ico]
            .into_iter()
            .collect()
    } else {
        selected.iter().copied().collect()
    }
}

pub fn supports_format(platform: Platform, format: OutputFormat) -> bool {
    matches!(
        (platform, format),
        (Platform::Windows, OutputFormat::Ico | OutputFormat::Png)
            | (Platform::Linux, OutputFormat::Png | OutputFormat::Svg)
            | (Platform::Macos, OutputFormat::Png)
            | (Platform::Ios, OutputFormat::Png)
            | (Platform::Android, OutputFormat::Png)
            | (Platform::Web, OutputFormat::Png | OutputFormat::Svg)
    )
}

pub fn png_assets(name: &str, platforms: &BTreeSet<Platform>) -> Vec<PngAsset> {
    let mut assets = Vec::new();
    if platforms.contains(&Platform::Windows) {
        for size in WINDOWS_SIZES {
            assets.push(PngAsset {
                platform: Platform::Windows,
                path: format!("windows/png/{size}x{size}/{name}.png"),
                width: *size,
                height: *size,
                purpose: "Windows packaging asset".to_owned(),
                opaque: false,
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
    }
    if platforms.contains(&Platform::Linux) {
        for size in LINUX_SIZES {
            assets.push(PngAsset {
                platform: Platform::Linux,
                path: format!("linux/hicolor/{size}x{size}/apps/{name}.png"),
                width: *size,
                height: *size,
                purpose: "application".to_owned(),
                opaque: false,
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
    }
    if platforms.contains(&Platform::Macos) {
        for (index, (pixels, points, scale)) in MACOS_ASSETS.iter().enumerate() {
            assets.push(PngAsset {
                platform: Platform::Macos,
                path: format!(
                    "macos/AppIcon.appiconset/icon_{}_{}_{index}.png",
                    points, scale
                ),
                width: *pixels,
                height: *pixels,
                purpose: format!("macOS {points} point at {scale}"),
                opaque: false,
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
    }
    if platforms.contains(&Platform::Ios) {
        assets.push(PngAsset {
            platform: Platform::Ios,
            path: "ios/AppIcon.appiconset/AppIcon-1024.png".to_owned(),
            width: 1024,
            height: 1024,
            purpose: "App Store and Xcode single master".to_owned(),
            opaque: true,
            adaptive_layer: false,
            safe_padding: 0,
        });
    }
    if platforms.contains(&Platform::Android) {
        for (density, size) in ANDROID_LEGACY {
            assets.push(PngAsset {
                platform: Platform::Android,
                path: format!("android/mipmap-{density}/ic_launcher.png"),
                width: *size,
                height: *size,
                purpose: format!("legacy launcher {density}"),
                opaque: false,
                adaptive_layer: false,
                safe_padding: 0,
            });
            assets.push(PngAsset {
                platform: Platform::Android,
                path: format!("android/mipmap-{density}/ic_launcher_round.png"),
                width: *size,
                height: *size,
                purpose: format!("legacy round launcher {density}"),
                opaque: false,
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
        for (density, size) in ANDROID_ADAPTIVE {
            assets.push(PngAsset {
                platform: Platform::Android,
                path: format!("android/mipmap-{density}/ic_launcher_foreground.png"),
                width: *size,
                height: *size,
                purpose: format!("adaptive foreground {density}"),
                opaque: false,
                adaptive_layer: true,
                safe_padding: 20,
            });
            assets.push(PngAsset {
                platform: Platform::Android,
                path: format!("android/mipmap-{density}/ic_launcher_background.png"),
                width: *size,
                height: *size,
                purpose: format!("adaptive background {density}"),
                opaque: true,
                adaptive_layer: true,
                safe_padding: 0,
            });
        }
        assets.push(PngAsset {
            platform: Platform::Android,
            path: "android/play-store-512.png".to_owned(),
            width: 512,
            height: 512,
            purpose: "Google Play listing".to_owned(),
            opaque: true,
            adaptive_layer: false,
            safe_padding: 0,
        });
    }
    if platforms.contains(&Platform::Web) {
        assets.push(PngAsset {
            platform: Platform::Web,
            path: "web/icons/icon-192x192.png".to_owned(),
            width: 192,
            height: 192,
            purpose: "PWA any".to_owned(),
            opaque: false,
            adaptive_layer: false,
            safe_padding: 0,
        });
        assets.push(PngAsset {
            platform: Platform::Web,
            path: "web/icons/icon-512x512.png".to_owned(),
            width: 512,
            height: 512,
            purpose: "PWA any".to_owned(),
            opaque: false,
            adaptive_layer: false,
            safe_padding: 0,
        });
        assets.push(PngAsset {
            platform: Platform::Web,
            path: "web/icons/icon-maskable-512x512.png".to_owned(),
            width: 512,
            height: 512,
            purpose: "PWA maskable".to_owned(),
            opaque: false,
            adaptive_layer: false,
            safe_padding: 20,
        });
    }
    assets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_defaults() {
        assert_eq!(selected_platforms(&[]).len(), 6);
        assert_eq!(selected_platforms(&[Platform::All]).len(), 6);
        assert_eq!(
            selected_platforms(&[Platform::Ios]),
            [Platform::Ios].into_iter().collect()
        );
        assert_eq!(selected_formats(&[]).len(), 3);
        assert_eq!(selected_formats(&[OutputFormat::All]).len(), 3);
        assert_eq!(
            selected_formats(&[OutputFormat::Png]),
            [OutputFormat::Png].into_iter().collect()
        );
    }

    #[test]
    fn reports_format_support() {
        for platform in [
            Platform::Windows,
            Platform::Linux,
            Platform::Macos,
            Platform::Ios,
            Platform::Android,
            Platform::Web,
        ] {
            for format in [OutputFormat::Png, OutputFormat::Svg, OutputFormat::Ico] {
                let expected = matches!(
                    (platform, format),
                    (Platform::Windows, OutputFormat::Ico | OutputFormat::Png)
                        | (Platform::Linux, OutputFormat::Png | OutputFormat::Svg)
                        | (Platform::Macos, OutputFormat::Png)
                        | (Platform::Ios, OutputFormat::Png)
                        | (Platform::Android, OutputFormat::Png)
                        | (Platform::Web, OutputFormat::Png | OutputFormat::Svg)
                );
                assert_eq!(supports_format(platform, format), expected);
            }
        }
    }

    #[test]
    fn builds_complete_asset_catalog() {
        let assets = png_assets("demo", &selected_platforms(&[]));
        assert_eq!(assets.len(), 61);
        assert!(assets
            .iter()
            .any(|asset| asset.path.ends_with("demo.png") && asset.width == 48));
        assert!(assets
            .iter()
            .any(|asset| asset.width == 1024 && asset.platform == Platform::Ios));
        assert!(assets
            .iter()
            .any(|asset| asset.path.ends_with("foreground.png") && asset.safe_padding == 20));
        assert!(assets
            .iter()
            .any(|asset| asset.purpose == "PWA maskable" && asset.safe_padding == 20));
    }
}
