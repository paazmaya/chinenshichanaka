use std::collections::BTreeSet;

use crate::options::{OutputFormat, Platform};

pub const WINDOWS_SIZES: &[u32] = &[16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 256];
pub const WINDOWS_STORE_ASSETS: &[StoreAsset] = &[
    StoreAsset {
        width: 71,
        height: 71,
        purpose: "Microsoft Store small tile (Square71x71Logo)",
        opaque: false,
    },
    StoreAsset {
        width: 150,
        height: 150,
        purpose: "Microsoft Store medium tile (Square150x150Logo)",
        opaque: false,
    },
    StoreAsset {
        width: 300,
        height: 300,
        purpose: "Microsoft Store 1:1 app tile icon",
        opaque: false,
    },
    StoreAsset {
        width: 310,
        height: 310,
        purpose: "Microsoft Store large tile (Square310x310Logo)",
        opaque: false,
    },
    StoreAsset {
        width: 310,
        height: 150,
        purpose: "Microsoft Store wide tile (Wide310x150Logo)",
        opaque: false,
    },
    StoreAsset {
        width: 584,
        height: 800,
        purpose: "Microsoft Store Xbox branded key art",
        opaque: false,
    },
    StoreAsset {
        width: 720,
        height: 1080,
        purpose: "Microsoft Store 2:3 poster art",
        opaque: false,
    },
    StoreAsset {
        width: 1080,
        height: 1080,
        purpose: "Microsoft Store 1:1 box art",
        opaque: false,
    },
    StoreAsset {
        width: 1440,
        height: 2160,
        purpose: "Microsoft Store 2:3 poster art (2x)",
        opaque: false,
    },
    StoreAsset {
        width: 1920,
        height: 1080,
        purpose: "Microsoft Store 16:9 super hero art",
        opaque: false,
    },
    StoreAsset {
        width: 2160,
        height: 2160,
        purpose: "Microsoft Store 1:1 box art (2x)",
        opaque: false,
    },
    StoreAsset {
        width: 2400,
        height: 1200,
        purpose: "Microsoft Store 2:1 holographic image",
        opaque: false,
    },
    StoreAsset {
        width: 3840,
        height: 2160,
        purpose: "Microsoft Store 16:9 super hero art (4K)",
        opaque: false,
    },
];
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
pub const MACOS_STORE_ASSETS: &[StoreAsset] = &[
    StoreAsset {
        width: 1024,
        height: 1024,
        purpose: "Mac App Store icon",
        opaque: true,
    },
    StoreAsset {
        width: 1280,
        height: 800,
        purpose: "Mac App Store 16:10 canvas (minimum)",
        opaque: true,
    },
    StoreAsset {
        width: 1440,
        height: 900,
        purpose: "Mac App Store 16:10 canvas",
        opaque: true,
    },
    StoreAsset {
        width: 1920,
        height: 1280,
        purpose: "Mac App Store 3:2 search results asset (minimum)",
        opaque: true,
    },
    StoreAsset {
        width: 2560,
        height: 1600,
        purpose: "Mac App Store 16:10 canvas (Retina)",
        opaque: true,
    },
    StoreAsset {
        width: 2880,
        height: 1800,
        purpose: "Mac App Store 16:10 canvas (Retina max)",
        opaque: true,
    },
    StoreAsset {
        width: 3840,
        height: 1646,
        purpose: "Mac App Store 21:9 product page header",
        opaque: true,
    },
    StoreAsset {
        width: 3840,
        height: 2560,
        purpose: "Mac App Store 3:2 search results asset (maximum)",
        opaque: true,
    },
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

#[derive(Clone, Copy, Debug)]
pub struct StoreAsset {
    pub width: u32,
    pub height: u32,
    pub purpose: &'static str,
    pub opaque: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct IosIcon {
    pub pixels: u32,
    pub points: &'static str,
    pub scale: &'static str,
    pub idiom: &'static str,
    pub subtype: Option<&'static str>,
    pub role: Option<&'static str>,
}

const fn ios_icon(
    pixels: u32,
    points: &'static str,
    scale: &'static str,
    idiom: &'static str,
) -> IosIcon {
    IosIcon {
        pixels,
        points,
        scale,
        idiom,
        subtype: None,
        role: None,
    }
}

const fn ios_watch_icon(
    pixels: u32,
    points: &'static str,
    scale: &'static str,
    subtype: Option<&'static str>,
    role: &'static str,
) -> IosIcon {
    IosIcon {
        pixels,
        points,
        scale,
        idiom: "watch",
        subtype,
        role: Some(role),
    }
}

pub const IOS_APPICON: &[IosIcon] = &[
    ios_icon(180, "60x60", "3x", "iphone"),
    ios_icon(80, "40x40", "2x", "iphone"),
    ios_icon(120, "40x40", "3x", "iphone"),
    ios_icon(120, "60x60", "2x", "iphone"),
    ios_icon(57, "57x57", "1x", "iphone"),
    ios_icon(58, "29x29", "2x", "iphone"),
    ios_icon(29, "29x29", "1x", "iphone"),
    ios_icon(87, "29x29", "3x", "iphone"),
    ios_icon(114, "57x57", "2x", "iphone"),
    ios_icon(40, "20x20", "2x", "iphone"),
    ios_icon(60, "20x20", "3x", "iphone"),
    ios_icon(1024, "1024x1024", "1x", "ios-marketing"),
    ios_icon(80, "40x40", "2x", "ipad"),
    ios_icon(72, "72x72", "1x", "ipad"),
    ios_icon(152, "76x76", "2x", "ipad"),
    ios_icon(100, "50x50", "2x", "ipad"),
    ios_icon(58, "29x29", "2x", "ipad"),
    ios_icon(76, "76x76", "1x", "ipad"),
    ios_icon(29, "29x29", "1x", "ipad"),
    ios_icon(50, "50x50", "1x", "ipad"),
    ios_icon(144, "72x72", "2x", "ipad"),
    ios_icon(40, "40x40", "1x", "ipad"),
    ios_icon(167, "83.5x83.5", "2x", "ipad"),
    ios_icon(20, "20x20", "1x", "ipad"),
    ios_icon(40, "20x20", "2x", "ipad"),
    ios_watch_icon(80, "40x40", "2x", Some("38mm"), "appLauncher"),
    ios_watch_icon(88, "44x44", "2x", Some("40mm"), "appLauncher"),
    ios_watch_icon(102, "51x51", "2x", Some("45mm"), "appLauncher"),
    ios_watch_icon(108, "54x54", "2x", Some("49mm"), "appLauncher"),
    ios_watch_icon(92, "46x46", "2x", Some("41mm"), "appLauncher"),
    ios_watch_icon(100, "50x50", "2x", Some("44mm"), "appLauncher"),
    ios_watch_icon(172, "86x86", "2x", Some("38mm"), "quickLook"),
    ios_watch_icon(196, "98x98", "2x", Some("42mm"), "quickLook"),
    ios_watch_icon(216, "108x108", "2x", Some("44mm"), "quickLook"),
    ios_watch_icon(234, "117x117", "2x", Some("45mm"), "quickLook"),
    ios_watch_icon(258, "129x129", "2x", Some("49mm"), "quickLook"),
    ios_watch_icon(48, "24x24", "2x", Some("38mm"), "notificationCenter"),
    ios_watch_icon(55, "27.5x27.5", "2x", Some("42mm"), "notificationCenter"),
    ios_watch_icon(66, "33x33", "2x", Some("45mm"), "notificationCenter"),
    ios_watch_icon(87, "29x29", "3x", None, "companionSettings"),
    ios_watch_icon(58, "29x29", "2x", None, "companionSettings"),
    ios_icon(1024, "1024x1024", "1x", "watch-marketing"),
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

fn ios_purpose(icon: &IosIcon) -> String {
    let idiom = match icon.idiom {
        "iphone" => "iPhone",
        "ipad" => "iPad",
        "ios-marketing" => "App Store marketing",
        "watch" => "watchOS",
        "watch-marketing" => "watchOS marketing",
        other => other,
    };
    match (icon.role, icon.subtype) {
        (Some(role), Some(subtype)) => {
            format!(
                "{idiom} {role} icon {subtype} at {} {}",
                icon.points, icon.scale
            )
        }
        (Some(role), None) => {
            format!("{idiom} {role} icon at {} {}", icon.points, icon.scale)
        }
        _ => format!("{idiom} icon at {} {}", icon.points, icon.scale),
    }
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
        for store in WINDOWS_STORE_ASSETS {
            assets.push(PngAsset {
                platform: Platform::Windows,
                path: format!("windows/store/{}x{}.png", store.width, store.height),
                width: store.width,
                height: store.height,
                purpose: store.purpose.to_owned(),
                opaque: store.opaque,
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
        for store in MACOS_STORE_ASSETS {
            assets.push(PngAsset {
                platform: Platform::Macos,
                path: format!("macos/store/{}x{}.png", store.width, store.height),
                width: store.width,
                height: store.height,
                purpose: store.purpose.to_owned(),
                opaque: store.opaque,
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
    }
    if platforms.contains(&Platform::Ios) {
        let mut rendered = BTreeSet::new();
        for icon in IOS_APPICON {
            if !rendered.insert(icon.pixels) {
                continue;
            }
            assets.push(PngAsset {
                platform: Platform::Ios,
                path: format!("ios/AppIcon.appiconset/{}.png", icon.pixels),
                width: icon.pixels,
                height: icon.pixels,
                purpose: ios_purpose(icon),
                opaque: icon.idiom.ends_with("marketing"),
                adaptive_layer: false,
                safe_padding: 0,
            });
        }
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
        assert_eq!(assets.len(), 112);
        assert!(assets
            .iter()
            .any(|asset| asset.path.ends_with("demo.png") && asset.width == 48));
        assert!(assets.iter().any(|asset| {
            asset.path == "windows/store/1080x1080.png"
                && asset.width == 1080
                && asset.height == 1080
                && asset.platform == Platform::Windows
        }));
        assert!(assets.iter().any(|asset| {
            asset.path == "windows/store/3840x2160.png"
                && asset.width == 3840
                && asset.height == 2160
                && asset.platform == Platform::Windows
        }));
        assert!(assets.iter().any(|asset| {
            asset.path == "macos/store/1024x1024.png"
                && asset.width == 1024
                && asset.height == 1024
                && asset.opaque
                && asset.platform == Platform::Macos
        }));
        assert!(assets.iter().any(|asset| {
            asset.path == "macos/store/3840x1646.png"
                && asset.width == 3840
                && asset.height == 1646
                && asset.opaque
                && asset.platform == Platform::Macos
        }));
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

    #[test]
    fn exercises_ios_icon_constructors_and_purpose_variants() {
        let app = ios_icon(10, "10x10", "1x", "iphone");
        assert_eq!(app.pixels, 10);
        assert_eq!(ios_purpose(&app), "iPhone icon at 10x10 1x");

        let watch = ios_watch_icon(20, "20x20", "2x", Some("44mm"), "quickLook");
        assert_eq!(watch.role, Some("quickLook"));
        assert_eq!(watch.subtype, Some("44mm"));
        assert_eq!(
            ios_purpose(&watch),
            "watchOS quickLook icon 44mm at 20x20 2x"
        );

        let settings = ios_watch_icon(30, "30x30", "1x", None, "companionSettings");
        assert_eq!(
            ios_purpose(&settings),
            "watchOS companionSettings icon at 30x30 1x"
        );

        let other = ios_icon(40, "40x40", "1x", "custom");
        assert_eq!(ios_purpose(&other), "custom icon at 40x40 1x");
        let marketing = ios_icon(1024, "1024x1024", "1x", "watch-marketing");
        assert_eq!(
            ios_purpose(&marketing),
            "watchOS marketing icon at 1024x1024 1x"
        );
    }

    #[test]
    fn exercises_each_png_platform_selection() {
        for platform in [
            Platform::Windows,
            Platform::Linux,
            Platform::Macos,
            Platform::Ios,
            Platform::Android,
            Platform::Web,
        ] {
            let assets = png_assets("demo", &[platform].into_iter().collect());
            assert!(!assets.is_empty());
            assert!(assets.iter().all(|asset| asset.platform == platform));
        }

        let ios = png_assets("demo", &[Platform::Ios].into_iter().collect());
        let unique_pixels: BTreeSet<_> = ios.iter().map(|asset| asset.width).collect();
        assert_eq!(ios.len(), unique_pixels.len());
    }
}
