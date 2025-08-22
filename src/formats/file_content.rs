use serde_json::Value;
use std::collections::HashMap; // For structured data (recursive: null, bool, number, string, array, object)

// Metadata as a simple key-value map (e.g., {"width": "1920", "exif_orientation": "1"})
type Metadata = HashMap<String, String>;
type EXIFData = HashMap<String, String>;
pub type StructuredData = Value;

#[derive(Debug, Clone)]
pub struct FormatExtras {
    pub schema: Option<String>, // For JSON Schema or other schema references.
    pub xml_attributes: HashMap<String, HashMap<String, String>>, // XML node attrs: node_path -> attr_map.
    pub yaml_tags: HashMap<String, String>, // YAML tags: node_path -> tag (e.g., "!!str").
    pub plist_types: HashMap<String, String>, // PLIST-specific types (e.g., "data", "date").
}

impl FormatExtras {
    pub fn new() -> Self {
        FormatExtras {
            schema: None,
            xml_attributes: HashMap::new(),
            yaml_tags: HashMap::new(),
            plist_types: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Content {
    Structured(StructuredData, Option<FormatExtras>),
    Image {
        bytes: Vec<u8>,
        format: String,
        metadata: Metadata,
        exifdata: EXIFData,
    },
    Video {
        bytes: Vec<u8>,
        format: String,
        metadata: Metadata,
        exifdata: EXIFData,
    },
    Raw(Vec<u8>),
}
