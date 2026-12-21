use std::path::PathBuf;

use chinenshichanaka::{
    generate, Filter, Fit, GenerationOptions, OutputFormat, Platform, RgbaColor,
};
use clap::builder::{EnumValueParser, PathBufValueParser};
use clap::{Arg, ArgAction, Command};

struct Args {
    input: PathBuf,
    output: PathBuf,
    platform: Vec<Platform>,
    format: Vec<OutputFormat>,
    name: String,
    short_name: Option<String>,
    colors: usize,
    no_quantize: bool,
    fit: Fit,
    padding: u8,
    background: RgbaColor,
    android_background: RgbaColor,
    filter: Filter,
    force: bool,
    dry_run: bool,
    flat: bool,
    manifest: Option<PathBuf>,
    verbose: bool,
    quiet: bool,
}

fn parse_colors(value: &str) -> Result<usize, String> {
    let value = value
        .parse::<usize>()
        .map_err(|_| "colors must be an integer from 2 through 256".to_owned())?;
    (2..=256)
        .contains(&value)
        .then_some(value)
        .ok_or_else(|| "colors must be from 2 through 256".to_owned())
}

fn parse_padding(value: &str) -> Result<u8, String> {
    let value = value
        .parse::<u8>()
        .map_err(|_| "padding must be an integer from 0 through 45".to_owned())?;
    (value <= 45)
        .then_some(value)
        .ok_or_else(|| "padding must be from 0 through 45".to_owned())
}

impl Args {
    fn command() -> Command {
        Command::new("chinenshichanaka")
            .version(env!("CARGO_PKG_VERSION"))
            .author(env!("CARGO_PKG_AUTHORS"))
            .about(env!("CARGO_PKG_DESCRIPTION"))
            .arg(
                Arg::new("input")
                    .help("Source PNG (or another image-rs format) or SVG image")
                    .value_parser(PathBufValueParser::new())
                    .required(true),
            )
            .arg(
                Arg::new("output")
                    .help("Output directory; an .ico path selects ICO-only output")
                    .value_parser(PathBufValueParser::new())
                    .default_value("icons"),
            )
            .arg(
                Arg::new("platform")
                    .long("platform")
                    .value_parser(EnumValueParser::<Platform>::new())
                    .action(ArgAction::Append)
                    .help("Platform to generate; repeat for several"),
            )
            .arg(
                Arg::new("format")
                    .long("format")
                    .value_parser(EnumValueParser::<OutputFormat>::new())
                    .action(ArgAction::Append)
                    .help("Format to generate; repeat for several"),
            )
            .arg(
                Arg::new("name")
                    .long("name")
                    .default_value("app")
                    .help("Stable application icon name"),
            )
            .arg(
                Arg::new("short_name")
                    .long("short-name")
                    .help("Short application name for web manifests"),
            )
            .arg(
                Arg::new("colors")
                    .long("colors")
                    .default_value("256")
                    .value_parser(parse_colors)
                    .conflicts_with("no_quantize")
                    .help("Maximum number of PNG palette entries"),
            )
            .arg(
                Arg::new("no_quantize")
                    .long("no-quantize")
                    .action(ArgAction::SetTrue)
                    .help("Preserve full color rather than reducing PNG palettes"),
            )
            .arg(
                Arg::new("fit")
                    .long("fit")
                    .value_parser(EnumValueParser::<Fit>::new())
                    .default_value("cover")
                    .help("How input is fitted to fill target dimensions"),
            )
            .arg(
                Arg::new("padding")
                    .long("padding")
                    .default_value("0")
                    .value_parser(parse_padding)
                    .help("Padding percentage applied to every side"),
            )
            .arg(
                Arg::new("background")
                    .long("background")
                    .default_value("transparent")
                    .value_parser(clap::value_parser!(RgbaColor))
                    .help("RGBA canvas background"),
            )
            .arg(
                Arg::new("android_background")
                    .long("android-background")
                    .default_value("#FFFFFF")
                    .value_parser(clap::value_parser!(RgbaColor))
                    .help("Android adaptive-icon background color"),
            )
            .arg(
                Arg::new("filter")
                    .long("filter")
                    .value_parser(EnumValueParser::<Filter>::new())
                    .default_value("lanczos3")
                    .help("Resampling filter"),
            )
            .arg(
                Arg::new("force")
                    .long("force")
                    .action(ArgAction::SetTrue)
                    .help("Replace an existing nonempty output directory"),
            )
            .arg(
                Arg::new("dry_run")
                    .long("dry-run")
                    .action(ArgAction::SetTrue)
                    .help("Validate and print the plan without writing files"),
            )
            .arg(
                Arg::new("flat")
                    .long("flat")
                    .action(ArgAction::SetTrue)
                    .help("Write one image per size ({width}x{height}.png) and all manifest files directly in the output directory"),
            )
            .arg(
                Arg::new("manifest")
                    .long("manifest")
                    .value_parser(PathBufValueParser::new())
                    .help("Also copy icon-manifest.json to this path"),
            )
            .arg(
                Arg::new("verbose")
                    .short('v')
                    .long("verbose")
                    .action(ArgAction::SetTrue)
                    .conflicts_with("quiet")
                    .help("Print every generated artifact"),
            )
            .arg(
                Arg::new("quiet")
                    .short('q')
                    .long("quiet")
                    .action(ArgAction::SetTrue)
                    .help("Suppress success output"),
            )
    }

    fn parse() -> Self {
        Self::from_matches(Self::command().get_matches())
    }

    #[cfg(test)]
    fn try_parse_from<I, T>(args: I) -> Result<Self, clap::Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<std::ffi::OsString> + Clone,
    {
        Self::command()
            .try_get_matches_from(args)
            .map(Self::from_matches)
    }

    fn from_matches(matches: clap::ArgMatches) -> Self {
        Self {
            input: matches.get_one::<PathBuf>("input").unwrap().clone(),
            output: matches.get_one::<PathBuf>("output").unwrap().clone(),
            platform: matches
                .get_many::<Platform>("platform")
                .into_iter()
                .flatten()
                .copied()
                .collect(),
            format: matches
                .get_many::<OutputFormat>("format")
                .into_iter()
                .flatten()
                .copied()
                .collect(),
            name: matches.get_one::<String>("name").unwrap().clone(),
            short_name: matches.get_one::<String>("short_name").cloned(),
            colors: *matches.get_one::<usize>("colors").unwrap(),
            no_quantize: matches.get_flag("no_quantize"),
            fit: *matches.get_one::<Fit>("fit").unwrap(),
            padding: *matches.get_one::<u8>("padding").unwrap(),
            background: *matches.get_one::<RgbaColor>("background").unwrap(),
            android_background: *matches.get_one::<RgbaColor>("android_background").unwrap(),
            filter: *matches.get_one::<Filter>("filter").unwrap(),
            force: matches.get_flag("force"),
            dry_run: matches.get_flag("dry_run"),
            flat: matches.get_flag("flat"),
            manifest: matches.get_one::<PathBuf>("manifest").cloned(),
            verbose: matches.get_flag("verbose"),
            quiet: matches.get_flag("quiet"),
        }
    }

    fn into_options(self) -> chinenshichanaka::Result<GenerationOptions> {
        let platforms = if self.platform.is_empty() {
            vec![Platform::All]
        } else {
            self.platform
        };
        let formats = if self.format.is_empty() {
            vec![OutputFormat::All]
        } else {
            self.format
        };
        Ok(GenerationOptions {
            input: self.input,
            output: self.output,
            name: self.name,
            short_name: self.short_name,
            platforms,
            formats,
            colors: (!self.no_quantize).then_some(self.colors),
            fit: self.fit,
            padding: self.padding,
            background: self.background,
            android_background: self.android_background,
            filter: self.filter,
            force: self.force,
            dry_run: self.dry_run,
            flat: self.flat,
            manifest_copy: self.manifest,
        })
    }
}

fn main() -> std::process::ExitCode {
    if run(Args::parse()) == 0 {
        std::process::ExitCode::SUCCESS
    } else {
        std::process::ExitCode::FAILURE
    }
}

fn run(args: Args) -> i32 {
    let verbose = args.verbose;
    let quiet = args.quiet;
    let dry_run = args.dry_run;
    match args.into_options().and_then(|options| {
        if options
            .output
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("ico"))
        {
            chinenshichanaka::generate_legacy_ico(&options)?;
            Ok(None)
        } else {
            generate(&options).map(Some)
        }
    }) {
        Ok(Some(report)) => {
            if !quiet {
                println!(
                    "{} {} artifact(s) in '{}'",
                    if dry_run {
                        "Would generate"
                    } else {
                        "Generated"
                    },
                    report.artifacts.len(),
                    report.output.display()
                );
                if verbose {
                    for artifact in report.artifacts {
                        println!("  {} ({})", artifact.path, artifact.format);
                    }
                }
            }
            0
        }
        Ok(None) => match quiet {
            true => 0,
            false => {
                println!("Generated multi-resolution ICO");
                0
            }
        },
        Err(error) => {
            eprintln!("error: {error}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_numeric_options() {
        assert_eq!(parse_colors("256"), Ok(256));
        assert!(parse_colors("1").is_err());
        assert!(parse_colors("257").is_err());
        assert!(parse_colors("no").is_err());
        assert_eq!(parse_padding("45"), Ok(45));
        assert!(parse_padding("46").is_err());
        assert!(parse_padding("no").is_err());
    }

    #[test]
    fn builds_default_and_explicit_options() {
        let defaults = Args::try_parse_from(["tool", "input.png"])
            .unwrap()
            .into_options()
            .unwrap();
        assert_eq!(defaults.platforms, vec![Platform::All]);
        assert_eq!(defaults.formats, vec![OutputFormat::All]);
        assert_eq!(defaults.output, PathBuf::from("icons"));
        assert_eq!(defaults.colors, Some(256));
        assert_eq!(defaults.fit, Fit::Cover);
        assert!(!defaults.flat);

        let explicit = Args::try_parse_from([
            "tool",
            "input.svg",
            "out",
            "--platform",
            "linux",
            "--format",
            "svg",
            "--no-quantize",
            "--flat",
            "--quiet",
        ])
        .unwrap()
        .into_options()
        .unwrap();
        assert_eq!(explicit.platforms, vec![Platform::Linux]);
        assert_eq!(explicit.formats, vec![OutputFormat::Svg]);
        assert_eq!(explicit.colors, None);
        assert!(explicit.flat);
    }

    #[test]
    fn runs_success_and_failure_branches() {
        let temp = tempfile::tempdir().unwrap();
        let input = temp.path().join("input.png");
        image::DynamicImage::new_rgba8(1, 1).save(&input).unwrap();
        assert_eq!(
            run(Args::try_parse_from(["tool", input.to_str().unwrap(), "--dry-run"]).unwrap()),
            0
        );
        let output = temp.path().join("legacy.ico");
        assert_eq!(
            run(Args::try_parse_from([
                "tool",
                input.to_str().unwrap(),
                output.to_str().unwrap(),
                "--quiet"
            ])
            .unwrap()),
            0
        );
        assert_eq!(
            run(Args::try_parse_from([
                "tool",
                input.to_str().unwrap(),
                temp.path().join("legacy-visible.ico").to_str().unwrap()
            ])
            .unwrap()),
            0
        );
        assert_eq!(
            run(
                Args::try_parse_from(["tool", temp.path().join("missing").to_str().unwrap()])
                    .unwrap()
            ),
            1
        );
        assert_eq!(
            run(Args::try_parse_from([
                "tool",
                temp.path().join("missing").to_str().unwrap(),
                temp.path().join("missing.ico").to_str().unwrap()
            ])
            .unwrap()),
            1
        );
    }
}
