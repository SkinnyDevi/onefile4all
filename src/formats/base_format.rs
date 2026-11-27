use anyhow::Result;

use crate::{
    cli::commands::report::clap_report_options::ReportCommand, formats::file_content::Content,
};

pub trait FileFormat: Send + Sync {
    fn valid_formats(&self) -> Vec<&str>;

    fn id(&self) -> &str {
        self.valid_formats()
            .first()
            .expect("No main format found for File format!")
    }

    fn parse(&self, input: &[u8]) -> Result<Content>;
    fn serialize(&self, data: &Content) -> Result<Vec<u8>>;
    fn report(&self, input: &[u8], options: &ReportCommand) -> Result<()>;
}
