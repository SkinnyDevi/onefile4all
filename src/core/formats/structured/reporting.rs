use anyhow::Result;

use crate::core::formats::file_content::StructuredFormatExtras;

pub struct StructuredReportOutput {
    pub format: String,
    pub input_bytes: usize,
    pub extras: Option<StructuredFormatExtras>,
}

pub trait StructuredFileReport {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput>;
}
