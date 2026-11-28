use crate::core::formats::{
    file_format::FileFormat,
    serial::{Deserializer, Serializer},
    structured::reporting::StructuredFileReport,
};

pub trait StructuredFileFormat
where
    Self: Send + Sync,
    Self: Serializer + Deserializer,
    Self: StructuredFileReport,
    Self: FileFormat,
{
}
