use std::error::Error;
use std::path::PathBuf;

use clap::Parser;
use harbourlight_gen::{GenOptions, generate_macos_bundle};
use url::Url;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(
    name = "harbourlight-gen",
    version,
    arg_required_else_help = true,
    about = "Generate a standalone macOS .app bundle from the Harbourlight runtime shell",
    long_about = "Generate a standalone macOS .app bundle with isolated storage and native \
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

    /// Directory where `<Name>.app` will be created.
    #[arg(long, default_value = ".")]
    out: PathBuf,

    /// Optional icon file (.icns or .png; PNG conversion requires macOS).
    #[arg(long)]
    icon: Option<PathBuf>,

    /// Optional directory of `.txt` filter lists to bundle in Contents/Resources/blocklists/.
    #[arg(long)]
    blocklists: Option<PathBuf>,

    /// Reverse-DNS CFBundleIdentifier (derived from --name when omitted).
    #[arg(long)]
    bundle_id: Option<String>,

    /// Explicit profile UUID (random v4 generated when omitted).
    #[arg(long)]
    profile_id: Option<Uuid>,

    /// Skip ad-hoc codesigning.
    #[arg(long)]
    no_sign: bool,

    /// Replace an existing `.app` bundle at the destination path.
    #[arg(long)]
    overwrite: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let opts = GenOptions {
        name: cli.name,
        url: cli.url,
        shell_bin: cli.shell,
        output_dir: cli.out,
        icon: cli.icon,
        blocklists: cli.blocklists,
        bundle_id: cli.bundle_id,
        profile_id: cli.profile_id,
        sign: !cli.no_sign,
        overwrite: cli.overwrite,
    };
    let app_path = generate_macos_bundle(&opts)?;
    println!("{}", app_path.display());
    Ok(())
}
