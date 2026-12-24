use std::error::Error;
use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use harbourlight_config::Theme;
use harbourlight_gen::{GenOptions, TargetPlatform, generate_app};
use url::Url;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum ThemeArg {
    System,
    Light,
    Dark,
}

impl From<ThemeArg> for Theme {
    fn from(value: ThemeArg) -> Self {
        match value {
            ThemeArg::System => Self::System,
            ThemeArg::Light => Self::Light,
            ThemeArg::Dark => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum TargetArg {
    Macos,
    Linux,
    Windows,
}

impl From<TargetArg> for TargetPlatform {
    fn from(value: TargetArg) -> Self {
        match value {
            TargetArg::Macos => Self::Macos,
            TargetArg::Linux => Self::Linux,
            TargetArg::Windows => Self::Windows,
        }
    }
}

#[derive(Debug, Parser)]
#[command(
          name = "harbourlight-gen",
          version,
          arg_required_else_help = true,
          about = "Generate a standalone Harbourlight app for macOS, Linux, or Windows",
          long_about = "Generate a standalone Harbourlight app with isolated storage and native \
content blocking from a prebuilt `harbourlight-shell` binary.\n\n\
Build the shell first with `cargo build --release -p harbourlight-shell`, then \
pass its path via --shell along with --name and --url.",
          after_help = "\
Examples:
  harbourlight-gen \\
    --name \"Mail\" \\
    --url https://mail.example.com/ \\
    --shell ./target/release/harbourlight-shell \\
    --out ~/Applications

  harbourlight-gen \\
    --name \"Notes\" \\
    --url https://notes.example.com/ \\
    --shell ./target/release/harbourlight-shell \\
    --icon ./notes.png \\
    --blocklists ./my-lists \\
    --overwrite"
)]
struct Cli {
    /// Display name for the generated app bundle (used for `<Name>.app`).
    #[arg(long, help_heading = "Required")]
    name: String,

    /// Target web app URL (`http` or `https`).
    #[arg(long, help_heading = "Required")]
    url: Url,

    /// Path to the prebuilt `harbourlight-shell` binary.
    #[arg(long, help_heading = "Required")]
    shell: PathBuf,

    /// Target platform layout (defaults to current host OS).
    #[arg(long, value_enum)]
    target: Option<TargetArg>,

    /// Directory where the generated app will be created.
    #[arg(long, default_value = ".")]
    out: PathBuf,

    /// Optional icon file (.icns/.png on macOS, .png/.svg on Linux, .ico on
    /// Windows).
    #[arg(long)]
    icon: Option<PathBuf>,

    /// Optional directory of `.txt` filter lists to bundle with the app.
    #[arg(long)]
    blocklists: Option<PathBuf>,

    /// Reverse-DNS app/bundle identifier (derived from --name when omitted).
    #[arg(long)]
    bundle_id: Option<String>,

    /// Explicit profile UUID (random v4 generated when omitted).
    #[arg(long)]
    profile_id: Option<Uuid>,

    /// Preferred colour scheme for the app window.
    #[arg(long, value_enum, default_value_t = ThemeArg::System)]
    theme: ThemeArg,

    /// Skip ad-hoc codesigning (macOS only).
    #[arg(long)]
    no_sign: bool,

    /// Replace an existing app bundle or folder at the destination path.
    #[arg(long)]
    overwrite: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let target = cli.target
                    .map(Into::into)
                    .unwrap_or_else(TargetPlatform::host);
    let opts = GenOptions { name:       cli.name,
                            url:        cli.url,
                            shell_bin:  cli.shell,
                            output_dir: cli.out,
                            icon:       cli.icon,
                            blocklists: cli.blocklists,
                            bundle_id:  cli.bundle_id,
                            profile_id: cli.profile_id,
                            theme:      cli.theme.into(),
                            sign:       !cli.no_sign,
                            overwrite:  cli.overwrite, };
    let app_path = generate_app(&opts, target)?;
    println!("{}", app_path.display());
    Ok(())
}
