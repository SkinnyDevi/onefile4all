mod common;

use common::{assert_bidirectional_types, assert_structured_roundtrip};
use onefile4all::core::{
    converters::{
        base_converter::{FileConverter, ReverseConverter},
        json_to_yaml::JsonToYamlFileConverter,
    },
    formats::{
        codec_opts::CodecOptions,
        file_content::Content,
        file_format::FileFormat,
        serial::{Deserializer, Serializer},
        structured::{
            json::JsonStructuredFileFormat,
            reporting::{StructuredFileReport, StructuredFileReportPrinter},
            yaml::YamlStructuredFileFormat,
        },
    },
};

#[test]
fn json_format_metadata_and_roundtrip() {
    let fmt = JsonStructuredFileFormat;
    assert_eq!(fmt.id(), "json");
    assert_eq!(fmt.valid_formats(), &["json"]);

    let obj = br#"{"name":"offa","count":42,"ok":true,"items":[1,2,"three"],"empty":null}"#;
    assert_structured_roundtrip(&fmt, obj);

    let arr = br#"[1, "two", {"three": 3}, false]"#;
    assert_structured_roundtrip(&fmt, arr);
}

#[test]
fn json_format_rejects_invalid_inputs_without_panicking() {
    let fmt = JsonStructuredFileFormat;

    assert!(fmt.deserialize(b"{not: valid json}").is_err());
    assert!(fmt.deserialize(&[0xFF, 0xFE, 0x00]).is_err());
    assert!(fmt.serialize(&Content::Raw(vec![1, 2, 3])).is_err());
    assert!(fmt.report(b"{malformed").is_err());
}

#[test]
fn json_format_report_and_print() {
    let fmt = JsonStructuredFileFormat;
    let raw = br#"{"hello":"world"}"#;
    let report = fmt.report(raw).expect("JSON report should succeed");
    assert_eq!(report.format, "json");
    assert_eq!(report.input_bytes, raw.len());
    assert!(fmt.print_report(&report).is_ok());
}

#[test]
fn yaml_format_metadata_and_roundtrip() {
    let fmt = YamlStructuredFileFormat;
    assert_eq!(fmt.id(), "yaml");
    assert_eq!(fmt.valid_formats(), &["yaml", "yml"]);

    let mapping = b"title: test\nversion: 3\nflags:\n  - alpha\n  - beta\n";
    assert_structured_roundtrip(&fmt, mapping);

    let seq = b"- one\n- two\n- three\n";
    assert_structured_roundtrip(&fmt, seq);
}

#[test]
fn yaml_format_rejects_invalid_inputs_without_panicking() {
    let fmt = YamlStructuredFileFormat;

    assert!(fmt.deserialize(b":\n  - [unclosed").is_err());
    assert!(fmt.deserialize(&[0xFF, 0xFE, 0xFD]).is_err());
    assert!(fmt.serialize(&Content::Raw(vec![1, 2, 3])).is_err());
    assert!(fmt.report(b":\n  - [unclosed").is_err());
}

#[test]
fn yaml_format_report_and_print() {
    let fmt = YamlStructuredFileFormat;
    let mapping = b"a: 1\nb: 2\nc: 3\n";
    let report = fmt.report(mapping).expect("YAML report should succeed");
    assert_eq!(report.format, "yaml");
    assert_eq!(report.input_bytes, mapping.len());
    assert!(fmt.print_report(&report).is_ok());

    let seq = b"- item1\n- item2\n";
    let seq_report = fmt
        .report(seq)
        .expect("YAML sequence report should succeed");
    assert!(fmt.print_report(&seq_report).is_ok());
}

#[test]
fn json_to_yaml_converter_forward_and_reverse() {
    let converter = JsonToYamlFileConverter;
    assert_eq!(converter.source_id(), "json");
    assert_eq!(converter.target_id(), "yaml");

    let json_fmt = JsonStructuredFileFormat;
    let yaml_fmt = YamlStructuredFileFormat;

    let raw_json = br#"{"app":"offa","num":7,"ratio":3.5,"flag":true,"nil":null,"arr":[1,"a"]}"#;
    let parsed_json = json_fmt.deserialize(raw_json).unwrap();

    let (as_yaml_content, roundtripped_json) = assert_bidirectional_types(&converter, &parsed_json);

    let yaml_bytes = yaml_fmt
        .serialize(&as_yaml_content)
        .expect("YAML serialization of converted content should succeed");
    let yaml_val: serde_yaml::Value = serde_yaml::from_slice(&yaml_bytes).unwrap();
    assert_eq!(yaml_val["app"], "offa");
    assert_eq!(yaml_val["num"], 7);
    assert_eq!(yaml_val["flag"], true);

    let json_bytes = json_fmt
        .serialize(&roundtripped_json)
        .expect("JSON serialization of reverse-converted content should succeed");
    let json_val: serde_json::Value = serde_json::from_slice(&json_bytes).unwrap();
    assert_eq!(json_val["app"], "offa");
    assert_eq!(json_val["num"], 7);
    assert_eq!(json_val["flag"], true);
    assert_eq!(json_val["arr"], serde_json::json!([1, "a"]));
}

#[test]
fn json_to_yaml_converter_rejects_non_structured_content() {
    let opts = CodecOptions::default();
    let converter = JsonToYamlFileConverter;
    assert!(converter.convert(&Content::Raw(vec![0, 1]), &opts).is_err());
    assert!(
        converter
            .reverse_convert(&Content::Raw(vec![0, 1]), &opts)
            .is_err()
    );
}
