use std::sync::Arc;

use anyhow::Result;

use crate::core::{
    converters::base_converter::{FileConverter, ReverseConverter},
    formats::file_content::Content,
};

#[derive(Clone)]
pub enum RegisteredConverter {
    Forward(Arc<dyn FileConverter>),
    Reverse(Arc<dyn ReverseConverter>),
}

impl RegisteredConverter {
    pub fn convert(&self, input: &Content) -> Result<Content> {
        match self {
            Self::Forward(file_converter) => file_converter.convert(input),
            Self::Reverse(reverse_converter) => reverse_converter.reverse_convert(input),
        }
    }
}
