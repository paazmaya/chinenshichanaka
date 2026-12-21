use serde::Serialize;
use serde_json::{json, Value};

use crate::error::{GenerationError, Result};
use crate::options::Platform;
use crate::specs::PngAsset;

pub struct Artifact {
    pub path: String,
    pub platform: String,
    pub format: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub purpose: String,
    pub destination: String,
    pub colors: Option<usize>,
}

pub fn output_path(path: &str, flat: bool) -> String {
    if flat {
        path.replace('/', "-")
    } else {
        path.to_owned()
    }
}

impl Artifact {
    pub fn from_png(asset: &PngAsset, colors: Option<usize>, flat: bool) -> Self {
        let destination = if asset.path.starts_with("windows/store/") {
            "Microsoft Store listing asset"
        } else if asset.path.starts_with("macos/store/") {
            "Mac App Store listing asset"
        } else {
            match asset.platform {
                Platform::Windows => "Windows packaging or installer",
                Platform::Linux => "hicolor icon theme / XDG desktop entry",
                Platform::Macos => "macOS AppIcon asset catalog",
                Platform::Ios => "iOS AppIcon asset catalog",
                Platform::Android => "Android res/mipmap resources or Play Console",
                Platform::Web => "PWA icon manifest",
                Platform::All => "shared icon resource",
            }
        };
        Self {
            path: output_path(&asset.path, flat),
            platform: platform_name(asset.platform).to_owned(),
            format: "png".to_owned(),
            width: Some(asset.width),
            height: Some(asset.height),
            purpose: asset.purpose.clone(),
            destination: destination.to_owned(),
            colors,
        }
    }
}

pub struct IconManifest {
    pub schema_version: u8,
    pub generator: String,
    pub generator_version: String,
    pub app_name: String,
    pub short_name: Option<String>,
    pub source_sha256: String,
    pub artifacts: Vec<Artifact>,
}

impl Serialize for Artifact {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut object = serde_json::Map::new();
        object.insert("path".to_owned(), self.path.clone().into());
        object.insert("platform".to_owned(), self.platform.clone().into());
        object.insert("format".to_owned(), self.format.clone().into());
        object.insert("purpose".to_owned(), self.purpose.clone().into());
        object.insert("destination".to_owned(), self.destination.clone().into());
        if let Some(width) = self.width {
            object.insert("width".to_owned(), width.into());
        }
        if let Some(height) = self.height {
            object.insert("height".to_owned(), height.into());
        }
        if let Some(colors) = self.colors {
            object.insert("colors".to_owned(), colors.into());
        }
        Value::Object(object).serialize(serializer)
    }
}

impl Serialize for IconManifest {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut object = serde_json::Map::new();
        object.insert("schema_version".to_owned(), self.schema_version.into());
        object.insert("generator".to_owned(), self.generator.clone().into());
        object.insert(
            "generator_version".to_owned(),
            self.generator_version.clone().into(),
        );
        object.insert("app_name".to_owned(), self.app_name.clone().into());
        object.insert(
            "source_sha256".to_owned(),
            self.source_sha256.clone().into(),
        );
        object.insert("artifacts".to_owned(), json!(self.artifacts));
        if let Some(short_name) = &self.short_name {
            object.insert("short_name".to_owned(), short_name.clone().into());
        }
        Value::Object(object).serialize(serializer)
    }
}

pub fn platform_name(platform: Platform) -> &'static str {
    match platform {
        Platform::Windows => "windows",
        Platform::All => "all",
        Platform::Linux => "linux",
        Platform::Macos => "macos",
        Platform::Ios => "ios",
        Platform::Android => "android",
        Platform::Web => "web",
    }
}

pub fn serialize_json(value: &impl Serialize, format: &'static str) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .map_err(|source| GenerationError::Serialize { format, source })?;
    bytes.push(b'\n');
    Ok(bytes)
}

pub fn apple_contents(entries: Vec<Value>) -> Value {
    json!({
        "images": entries,
        "info": { "author": "chinenshichanaka", "version": 1 }
    })
}

fn value_json(value: Value) -> Vec<u8> {
    format!("{value}\n").into_bytes()
}

pub fn macos_contents(flat: bool) -> Vec<u8> {
    let entries = crate::specs::MACOS_ASSETS
        .iter()
        .enumerate()
        .map(|(index, (_, points, scale))| {
            let logical_name = format!("icon_{points}_{scale}_{index}.png");
            let filename = if flat {
                output_path(&format!("macos/AppIcon.appiconset/{logical_name}"), true)
            } else {
                logical_name
            };
            json!({
                "filename": filename,
                "idiom": "mac",
                "scale": scale,
                "size": points
            })
        })
        .collect();
    value_json(apple_contents(entries))
}

pub fn ios_contents(flat: bool) -> Vec<u8> {
    let entries = crate::specs::IOS_APPICON
        .iter()
        .map(|icon| {
            let mut entry = serde_json::Map::new();
            let logical_name = format!("{}.png", icon.pixels);
            let filename = if flat {
                output_path(&format!("ios/AppIcon.appiconset/{logical_name}"), true)
            } else {
                logical_name
            };
            entry.insert("size".to_owned(), icon.points.into());
            entry.insert("expected-size".to_owned(), icon.pixels.to_string().into());
            entry.insert("filename".to_owned(), filename.into());
            if !flat {
                entry.insert(
                    "folder".to_owned(),
                    "Assets.xcassets/AppIcon.appiconset/".into(),
                );
            }
            entry.insert("idiom".to_owned(), icon.idiom.into());
            entry.insert("scale".to_owned(), icon.scale.into());
            if let Some(subtype) = icon.subtype {
                entry.insert("subtype".to_owned(), subtype.into());
            }
            if let Some(role) = icon.role {
                entry.insert("role".to_owned(), role.into());
            }
            Value::Object(entry)
        })
        .collect();
    value_json(apple_contents(entries))
}

pub fn android_launcher_xml() -> Vec<u8> {
    br#"<?xml version="1.0" encoding="utf-8"?>
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@mipmap/ic_launcher_background" />
    <foreground android:drawable="@mipmap/ic_launcher_foreground" />
</adaptive-icon>
"#
    .to_vec()
}

pub fn web_manifest(name: &str, short_name: &str, has_svg: bool, flat: bool) -> Vec<u8> {
    let src = |file: &str| {
        if flat {
            output_path(&format!("web/icons/{file}"), true)
        } else {
            format!("icons/{file}")
        }
    };
    let mut icons = vec![
        json!({"src": src("icon-192x192.png"), "sizes": "192x192", "type": "image/png", "purpose": "any"}),
        json!({"src": src("icon-512x512.png"), "sizes": "512x512", "type": "image/png", "purpose": "any"}),
        json!({"src": src("icon-maskable-512x512.png"), "sizes": "512x512", "type": "image/png", "purpose": "any maskable"}),
    ];
    if has_svg {
        icons.push(json!({"src": src("icon.svg"), "sizes": "any", "type": "image/svg+xml", "purpose": "any"}));
    }
    value_json(json!({
        "name": name,
        "short_name": short_name,
        "start_url": "/",
        "display": "standalone",
        "icons": icons
    }))
}

pub fn linux_index_theme(name: &str, has_svg: bool) -> Vec<u8> {
    let mut directories = crate::specs::LINUX_SIZES
        .iter()
        .map(|size| format!("{size}x{size}/apps"))
        .collect::<Vec<_>>();
    if has_svg {
        directories.push("scalable/apps".to_owned());
    }
    let directories = directories.join(",");
    let mut output = format!(
        "[Icon Theme]\nName={name}\nComment=Icons generated by chinenshichanaka\nDirectories={directories}\n\n"
    );
    for size in crate::specs::LINUX_SIZES {
        output.push_str(&format!(
            "[{size}x{size}/apps]\nSize={size}\nType=Fixed\nContext=Applications\n\n"
        ));
    }
    if has_svg {
        output.push_str(
            "[scalable/apps]\nSize=256\nMinSize=16\nMaxSize=512\nType=Scalable\nContext=Applications\n",
        );
    }
    output.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options::Platform;
    use serde_json::Value;

    #[test]
    fn serializes_manifests() {
        let apple = ios_contents(false);
        let apple: Value = serde_json::from_slice(&apple).unwrap();
        let images = apple["images"].as_array().unwrap();
        assert_eq!(images.len(), crate::specs::IOS_APPICON.len());
        assert_eq!(images[0]["size"], "60x60");
        assert_eq!(images[0]["expected-size"], "180");
        assert_eq!(images[0]["filename"], "180.png");
        assert_eq!(images[0]["folder"], "Assets.xcassets/AppIcon.appiconset/");
        assert!(images
            .iter()
            .any(|image| image["idiom"] == "watch" && image["role"] == "quickLook"));
        assert!(images
            .iter()
            .any(|image| image["idiom"] == "ios-marketing" && image["size"] == "1024x1024"));

        let apple_flat: Value = serde_json::from_slice(&ios_contents(true)).unwrap();
        let flat_images = apple_flat["images"].as_array().unwrap();
        assert_eq!(flat_images[0]["filename"], "ios-AppIcon.appiconset-180.png");
        assert!(flat_images[0].get("folder").is_none());

        let mac = macos_contents(false);
        let mac: Value = serde_json::from_slice(&mac).unwrap();
        assert_eq!(mac["images"].as_array().unwrap().len(), 10);
        assert_eq!(mac["images"][0]["filename"], "icon_16x16_1x_0.png");

        let mac_flat: Value = serde_json::from_slice(&macos_contents(true)).unwrap();
        assert_eq!(
            mac_flat["images"][0]["filename"],
            "macos-AppIcon.appiconset-icon_16x16_1x_0.png"
        );

        let web: Value =
            serde_json::from_slice(&web_manifest("Long Name", "Short", true, false)).unwrap();
        assert_eq!(web["icons"].as_array().unwrap().len(), 4);
        assert_eq!(web["icons"][0]["src"], "icons/icon-192x192.png");
        let web: Value =
            serde_json::from_slice(&web_manifest("Long Name", "Short", false, false)).unwrap();
        assert_eq!(web["icons"].as_array().unwrap().len(), 3);
        let web_flat: Value =
            serde_json::from_slice(&web_manifest("Long Name", "Short", true, true)).unwrap();
        assert_eq!(web_flat["icons"][0]["src"], "web-icons-icon-192x192.png");
        assert_eq!(web_flat["icons"][3]["src"], "web-icons-icon.svg");
    }

    #[test]
    fn serializes_platform_metadata() {
        let asset = crate::specs::PngAsset {
            platform: Platform::All,
            path: "icon.png".to_owned(),
            width: 1,
            height: 1,
            purpose: "test".to_owned(),
            opaque: false,
            adaptive_layer: false,
            safe_padding: 0,
        };
        assert_eq!(
            Artifact::from_png(&asset, None, false).destination,
            "shared icon resource"
        );
        let ms_store = crate::specs::PngAsset {
            platform: Platform::Windows,
            path: "windows/store/1080x1080.png".to_owned(),
            width: 1080,
            height: 1080,
            purpose: "Microsoft Store 1:1 box art".to_owned(),
            opaque: false,
            adaptive_layer: false,
            safe_padding: 0,
        };
        let flat_ms = Artifact::from_png(&ms_store, None, true);
        assert_eq!(flat_ms.path, "windows-store-1080x1080.png");
        assert_eq!(flat_ms.destination, "Microsoft Store listing asset");

        let mac_store = crate::specs::PngAsset {
            platform: Platform::Macos,
            path: "macos/store/1024x1024.png".to_owned(),
            width: 1024,
            height: 1024,
            purpose: "Mac App Store icon".to_owned(),
            opaque: true,
            adaptive_layer: false,
            safe_padding: 0,
        };
        let flat_mac = Artifact::from_png(&mac_store, None, true);
        assert_eq!(flat_mac.path, "macos-store-1024x1024.png");
        assert_eq!(flat_mac.destination, "Mac App Store listing asset");
        let xml = android_launcher_xml();
        assert!(String::from_utf8(xml).unwrap().contains("<adaptive-icon"));
        let with_svg = String::from_utf8(linux_index_theme("demo", true)).unwrap();
        assert!(with_svg.contains("[scalable/apps]"));
        let without_svg = String::from_utf8(linux_index_theme("demo", false)).unwrap();
        assert!(!without_svg.contains("[scalable/apps]"));
        assert_eq!(platform_name(Platform::All), "all");
        for (platform, name) in [
            (Platform::Windows, "windows"),
            (Platform::Linux, "linux"),
            (Platform::Macos, "macos"),
            (Platform::Ios, "ios"),
            (Platform::Android, "android"),
            (Platform::Web, "web"),
        ] {
            assert_eq!(platform_name(platform), name);
        }
    }

    #[test]
    fn reports_serialization_errors() {
        struct SometimesInvalid(bool);
        impl Serialize for SometimesInvalid {
            fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                if self.0 {
                    Err(serde::ser::Error::custom("invalid"))
                } else {
                    serializer.serialize_bool(true)
                }
            }
        }
        assert!(serialize_json(&SometimesInvalid(true), "test").is_err());
        assert!(serialize_json(&SometimesInvalid(false), "test").is_ok());
    }

    #[test]
    fn serializes_optional_icon_manifest_fields() {
        let base = IconManifest {
            schema_version: 1,
            generator: "test".to_owned(),
            generator_version: "1".to_owned(),
            app_name: "app".to_owned(),
            short_name: None,
            source_sha256: "hash".to_owned(),
            artifacts: Vec::new(),
        };
        assert!(!String::from_utf8(serialize_json(&base, "test").unwrap())
            .unwrap()
            .contains("short_name"));
        let mut with_short_name = base;
        with_short_name.short_name = Some("App".to_owned());
        assert!(
            String::from_utf8(serialize_json(&with_short_name, "test").unwrap())
                .unwrap()
                .contains("short_name")
        );
    }
}
