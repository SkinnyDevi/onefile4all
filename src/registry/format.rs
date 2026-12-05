use std::{collections::HashMap, path::Path, sync::Arc};

use anyhow::Result;

use crate::{
    core::{
        converters::{
            base_converter::{FileConverter, ReverseConverter},
            jpeg_to_png::JpegToPngImageFileConverter,
            json_to_yaml::JsonToYamlFileConverter,
        },
        formats::{
            image::{
                base_format::ImageFileFormat, jpeg::JpegImageFileFormat, png::PngImageFileFormat,
                webp::WebpImageFileFormat,
            },
            structured::{
                base_format::StructuredFileFormat, json::JsonStructuredFileFormat,
                yaml::YamlStructuredFileFormat,
            },
        },
    },
    registry::{registered_converter::RegisteredConverter, registered_format::RegisteredFormat},
};

#[derive(Clone)]
pub struct FormatRegistry {
    pub formats: HashMap<String, RegisteredFormat>,
    pub converters: HashMap<(&'static str, &'static str), RegisteredConverter>,
}

impl FormatRegistry {
    pub fn new() -> Self {
        Self {
            formats: HashMap::new(),
            converters: HashMap::new(),
        }
    }

    pub fn register_structured<F: StructuredFileFormat + 'static>(&mut self, format: F) {
        let exts = format.valid_formats();
        let wrapped = RegisteredFormat::Structured(Arc::new(format));
        for ext in exts {
            self.formats
                .insert(ext.to_ascii_lowercase(), wrapped.clone());
        }
    }

    pub fn register_image<F: ImageFileFormat + 'static>(&mut self, format: F) {
        let exts = format.valid_formats();
        let wrapped = RegisteredFormat::Image(Arc::new(format));
        for ext in exts {
            self.formats
                .insert(ext.to_ascii_lowercase(), wrapped.clone());
        }
    }

    pub fn register_oneway_converter<C: FileConverter + 'static>(&mut self, converter: C) {
        let key = (converter.source_id(), converter.target_id());
        self.converters
            .insert(key, RegisteredConverter::Forward(Arc::new(converter)));
    }

    pub fn register_bidirectional_converter<C>(&mut self, converter: C)
    where
        C: FileConverter + ReverseConverter + 'static,
    {
        let key = (converter.source_id(), converter.target_id());
        let wrapped = Arc::new(converter);

        self.converters
            .insert(key, RegisteredConverter::Forward(wrapped.clone()));
        self.converters
            .insert((key.1, key.0), RegisteredConverter::Reverse(wrapped));
    }

    pub fn get_format(&self, ext: &str) -> Result<&RegisteredFormat> {
        self.formats
            .get(&ext.to_ascii_lowercase())
            .ok_or_else(|| anyhow::anyhow!("Unsupported file format: '.{ext}'"))
    }

    pub fn get_format_for_path(&self, path: &Path) -> Result<&RegisteredFormat> {
        let ext = path.extension().and_then(|e| e.to_str()).ok_or_else(|| {
            anyhow::anyhow!("File path has no valid extension: {}", path.display())
        })?;

        self.get_format(ext)
    }

    pub fn get_converter_from_id(
        &self,
        from_id: &'static str,
        to_id: &'static str,
    ) -> Result<&RegisteredConverter> {
        self.converters
            .get(&(from_id, to_id))
            .ok_or_else(|| anyhow::anyhow!("No converter registered for '{from_id}' -> '{to_id}'"))
    }

    pub fn get_converter_from(
        &self,
        from: &RegisteredFormat,
        to: &RegisteredFormat,
    ) -> Result<&RegisteredConverter> {
        self.get_converter_from_id(from.id(), to.id())
    }

    pub fn with_default() -> Self {
        let mut reg = Self::new();

        reg.register_structured(JsonStructuredFileFormat);
        reg.register_structured(YamlStructuredFileFormat);

        reg.register_image(JpegImageFileFormat);
        reg.register_image(PngImageFileFormat);
        reg.register_image(WebpImageFileFormat);

        reg.register_bidirectional_converter(JsonToYamlFileConverter);
        reg.register_bidirectional_converter(JpegToPngImageFileConverter);

        reg
    }
}
