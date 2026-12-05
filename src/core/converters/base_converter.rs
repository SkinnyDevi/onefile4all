use anyhow::Result;

use crate::core::formats::{codec_opts::CodecOptions, file_content::Content};

pub trait FileConverter: Send + Sync {
    fn source_id(&self) -> &'static str;
    fn target_id(&self) -> &'static str;
    fn convert(&self, input: &Content, opts: &CodecOptions) -> Result<Content>;
}

pub trait ReverseConverter: Send + Sync {
    fn reverse_convert(&self, input: &Content, opts: &CodecOptions) -> Result<Content>;
}
