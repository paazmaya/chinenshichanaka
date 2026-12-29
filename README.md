# chinenshichanaka (知念志喜屋仲)

> Generate application icon sets for Windows, Linux, macOS, iOS, Android, and web/PWA applications.

Quality checks:

- [![Rust CI](https://github.com/paazmaya/chinenshichanaka/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/paazmaya/chinenshichanaka/actions/workflows/rust-ci.yml) Tests and builds installers with [GitHub Actions](https://github.com/features/actions).
- [![codecov](https://codecov.io/gh/paazmaya/chinenshichanaka/graph/badge.svg?token=MCCGGycixe)](https://codecov.io/gh/paazmaya/chinenshichanaka) Unit-test coverage reported by [Codecov](https://about.codecov.io/).
- [![Codacy Badge](https://app.codacy.com/project/badge/Grade/4175020c06ba4f2097a9b40a77de0003)](https://app.codacy.com/gh/paazmaya/chinenshichanaka/dashboard?utm_source=gh&utm_medium=referral&utm_content=&utm_campaign=Badge_grade) Code-quality measurement with [Codacy](https://www.codacy.com/).
- [![Code Smells](https://sonarcloud.io/api/project_badges/measure?project=paazmaya_chinenshichanaka&metric=code_smells)](https://sonarcloud.io/summary/new_code?id=paazmaya_chinenshichanaka) Static analysis with [SonarQube Cloud](https://www.sonarsource.com/products/sonarqube/cloud/).

![Okapi smiling](./icon-128x128.png)

`chinenshichanaka` resizes one PNG or SVG source into platform-ready PNG files, a multi-resolution Windows ICO, and native metadata files. PNG output is reduced to at most 256 RGBA colors by default while preserving alpha. An SVG is included only when the input itself is SVG; raster input is never mislabeled as vector artwork.

## Background for the project name

The name of the project (chinenshichanaka, 知念志喜屋仲) is for honoring the legacy of a certain master from the Ryukyu
archipelago, Japan, who contributed to the martial arts that we today know as **karate** and **ryukyu kobujutsu**.

[Read more about why these martial arts are important to the creator of this tool at `karatejukka.fi`.](https://karatejukka.fi)

## Installation

### Via npm (WebAssembly / WASI)

Requires [Node.js](https://nodejs.org) version 20 or newer:

```sh
npm install -g chinenshichanaka
```

Or run it directly:

```sh
npx chinenshichanaka artwork.svg ./icons --name my-app
```

### Cargo

```sh
cargo install chinenshichanaka
```

## Quick start

Generate the complete cross-platform set:

```sh
chinenshichanaka artwork.svg ./icons --name my-app
```

Select platforms and formats:

```sh
chinenshichanaka artwork.png ./icons \
  --platform windows --platform linux --platform web \
  --format png --format ico \
  --name my-app
```

The original single-file form remains supported and creates a multi-resolution ICO:

```sh
chinenshichanaka artwork.png favicon.ico
```

The generated ICO can be inspected with [GraphicsMagick](https://www.graphicsmagick.org/):

```sh
gm identify favicon.ico
```

For PNG output, a manifest inspector such as [jq](https://jqlang.org/) can validate and query the generic manifest:

```sh
jq . icons/icon-manifest.json
```

## Generated output

A complete run produces:

```text
icons/
├── icon-manifest.json
├── icon.svg                         # SVG input only
├── windows/
│   ├── app.ico
│   ├── png/.../*.png
│   └── store/{width}x{height}.png
├── linux/hicolor/
│   ├── index.theme
│   ├── scalable/apps/my-app.svg    # SVG input only
│   └── {size}x{size}/apps/my-app.png
├── macos/
│   ├── AppIcon.appiconset/
│   │   ├── Contents.json
│   │   └── *.png
│   └── store/{width}x{height}.png
├── ios/AppIcon.appiconset/
│   ├── Contents.json
│   └── {size}.png                 # one file per unique pixel size
├── android/
│   ├── play-store-512.png
│   ├── mipmap-anydpi-v26/
│   │   ├── ic_launcher.xml
│   │   └── ic_launcher_round.xml
│   └── mipmap-{density}/
│       ├── ic_launcher.png
│       ├── ic_launcher_round.png
│       ├── ic_launcher_foreground.png
│       └── ic_launcher_background.png
└── web/
    ├── manifest.webmanifest
    └── icons/*.png
```

`icon-manifest.json` has `schema_version: 1` and records the app name, generator version, source SHA-256, and every generated image/metadata artifact. Artifact records include their relative path, platform, format, dimensions, purpose, palette size, and destination hint. Native files are ready to copy into their corresponding app, package, or web project directories.

## Icon sizes

### Windows

`windows/app.ico` contains one PNG-encoded frame for every size below:

| ICO pixels | ICO pixels | ICO pixels | ICO pixels |
| ---------: | ---------: | ---------: | ---------: |
|         16 |         20 |         24 |         30 |
|         32 |         36 |         40 |         48 |
|         60 |         64 |         72 |         80 |
|         96 |        256 |            |            |

Microsoft recommends the system receiving an exact match when possible, and identifies 16, 24, 32, 48, and 256 as the minimum Win32 set. The same dimensions are also emitted as individually named PNG packaging assets under `windows/png`.

In addition, Microsoft Store / MSIX tile and listing images are always emitted under `windows/store/{width}x{height}.png`, even when the source image is smaller and must be upscaled:

| Size (px) | Aspect | Purpose                            |
| --------: | ------ | ---------------------------------- |
|     71×71 | 1:1    | Small tile (`Square71x71Logo`)     |
|   150×150 | 1:1    | Medium tile (`Square150x150Logo`)  |
|   300×300 | 1:1    | Store app tile icon                |
|   310×310 | 1:1    | Large tile (`Square310x310Logo`)   |
|   310×150 | ~2:1   | Wide tile (`Wide310x150Logo`)      |
|   584×800 | ~3:4   | Xbox branded key art               |
|  720×1080 | 2:3    | Poster art                         |
| 1080×1080 | 1:1    | Box art                            |
| 1440×2160 | 2:3    | Poster art (2×)                    |
| 1920×1080 | 16:9   | Super hero art / trailer thumbnail |
| 2160×2160 | 1:1    | Box art (2×)                       |
| 2400×1200 | 2:1    | Holographic image                  |
| 3840×2160 | 16:9   | Super hero art (4K)                |

Official sources:

- [Microsoft app icon construction and scaling](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction)
- [Windows icon guidelines](https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-icons)
- [Windows application manifest visual elements](https://learn.microsoft.com/en-us/uwp/schemas/appxpackage/uapmanifestschema/element-uap-visualelements)
- [Microsoft Store MSIX screenshots and images](https://learn.microsoft.com/en-gb/windows/apps/publish/publish-your-app/msix/screenshots-and-images?pivots=store-installer-msix)

### Linux / Ubuntu (Freedesktop)

The generator writes a hicolor theme using these PNG pixel sizes:

|  16 |  22 |  24 |  32 |  48 |  64 |  96 | 128 | 256 | 512 |
| --: | --: | --: | --: | --: | --: | --: | --: | --: | --: |

The Freedesktop Icon Theme specification formally requires at least one 48×48 PNG in the hicolor theme; the wider list is a compatibility superset for common desktops and launchers. SVG input is copied to `hicolor/scalable/apps`. `index.theme` declares nominal sizes and directory types.

Official sources:

- [Freedesktop Icon Theme Specification](https://specifications.freedesktop.org/icon-theme/latest/)
- [Freedesktop Desktop Entry Specification](https://specifications.freedesktop.org/desktop-entry-spec/latest/)

### macOS

| Point size | 1× pixels | 2× pixels |
| ---------: | --------: | --------: |
|         16 |        16 |        32 |
|         32 |        32 |        64 |
|        128 |       128 |       256 |
|        256 |       256 |       512 |
|        512 |       512 |      1024 |

All ten PNG files and a matching `Contents.json` are generated. The artwork remains square and unmasked; macOS applies its shape and effects. The Dock uses the application icon and has no separate asset.

In addition, opaque (no alpha channel) Mac App Store / App Store Connect assets are always emitted under `macos/store/{width}x{height}.png`, even when upscaling is required:

| Size (px) | Aspect | Purpose                        |
| --------: | ------ | ------------------------------ |
| 1024×1024 | 1:1    | Mac App Store icon             |
|  1280×800 | 16:10  | Screenshot canvas (minimum)    |
|  1440×900 | 16:10  | Screenshot canvas              |
| 1920×1280 | 3:2    | Search results asset (minimum) |
| 2560×1600 | 16:10  | Screenshot canvas (Retina)     |
| 2880×1800 | 16:10  | Screenshot canvas (Retina max) |
| 3840×1646 | 21:9   | Product page header            |
| 3840×2560 | 3:2    | Search results asset (maximum) |

> **Note:** Apple requires actual Mac App Store screenshots to show your app UI; the generated 16:10 images serve as sized opaque canvases/templates.

Official sources:

- [Apple app icon Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/app-icons)
- [Configuring an app icon in Xcode](https://developer.apple.com/documentation/xcode/configuring-your-app-icon)
- [Apple Design Resources](https://developer.apple.com/design/resources/)

### iOS / iPadOS / watchOS

The generator emits one PNG per unique pixel size plus a complete `Contents.json` covering every idiom used by a classic Xcode app icon set:

- **iPhone**: 20, 29, 40, 57, and 60 pt at 1x/2x/3x
- **iPad**: 20, 29, 40, 50, 72, and 76 pt at 1x/2x, plus 83.5 pt at 2x
- **Apple Watch**: `appLauncher`, `quickLook`, `notificationCenter`, and `companionSettings` roles across 38–49 mm case sizes
- **Marketing**: opaque 1024×1024 icons for the App Store and Apple Watch

Filenames follow the `{pixels}.png` convention (for example `180.png`, `167.png`, `1024.png`), and several `Contents.json` entries intentionally share a file when they resolve to the same pixel size. The 1024×1024 marketing icons are forced opaque; other sizes keep alpha so iOS can apply its mask. Dark and tinted variants are not fabricated automatically from source artwork.

Official sources:

- [Apple app icon Human Interface Guidelines](https://developer.apple.com/design/human-interface-guidelines/app-icons)
- [Configuring an app icon in Xcode](https://developer.apple.com/documentation/xcode/configuring-your-app-icon)

### Android

Legacy launcher resources use the standard 3:4:6:8:12:16 density ratio:

| Density | 48 dp launcher | Adaptive layer (108 dp) |
| ------- | -------------: | ----------------------: |
| ldpi    |          36 px |                       — |
| mdpi    |          48 px |                  108 px |
| hdpi    |          72 px |                  162 px |
| xhdpi   |          96 px |                  216 px |
| xxhdpi  |         144 px |                  324 px |
| xxxhdpi |         192 px |                  432 px |

Adaptive foregrounds receive at least 20% padding so their important artwork stays inside the documented 66×66 dp safe region. `mipmap-anydpi-v26` XML files reference generated foreground and background layers. A separate 512×512 opaque PNG is generated for Google Play.

Official sources:

- [Android adaptive icon design](https://developer.android.com/develop/ui/compose/system/icon_design_adaptive)
- [Android screen densities](https://developer.android.com/training/multiscreen/screendensities)
- [Google Play icon specifications](https://developer.android.com/distribute/google-play/resources/icon-design-specifications)

### Web / PWA

The generated Chromium-compatible set contains:

| File                        |    Size | Purpose                           |
| --------------------------- | ------: | --------------------------------- |
| `icon-192x192.png`          | 192×192 | `any`                             |
| `icon-512x512.png`          | 512×512 | `any`                             |
| `icon-maskable-512x512.png` | 512×512 | `any maskable`, with safe padding |
| `icon.svg`                  |   `any` | SVG input only                    |

These entries are referenced by `manifest.webmanifest`. Chromium requires at least 192×192 and 512×512 icons.

Official references:

- [Web app manifest setup](https://web.dev/articles/add-manifest)
- [MDN web app manifest icons](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps/Manifest/Reference/icons)
- [Maskable icon guidance](https://web.dev/articles/maskable-icon)

## CLI options

```text
chinenshichanaka <INPUT> [OUTPUT]
```

`OUTPUT` defaults to `icons`. If its suffix is `.ico`, it retains the backward-compatible behavior and generates only `OUTPUT` as a multi-resolution ICO.

| Option                         | Description                                                                                                      |
| ------------------------------ | ---------------------------------------------------------------------------------------------------------------- |
| `--platform <PLATFORM>`        | `windows`, `linux`, `macos`, `ios`, `android`, `web`, or `all`; repeat to select several; defaults to all        |
| `--format <FORMAT>`            | `png`, `svg`, `ico`, or `all`; repeat to select several; defaults to all                                         |
| `--name <NAME>`                | Stable icon/application name used for filenames and manifests; default `app`                                     |
| `--short-name <NAME>`          | Optional short name for the web manifest                                                                         |
| `--colors <2..=256>`           | Maximum RGBA palette size for PNG and ICO generation; default 256                                                |
| `--no-quantize`                | Preserve full PNG color; conflicts with `--colors`                                                               |
| `--fit <MODE>`                 | `cover`, `contain`, or `stretch`; default `cover`                                                                |
| `--padding <0..=45>`           | Percentage of padding on each side; default 0                                                                    |
| `--background <COLOR>`         | `transparent`, `#RRGGBB`, or `#RRGGBBAA`; default transparent                                                    |
| `--android-background <COLOR>` | Android adaptive background color; default `#FFFFFF`                                                             |
| `--filter <FILTER>`            | `lanczos3`, `triangle`, `catmull-rom`, or `nearest`; default `lanczos3`                                          |
| `--force`                      | Replace an existing nonempty output directory; otherwise the command fails safely                                |
| `--dry-run`                    | Validate and report the planned artifacts without writing                                                        |
| `--flat`                       | Write one image per unique size (`{width}x{height}.png`) and all manifest files directly in the output directory |
| `--manifest <PATH>`            | Copy the generic manifest to an additional path                                                                  |
| `-v`, `--verbose`              | Print every planned/generated artifact                                                                           |
| `-q`, `--quiet`                | Suppress success output                                                                                          |
| `-h`, `--help`                 | Show generated CLI help                                                                                          |
| `-V`, `--version`              | Show the version                                                                                                 |

## Image behavior

- PNG palette reduction preserves alpha and enforces at most 256 RGBA colors by default.
- iOS marketing, Mac App Store, Google Play, and generated Android background layers are made opaque as their platforms require.
- Adaptive Android and maskable web assets force at least 20% safe padding; a larger requested padding is retained.
- Store image sizes are always emitted even when the source image is smaller and must be upscaled.
- SVG source is rendered directly at the required target sizes for raster assets, including upscaled store dimensions.
- `--flat` places one PNG per unique `{width}x{height}` size (`{width}x{height}.png`), one `icon.svg` (for SVG input), `windows-app.ico`, and all manifest files directly in the output folder. When multiple specs share a size, non-background, unpadded, opaque variants take precedence so shared store sizes remain valid. Manifest references inside `Contents.json`, `manifest.webmanifest`, and `icon-manifest.json` are updated accordingly.
- `--fit cover` (default) crops the source to fully fill the target dimensions, `contain` letterboxes on the selected background, and `stretch` distorts to the target dimensions.
- A nonempty output directory is never replaced unless `--force` is provided.

Input format support follows the enabled [`image-rs` codecs](https://github.com/image-rs/image?tab=readme-ov-file#supported-image-formats). SVG input is rendered with [resvg](https://github.com/linebender/resvg).

The image pipeline is built with [`image`](https://crates.io/crates/image), [`resvg`](https://crates.io/crates/resvg), and [`color_quant`](https://crates.io/crates/color_quant). The CLI is implemented with [`clap`](https://crates.io/crates/clap), and coverage is measured with [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov).

## Version history

[Changes happening across different versions and upcoming changes are tracked in the `CHANGELOG.md` file.](CHANGELOG.md)

## License

[Licensed under the MIT license.](./LICENSE)
