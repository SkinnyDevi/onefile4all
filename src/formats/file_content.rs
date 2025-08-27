use serde_json::Value;
use std::collections::HashMap;

use crate::formats::image::EXIFData;
use crate::formats::image::Metadata;

pub type StructuredData = Value;

#[derive(Debug, Clone)]
pub struct StructuredFormatExtras {
    pub schema: Option<String>, // For JSON Schema or other schema references.
    pub xml_attributes: HashMap<String, HashMap<String, String>>, // XML node attrs: node_path -> attr_map.
    pub yaml_tags: HashMap<String, String>, // YAML tags: node_path -> tag (e.g., "!!str").
    pub plist_types: HashMap<String, String>, // PLIST-specific types (e.g., "data", "date").
}

impl StructuredFormatExtras {
    pub fn new() -> Self {
        StructuredFormatExtras {
            schema: None,
            xml_attributes: HashMap::new(),
            yaml_tags: HashMap::new(),
            plist_types: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ImageFormatExtras {
    pub color_profile: Option<String>,           // Color profile data.
    pub icc_profile: Option<Vec<u8>>,            // ICC profile data.
    pub png_text_chunk: HashMap<String, String>, // PNG text chunk data.
}

impl ImageFormatExtras {
    pub fn new() -> Self {
        ImageFormatExtras {
            color_profile: None,
            icc_profile: None,
            png_text_chunk: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Content {
    Structured(StructuredData, Option<StructuredFormatExtras>),
    Image {
        bytes: Vec<u8>,
        format: String,
        metadata: Option<Metadata>,
        exifdata: Option<EXIFData>,
        format_extras: Option<ImageFormatExtras>,
    },
    Video {
        bytes: Vec<u8>,
        format: String,
        metadata: Metadata,
        exifdata: EXIFData,
    },
    Raw(Vec<u8>),
}
