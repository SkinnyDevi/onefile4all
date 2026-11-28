use anyhow::Result;

use crate::core::formats::file_content::Content;

pub trait FileConverter: Send + Sync {
    fn source_id(&self) -> &'static str;
    fn target_id(&self) -> &'static str;
    fn is_bidirectional(&self) -> bool {
        false
    }

    fn convert(&self, input: &Content) -> Result<Content>;
    fn reverse_convert(&self, input: &Content) -> Result<Content> {
        match self.is_bidirectional() {
            true => Ok(input.clone()),
            false => anyhow::bail!("Reverse conversion not supported!"),
        }
    }
}
