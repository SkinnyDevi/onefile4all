use std::sync::Arc;

use anyhow::Result;

use crate::core::formats::{
    file_content::Content,
    image::{base_format::ImageFileFormat, reporting::ImageReportOutput},
    structured::{base_format::StructuredFileFormat, reporting::StructuredReportOutput},
};

#[derive(Clone)]
pub enum RegisteredFormat {
    Structured(Arc<dyn StructuredFileFormat>),
    Image(Arc<dyn ImageFileFormat>),
}

pub enum ReportOutput {
    Structured(StructuredReportOutput),
    Image(ImageReportOutput),
}

#[derive(Clone, Debug, Default, Copy)]
pub struct CodecOptions {
    pub quality: Option<u8>,
    pub preserve_metadata: Option<bool>,
}

impl RegisteredFormat {
    pub fn id(&self) -> &'static str {
        match self {
            Self::Structured(structured_file_format) => structured_file_format.id(),
            Self::Image(image_file_format) => image_file_format.id(),
        }
    }

    pub fn deserialize(&self, raw: &[u8], opts: &CodecOptions) -> Result<Content> {
        match self {
            Self::Structured(structured_file_format) => structured_file_format.deserialize(raw),
            Self::Image(image_file_format) => image_file_format.deserialize(raw, opts.quality),
        }
    }

    pub fn serialize(&self, input: &Content, opts: &CodecOptions) -> Result<Vec<u8>> {
        match self {
            Self::Structured(structured_file_format) => structured_file_format.serialize(input),
            Self::Image(image_file_format) => {
                image_file_format.serialize(input, opts.quality, opts.preserve_metadata)
            }
        }
    }

    pub fn report(&self, raw: &[u8]) -> Result<ReportOutput> {
        match self {
            Self::Structured(structured_file_format) => Ok(ReportOutput::Structured(
                structured_file_format.report(raw)?,
            )),
            Self::Image(image_file_format) => {
                Ok(ReportOutput::Image(image_file_format.report(raw)?))
            }
        }
    }

    pub fn print_report(&self, report: &ReportOutput) -> Result<()> {
        match (self, report) {
            (
                Self::Structured(structured_file_format),
                ReportOutput::Structured(structured_report_output),
            ) => structured_file_format.print_report(structured_report_output),
            (
                RegisteredFormat::Image(image_file_format),
                ReportOutput::Image(image_report_output),
            ) => image_file_format.print_report(image_report_output),
            _ => anyhow::bail!("Mismatched format and output type for {}", self.id()),
        }
    }
}
