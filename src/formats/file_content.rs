use serde_json::Value as StructuredData;
use std::collections::HashMap; // For structured data (recursive: null, bool, number, string, array, object)

// Metadata as a simple key-value map (e.g., {"width": "1920", "exif_orientation": "1"})
type Metadata = HashMap<String, String>;

#[derive(Debug, Clone)]
pub enum Content {
    // For JSON/XML/YAML/TOML: Use Value for easy transcoding.
    // Extend with format-specific extras if needed (e.g., XML attributes per node).
    Structured(StructuredData, Option<FormatExtras>), // Value holds the data; extras for schema/attributes.

    // For images: Raw bytes + detected format + metadata.
    Image {
        bytes: Vec<u8>,
        format: String,     // e.g., "jpeg", "png"
        metadata: Metadata, // e.g., EXIF, dimensions
    },

    // For videos: Similar, but metadata might include duration, codecs.
    Video {
        bytes: Vec<u8>,
        format: String,     // e.g., "mp4", "avi"
        metadata: Metadata, // e.g., resolution, framerate
    },

    // Fallback for unsupported or raw files.
    Raw(Vec<u8>),
}

// Optional extras for structured formats (e.g., JSON $schema, XML attributes).
#[derive(Debug, Clone)]
pub struct FormatExtras {
    pub schema: Option<String>, // For JSON Schema.
    pub xml_attributes: HashMap<String, HashMap<String, String>>, // XML node attrs: node_path -> attr_map.
}
