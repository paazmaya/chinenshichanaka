use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GenerationError {
    #[error("failed to read '{path}': {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to write '{path}': {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to decode image '{path}': {source}")]
    Decode {
        path: PathBuf,
        #[source]
        source: image::ImageError,
    },
    #[error("failed to parse SVG '{path}': {message}")]
    Svg { path: PathBuf, message: String },
    #[error("failed to encode {format} image: {source}")]
    Encode {
        format: &'static str,
        #[source]
        source: image::ImageError,
    },
    #[error("failed to serialize {format}: {source}")]
    Serialize {
        format: &'static str,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid option: {0}")]
    InvalidOption(String),
    #[error("output directory '{0}' already exists and is not empty (use --force to replace it)")]
    OutputExists(PathBuf),
    #[error("source image has zero width or height")]
    EmptyImage,
}

pub type Result<T> = std::result::Result<T, GenerationError>;
