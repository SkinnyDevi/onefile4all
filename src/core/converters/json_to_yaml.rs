use anyhow::Result;

use serde_json::Value as JsonValue;
use serde_yaml::Value as YamlValue;

use crate::core::{
    converters::base_converter::{FileConverter, ReverseConverter},
    formats::{
        codec_opts::CodecOptions,
        file_content::Content,
        file_format::FileFormat,
        serial::Serializer,
        structured::{json::JsonStructuredFileFormat, yaml::YamlStructuredFileFormat},
    },
};

#[derive(Clone, Copy)]
pub struct JsonToYamlFileConverter;

fn yaml_to_json(yaml: &YamlValue) -> JsonValue {
    match yaml {
        YamlValue::Null => JsonValue::Null,
        YamlValue::Bool(b) => JsonValue::Bool(*b),
        YamlValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                JsonValue::Number(serde_json::Number::from(i))
            } else if let Some(f) = n.as_f64() {
                JsonValue::Number(
                    serde_json::Number::from_f64(f).unwrap_or(serde_json::Number::from(0)),
                )
            } else {
                JsonValue::Null // Fallback for invalid numbers
            }
        }
        YamlValue::String(s) => JsonValue::String(s.clone()),
        YamlValue::Sequence(seq) => {
            let json_arr: Vec<JsonValue> = seq.iter().map(yaml_to_json).collect();
            JsonValue::Array(json_arr)
        }
        YamlValue::Mapping(map) => {
            let json_obj: serde_json::Map<String, JsonValue> = map
                .iter()
                .filter_map(|(k, v)| k.as_str().map(|key| (key.to_string(), yaml_to_json(v))))
                .collect();
            JsonValue::Object(json_obj)
        }
        YamlValue::Tagged(tagged) => yaml_to_json(&tagged.value),
    }
}

impl FileConverter for JsonToYamlFileConverter {
    fn source_id(&self) -> &'static str {
        JsonStructuredFileFormat.id()
    }

    fn target_id(&self) -> &'static str {
        YamlStructuredFileFormat.id()
    }

    fn convert(&self, input: &Content, _opts: &CodecOptions) -> Result<Content> {
        match input {
            Content::Structured(_json, _attrs) => {
                let json_raw = JsonStructuredFileFormat
                    .serialize(input)
                    .map_err(|e| anyhow::anyhow!("Could not serialize JSON! ({})", e))?;
                let json_str = &String::from_utf8(json_raw)
                    .map_err(|e| anyhow::anyhow!("Could not convert raw JSON to str! ({})", e))?;
                let yaml_value: YamlValue = serde_yaml::from_str(json_str)
                    .map_err(|e| anyhow::anyhow!("Could not parse JSON to YAML! ({})", e))?;
                let yaml_str = serde_yaml::to_string(&yaml_value)
                    .map_err(|e| anyhow::anyhow!("Could not serialize YAML! ({})", e))?;
                let json_value: JsonValue = serde_yaml::from_str(&yaml_str)
                    .map_err(|e| anyhow::anyhow!("Could not convert YAML back to JSON! ({})", e))?;

                Ok(Content::Structured(json_value, None))
            }
            _ => anyhow::bail!("Input must be structured data for JSON to YAML conversion!"),
        }
    }
}

impl ReverseConverter for JsonToYamlFileConverter {
    fn reverse_convert(&self, input: &Content, _opts: &CodecOptions) -> Result<Content> {
        match input {
            Content::Structured(_json, _attrs) => {
                let yaml_raw = YamlStructuredFileFormat
                    .serialize(input)
                    .map_err(|e| anyhow::anyhow!("Could not serialize YAML! ({})", e))?;
                let yaml_str = &String::from_utf8(yaml_raw)
                    .map_err(|e| anyhow::anyhow!("Could not convert raw YAML to str! ({})", e))?;

                let yaml_value: YamlValue = serde_yaml::from_str(yaml_str)
                    .map_err(|e| anyhow::anyhow!("Could not parse YAML! ({})", e))?;

                let json_value = yaml_to_json(&yaml_value);

                Ok(Content::Structured(json_value, None))
            }
            _ => anyhow::bail!("Input must be structured data for YAML to JSON conversion!"),
        }
    }
}
