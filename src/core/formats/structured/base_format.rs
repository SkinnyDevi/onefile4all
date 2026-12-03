use crate::core::formats::{
    file_format::FileFormat,
    serial::{Deserializer, Serializer},
    structured::reporting::{StructuredFileReport, StructuredFileReportPrinter},
};

pub trait StructuredFileFormat
where
    Self: Send + Sync,
    Self: Serializer + Deserializer,
    Self: StructuredFileReport + StructuredFileReportPrinter,
    Self: FileFormat,
{
}
