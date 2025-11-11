use std::collections::HashMap;

mod decoders;
mod encoders;
pub mod jpeg;
pub mod png;
pub mod webp;

// Metadata as a simple key-value map (e.g., {"width": "1920", "exif_orientation": "1"})
pub type Metadata = HashMap<String, String>;
pub type EXIFData = HashMap<String, String>;
