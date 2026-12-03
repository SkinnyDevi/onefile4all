use anyhow::Result;

use crate::core::formats::file_content::{Content, StructuredFormatExtras};

pub struct StructuredReportOutput {
    pub content: Content,
    pub format: String,
    pub input_bytes: usize,
    pub extras: Option<StructuredFormatExtras>,
}

pub trait StructuredFileReport {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput>;
}

pub trait StructuredFileReportPrinter {
    fn print_report(&self, report: &StructuredReportOutput) -> Result<()>;
}
