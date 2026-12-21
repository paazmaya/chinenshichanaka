use std::path::PathBuf;

use clap::ValueEnum;

use crate::error::{GenerationError, Result};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, ValueEnum)]
pub enum Platform {
    All,
    Windows,
    Linux,
    Macos,
    Ios,
    Android,
    Web,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, ValueEnum)]
pub enum OutputFormat {
    All,
    Png,
    Svg,
    Ico,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Fit {
    #[default]
    Contain,
    Cover,
    Stretch,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Filter {
    #[default]
    Lanczos3,
    Triangle,
    CatmullRom,
    Nearest,
}

impl Filter {
    pub fn image_filter(self) -> image::imageops::FilterType {
        match self {
            Self::Lanczos3 => image::imageops::FilterType::Lanczos3,
            Self::Triangle => image::imageops::FilterType::Triangle,
            Self::CatmullRom => image::imageops::FilterType::CatmullRom,
            Self::Nearest => image::imageops::FilterType::Nearest,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RgbaColor(pub [u8; 4]);

impl RgbaColor {
    pub fn transparent() -> Self {
        Self([0, 0, 0, 0])
    }

    pub fn white() -> Self {
        Self([255, 255, 255, 255])
    }

    pub fn parse(value: &str) -> Result<Self> {
        if value.eq_ignore_ascii_case("transparent") {
            return Ok(Self::transparent());
        }
        let hex = value.strip_prefix('#').unwrap_or(value);
        let (required_len, default_alpha) = if hex.len() == 6 {
            (6, Some(255))
        } else if hex.len() == 8 {
            (8, None)
        } else {
            return Err(GenerationError::InvalidOption(format!(
                "invalid color '{value}'; expected transparent, #RRGGBB, or #RRGGBBAA"
            )));
        };
        if hex.len() != required_len || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(GenerationError::InvalidOption(format!(
                "invalid color '{value}'"
            )));
        }
        let pair = |start: usize| u8::from_str_radix(&hex[start..start + 2], 16).unwrap();
        Ok(Self([
            pair(0),
            pair(2),
            pair(4),
            default_alpha.unwrap_or_else(|| pair(6)),
        ]))
    }
}

impl std::str::FromStr for RgbaColor {
    type Err = GenerationError;

    fn from_str(value: &str) -> Result<Self> {
        Self::parse(value)
    }
}

#[derive(Clone, Debug)]
pub struct GenerationOptions {
    pub input: PathBuf,
    pub output: PathBuf,
    pub name: String,
    pub short_name: Option<String>,
    pub platforms: Vec<Platform>,
    pub formats: Vec<OutputFormat>,
    pub colors: Option<usize>,
    pub fit: Fit,
    pub padding: u8,
    pub background: RgbaColor,
    pub android_background: RgbaColor,
    pub filter: Filter,
    pub force: bool,
    pub dry_run: bool,
    pub flat: bool,
    pub manifest_copy: Option<PathBuf>,
}

impl GenerationOptions {
    pub fn validate(&self) -> Result<()> {
        if self.name.is_empty()
            || !self
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
            || self.name == "."
            || self.name == ".."
        {
            return Err(GenerationError::InvalidOption(
                "name must contain only ASCII letters, digits, '.', '-', or '_'".to_owned(),
            ));
        }
        if self.padding > 45 {
            return Err(GenerationError::InvalidOption(
                "padding must be between 0 and 45 percent".to_owned(),
            ));
        }
        if self
            .colors
            .is_some_and(|colors| !(2..=256).contains(&colors))
        {
            return Err(GenerationError::InvalidOption(
                "colors must be between 2 and 256; use --no-quantize to disable quantization"
                    .to_owned(),
            ));
        }
        if self.platforms.is_empty() {
            return Err(GenerationError::InvalidOption(
                "at least one platform must be selected".to_owned(),
            ));
        }
        if self.formats.is_empty() {
            return Err(GenerationError::InvalidOption(
                "at least one format must be selected".to_owned(),
            ));
        }
        let formats = crate::specs::selected_formats(&self.formats);
        let platforms = crate::specs::selected_platforms(&self.platforms);
        if !platforms.iter().any(|platform| {
            formats
                .iter()
                .any(|format| crate::specs::supports_format(*platform, *format))
        }) {
            return Err(GenerationError::InvalidOption(
                "the selected formats are not available for any selected platform".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> GenerationOptions {
        GenerationOptions {
            input: PathBuf::from("input.png"),
            output: PathBuf::from("icons"),
            name: "app".to_owned(),
            short_name: None,
            platforms: vec![Platform::Windows],
            formats: vec![OutputFormat::Ico],
            colors: Some(256),
            fit: Fit::Contain,
            padding: 0,
            background: RgbaColor::transparent(),
            android_background: RgbaColor::white(),
            filter: Filter::Lanczos3,
            force: false,
            dry_run: false,
            flat: false,
            manifest_copy: None,
        }
    }

    #[test]
    fn parses_colors() {
        assert_eq!(
            RgbaColor::parse("transparent").unwrap(),
            RgbaColor::transparent()
        );
        assert_eq!(RgbaColor::parse("#0102ff").unwrap().0, [1, 2, 255, 255]);
        assert_eq!(RgbaColor::parse("0102ff80").unwrap().0, [1, 2, 255, 128]);
        assert!(RgbaColor::parse("#123").is_err());
        assert!(RgbaColor::parse("#zzzzzz").is_err());
        assert!("ff0000".parse::<RgbaColor>().is_ok());
    }

    #[test]
    fn maps_filters() {
        assert_eq!(
            Filter::Lanczos3.image_filter(),
            image::imageops::FilterType::Lanczos3
        );
        assert_eq!(
            Filter::Triangle.image_filter(),
            image::imageops::FilterType::Triangle
        );
        assert_eq!(
            Filter::CatmullRom.image_filter(),
            image::imageops::FilterType::CatmullRom
        );
        assert_eq!(
            Filter::Nearest.image_filter(),
            image::imageops::FilterType::Nearest
        );
    }

    #[test]
    fn validates_options() {
        assert!(options().validate().is_ok());

        let mut invalid = options();
        invalid.name.clear();
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.name = "../app".to_owned();
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.name = ".".to_owned();
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.padding = 46;
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.colors = Some(1);
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.platforms.clear();
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.formats.clear();
        assert!(invalid.validate().is_err());
        invalid = options();
        invalid.platforms = vec![Platform::Windows];
        invalid.formats = vec![OutputFormat::Svg];
        assert!(invalid.validate().is_err());
    }
}
