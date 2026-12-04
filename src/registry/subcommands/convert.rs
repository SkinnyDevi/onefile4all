use std::path::PathBuf;

use clap::Parser;

use crate::{commands::convert_command::ConvertOptions, registry::subcommands::OffaClapCommand};

#[derive(Parser, Clone, Debug)]
pub struct ClapConvertOptions {
    /// Input file path
    #[clap(short, long)]
    pub input: PathBuf,
    /// Output file path
    #[clap(short, long)]
    pub output: PathBuf,
    /// Compression quality (0-100) for applicable formats
    #[clap(long, default_value = "85")]
    pub quality: u8,
    /// Preserve any metadata existing in file (EXIF, iTXt, ICC profiles, ...)
    #[clap(long, default_value = "false")]
    pub metadata: bool,
    /// Copy the eXIf data into the new format (if supported)
    #[clap(long, default_value = "false")]
    pub exif: bool,
    /// Move eXIf data to zTXt chunk (old 2017 PNG format)
    #[clap(long, default_value = "false")]
    pub exif_to_ztxt: bool,
}

impl OffaClapCommand for ClapConvertOptions {
    fn as_cmd(&self) -> Box<dyn crate::commands::Command> {
        Box::new(ConvertOptions {
            input: self.input.to_owned(),
            output: self.output.to_owned(),
            quality: self.quality,
            metadata: self.metadata,
            exif: self.exif,
            exif_to_ztxt: self.exif_to_ztxt,
        })
    }
}
