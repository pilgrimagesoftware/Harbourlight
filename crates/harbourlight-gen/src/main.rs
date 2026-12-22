use std::error::Error;
use std::path::PathBuf;

use clap::Parser;
use harbourlight_gen::{GenOptions, generate_macos_bundle};
use url::Url;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(
    name = "harbourlight-gen",
    about = "Generate a standalone macOS .app bundle from the Harbourlight runtime shell"
)]
struct Cli {
    /// Display name for the generated app bundle.
    #[arg(long)]
    name: String,

    /// Target web app URL (http or https).
    #[arg(long)]
    url: Url,

    /// Path to the prebuilt harbourlight-shell binary.
    #[arg(long)]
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
