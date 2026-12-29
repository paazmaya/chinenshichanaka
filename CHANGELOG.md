# Version history for chinenshichanaka (知念志喜屋仲)

This changelog covers the version history and possible upcoming changes.
It follows the guidance from https://keepachangelog.com/en/1.0.0/.

## `v0.4.0` (2026-12-22)

- Add Microsoft Store (MSIX) tile and listing image sizes under `windows/store/`, including `1080x1080`, `2160x2160`, `1920x1080`, `3840x2160`, `720x1080`, `1440x2160`, `584x800`, `2400x1200`, `300x300`, `150x150`, `71x71`, `310x310`, and `310x150`
- Add opaque Apple Mac App Store icon and listing image sizes under `macos/store/`, including `1024x1024`, `1280x800`, `1440x900`, `1920x1280`, `2560x1600`, `2880x1800`, `3840x1646`, and `3840x2560`
- Always generate store sizes even when upscaling is required, re-rendering SVG sources at the target size
- Add `--flat` option to write one image per unique size (`{width}x{height}.png`), one `icon.svg` (for SVG input), and all manifest files directly in the output directory with updated manifest references
- Default `--fit` mode to `cover` so generated images crop to fill target dimensions
- Speed up conversion with sampled palette quantization, fast PNG encoding, direct SVG target rendering, and parallel native PNG generation

| Run                                                     |  Before |  After |      Speedup |
| ------------------------------------------------------- | ------: | -----: | -----------: |
| Release, default (`--colors 256`)                       | 18.73 s | 2.96 s |  6.3× faster |
| Release, `--no-quantize`                                |  4.97 s | 1.41 s |  3.5× faster |
| Debug + `llvm-cov` (`cargo llvm-cov nextest`, 38 tests) | 249.5 s | 24.5 s | 10.2× faster |

## `v0.3.0` (2026-12-13)

- Generate complete Windows, Linux, macOS, iOS, Android, and web icon sets
- Add multi-resolution ICO output, platform manifests, and generic `icon-manifest.json`
- Add default 256-color RGBA PNG quantization and image-fit/background/filter options
- Preserve explicit legacy `INPUT OUTPUT.ico` conversion
- Enforce 100% line, function, and region coverage for the library

## `v0.2.0` (2026-09-30)

- Improve CI security hardening
- Integrate SonarCloud for static analysis and code quality
- Move CLI tests to integration tests
- SVG conversion support
- Renovate bot configuration for automated dependency updates

## `v0.1.0` (2024-12-24)

- Initial release gets the job done
