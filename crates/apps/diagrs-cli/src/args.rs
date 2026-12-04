use std::{num::NonZeroUsize, path::PathBuf};

use clap::{Args, Parser, Subcommand, ValueEnum};
use diagrs::{
    inspection::{InspectionVersion, InspectionView},
    plantuml,
};

#[derive(Parser)]
#[command(
    version,
    about,
    after_help = "Compatibility modes: diagrs plantuml [ARGS] and diagrs mmdc [ARGS]"
)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Fail if any diagram block is incomplete or invalid.
    Check(Input),
    /// Return portable JSON for syntax or semantic facts, including recoverable results.
    Inspect {
        #[arg(long, value_enum)]
        view: View,
        /// Select the portable inspection schema version.
        #[arg(long, value_enum, default_value = "1")]
        schema_version: SchemaVersion,
        #[command(flatten)]
        input: Input,
    },
    /// Render one complete diagram block.
    Render {
        /// One-based block number. Required for a multi-block document.
        #[arg(long)]
        block: Option<NonZeroUsize>,
        #[arg(long, value_enum)]
        format: Format,
        /// Override the selected family's layout engine for this call.
        #[arg(long, visible_alias = "engine", value_name = "ENGINE")]
        layout: Option<String>,
        /// Write to this file instead of stdout. Use '-' for stdout.
        #[arg(short, long, value_name = "FILE")]
        output: Option<PathBuf>,
        #[command(flatten)]
        input: Input,
    },
    /// List this executable's configured notations, families, layouts and exporters as JSON.
    Capabilities,
}

#[derive(Args)]
pub(crate) struct Input {
    #[arg(long, value_enum)]
    pub(crate) notation: Notation,
    /// UTF-8 input file or '-' for stdin.
    #[arg(value_name = "FILE")]
    pub(crate) path: PathBuf,
    #[command(flatten)]
    pub(crate) grants: Grants,
}

#[derive(Args, Default)]
pub(crate) struct Grants {
    /// Permit relative includes under this directory. Repeat for additional roots.
    #[arg(long, value_name = "DIR")]
    pub(crate) allow_local: Vec<PathBuf>,
    /// Permit includes from the embedded standard library subset.
    #[arg(long)]
    pub(crate) allow_bundled_libraries: bool,
    /// Grant permission for HTTP(S) includes and themes.
    #[arg(long)]
    pub(crate) allow_urls: bool,
    /// Permit a specific URL origin. Repeat for additional origins.
    #[arg(long, value_name = "ORIGIN", requires = "allow_urls")]
    pub(crate) allow_url_origin: Vec<String>,
    /// Permit macro definitions and procedure calls.
    #[arg(long)]
    pub(crate) allow_macros_and_procedures: bool,
    /// Permit functions and expressions.
    #[arg(long)]
    pub(crate) allow_functions_and_expressions: bool,
    /// Permit conditional evaluation.
    #[arg(long)]
    pub(crate) allow_conditionals: bool,
    /// Permit bounded loops.
    #[arg(long)]
    pub(crate) allow_loops: bool,
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Notation {
    #[value(name = "plantuml")]
    PlantUml,
}

impl Notation {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::PlantUml => plantuml::NOTATION,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum View {
    Ast,
    Model,
}

impl From<View> for InspectionView {
    fn from(view: View) -> Self {
        match view {
            View::Ast => Self::Ast,
            View::Model => Self::Model,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum SchemaVersion {
    #[value(name = "1")]
    V1,
    #[value(name = "2")]
    V2,
}

impl From<SchemaVersion> for InspectionVersion {
    fn from(version: SchemaVersion) -> Self {
        match version {
            SchemaVersion::V1 => Self::V1,
            SchemaVersion::V2 => Self::V2,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum Format {
    Svg,
    Png,
}

impl Format {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
        }
    }
}
