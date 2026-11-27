use clap::Subcommand;

use crate::cli::commands::{
    convert::clap_convert_options::ClapConvertOptions,
    report::clap_report_options::ClapReportOptions,
};

#[derive(Subcommand, Debug)]
pub enum ClapCommands {
    Convert(ClapConvertOptions),
    Report(ClapReportOptions),
}

#[derive(Clone, Debug)]
pub struct OffaCliArgs {
    pub convert_options: Option<ClapConvertOptions>,
    pub report_options: Option<ClapReportOptions>,
    pub quiet: bool,
}
