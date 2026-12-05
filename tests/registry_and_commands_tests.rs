mod common;

use std::path::Path;

use anyhow::Result;
use clap::Parser;
use common::{TempDir, sample_rgb_jpeg, sample_rgba_png};
use onefile4all::{
    cli::logger::{self, LogLevel},
    commands::{
        Command, context::ExecutionContext, convert_command::ConvertOptions,
        report_command::ReportOptions,
    },
    core::{
        converters::base_converter::{FileConverter, ReverseConverter},
        formats::{
            byte_formatter::format_bytes,
            codec_opts::CodecOptions,
            file_content::Content,
            file_format::FileFormat,
            serial::{Deserializer, Serializer},
            structured::{
                base_format::StructuredFileFormat,
                reporting::{
                    StructuredFileReport, StructuredFileReportPrinter, StructuredReportOutput,
                },
            },
        },
        io,
    },
    registry::{
        clap::{ClapArgs, ClapCommands},
        format::FormatRegistry,
        subcommands::OffaClapCommand,
    },
};

struct MockFormatA;
impl FileFormat for MockFormatA {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["mfa", "mocka"]
    }
}
impl Serializer for MockFormatA {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        match data {
            Content::Raw(b) => Ok(b.clone()),
            _ => anyhow::bail!("expected raw"),
        }
    }
}
impl Deserializer for MockFormatA {
    fn deserialize(&self, raw: &[u8]) -> Result<Content> {
        Ok(Content::Raw(raw.to_vec()))
    }
}
impl StructuredFileReport for MockFormatA {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput> {
        Ok(StructuredReportOutput {
            content: Content::Raw(input.to_vec()),
            format: self.id().to_string(),
            input_bytes: input.len(),
            extras: None,
        })
    }
}
impl StructuredFileReportPrinter for MockFormatA {
    fn print_report(&self, _report: &StructuredReportOutput) -> Result<()> {
        Ok(())
    }
}
impl StructuredFileFormat for MockFormatA {}

struct MockFormatB;
impl FileFormat for MockFormatB {
    fn valid_formats(&self) -> &'static [&'static str] {
        &["mfb"]
    }
}
impl Serializer for MockFormatB {
    fn serialize(&self, data: &Content) -> Result<Vec<u8>> {
        match data {
            Content::Raw(b) => Ok(b.clone()),
            _ => anyhow::bail!("expected raw"),
        }
    }
}
impl Deserializer for MockFormatB {
    fn deserialize(&self, raw: &[u8]) -> Result<Content> {
        Ok(Content::Raw(raw.to_vec()))
    }
}
impl StructuredFileReport for MockFormatB {
    fn report(&self, input: &[u8]) -> Result<StructuredReportOutput> {
        Ok(StructuredReportOutput {
            content: Content::Raw(input.to_vec()),
            format: self.id().to_string(),
            input_bytes: input.len(),
            extras: None,
        })
    }
}
impl StructuredFileReportPrinter for MockFormatB {
    fn print_report(&self, _report: &StructuredReportOutput) -> Result<()> {
        Ok(())
    }
}
impl StructuredFileFormat for MockFormatB {}

struct MockUppercaseConverter;
impl FileConverter for MockUppercaseConverter {
    fn source_id(&self) -> &'static str {
        "mfa"
    }
    fn target_id(&self) -> &'static str {
        "mfb"
    }
    fn convert(&self, input: &Content, _opts: &CodecOptions) -> Result<Content> {
        match input {
            Content::Raw(b) => Ok(Content::Raw(
                b.iter().map(|c| c.to_ascii_uppercase()).collect(),
            )),
            _ => anyhow::bail!("expected raw"),
        }
    }
}
impl ReverseConverter for MockUppercaseConverter {
    fn reverse_convert(&self, input: &Content, _opts: &CodecOptions) -> Result<Content> {
        match input {
            Content::Raw(b) => Ok(Content::Raw(
                b.iter().map(|c| c.to_ascii_lowercase()).collect(),
            )),
            _ => anyhow::bail!("expected raw"),
        }
    }
}

#[test]
fn registry_new_is_empty_and_rejects_unknown_paths() {
    let reg = FormatRegistry::new();
    assert!(reg.get_format("json").is_err());
    assert!(reg.get_format_for_path(Path::new("file.json")).is_err());
    assert!(reg.get_format_for_path(Path::new("no_extension")).is_err());
    assert!(reg.get_converter_from_id("json", "yaml").is_err());
}

#[test]
fn registry_supports_case_insensitive_lookup_and_decoupled_implementations() {
    let mut reg = FormatRegistry::new();
    reg.register_structured(MockFormatA);
    reg.register_structured(MockFormatB);
    reg.register_oneway_converter(MockUppercaseConverter);

    let a = reg.get_format("MFA").unwrap().clone();
    let a_alias = reg
        .get_format_for_path(Path::new("/tmp/test.MockA"))
        .unwrap()
        .clone();
    assert_eq!(a.id(), "mfa");
    assert_eq!(a_alias.id(), "mfa");

    let opts = CodecOptions::default();
    let b = reg.get_format("mfb").unwrap().clone();
    let fwd = reg.get_converter_from(&a, &b).unwrap();
    let converted = fwd
        .convert(&Content::Raw(b"hello".to_vec()), &opts)
        .unwrap();
    match converted {
        Content::Raw(bytes) => assert_eq!(bytes, b"HELLO"),
        _ => panic!("expected Content::Raw"),
    }

    assert!(
        reg.get_converter_from(&b, &a).is_err(),
        "oneway converter must not register reverse direction"
    );

    reg.register_bidirectional_converter(MockUppercaseConverter);
    let rev = reg.get_converter_from(&b, &a).unwrap();
    let back = rev
        .convert(&Content::Raw(b"HELLO".to_vec()), &opts)
        .unwrap();
    match back {
        Content::Raw(bytes) => assert_eq!(bytes, b"hello"),
        _ => panic!("expected Content::Raw"),
    }
}

#[test]
fn default_registry_contains_all_expected_formats_and_converters() {
    let reg = FormatRegistry::with_default();

    for (ext, expected_id) in [
        ("json", "json"),
        ("yaml", "yaml"),
        ("yml", "yaml"),
        ("jpg", "jpg"),
        ("jpeg", "jpg"),
        ("png", "png"),
        ("webp", "webp"),
    ] {
        let fmt = reg
            .get_format(ext)
            .unwrap_or_else(|_| panic!("missing default format for .{ext}"));
        assert_eq!(fmt.id(), expected_id);
    }

    assert!(
        reg.get_converter_from_id("jpg", "png").is_ok(),
        "default registry should support jpg -> png"
    );
    assert!(
        reg.get_converter_from_id("png", "jpg").is_ok(),
        "default registry should support png -> jpg"
    );
    assert!(
        reg.get_converter_from_id("json", "yaml").is_ok(),
        "default registry should support json -> yaml"
    );
    assert!(
        reg.get_converter_from_id("yaml", "json").is_ok(),
        "default registry should support yaml -> json"
    );
}

#[test]
fn clap_args_parses_convert_and_report_with_defaults_and_flags() {
    let parsed_default =
        ClapArgs::try_parse_from(["offa", "convert", "-i", "a.jpg", "-o", "b.png"]).unwrap();
    assert!(!parsed_default.quiet);
    match &parsed_default.command {
        ClapCommands::Convert(opts) => {
            assert_eq!(opts.input, Path::new("a.jpg"));
            assert_eq!(opts.output, Path::new("b.png"));
            assert_eq!(opts.quality, 85);
            assert!(!opts.metadata);
            assert!(!opts.exif);
            assert!(!opts.exif_to_ztxt);
            let _cmd: Box<dyn Command> = opts.as_cmd();
        }
        _ => panic!("expected Convert subcommand"),
    }

    let parsed_flags = ClapArgs::try_parse_from([
        "offa",
        "-q",
        "convert",
        "-i",
        "a.jpg",
        "-o",
        "b.png",
        "--quality",
        "72",
        "--metadata",
        "--exif",
        "--exif-to-ztxt",
    ])
    .unwrap();
    assert!(parsed_flags.quiet);
    match parsed_flags.command {
        ClapCommands::Convert(opts) => {
            assert_eq!(opts.quality, 72);
            assert!(opts.metadata);
            assert!(opts.exif);
            assert!(opts.exif_to_ztxt);
        }
        _ => panic!("expected Convert subcommand"),
    }

    let parsed_report =
        ClapArgs::try_parse_from(["offa", "report", "-i", "img.png", "--metadata"]).unwrap();
    match &parsed_report.command {
        ClapCommands::Report(opts) => {
            assert_eq!(opts.input, Path::new("img.png"));
            assert!(opts.metadata);
            let _cmd: Box<dyn Command> = opts.as_cmd();
        }
        _ => panic!("expected Report subcommand"),
    }
}

fn execute_command(cmd: &dyn Command, ctx: &ExecutionContext) -> Result<()> {
    cmd.execute(ctx)
}

#[test]
fn command_convert_and_report_execute_decoupled_from_cli() {
    let dir = TempDir::new("cmd_exec");
    let ctx = ExecutionContext::new(FormatRegistry::with_default(), true);

    let jpg_in = dir.write_bytes("in.jpg", &sample_rgb_jpeg(8, 8));
    let png_out = dir.child("out.png");
    let convert_img = ConvertOptions {
        input: jpg_in.clone(),
        output: png_out.clone(),
        quality: 85,
        metadata: false,
        exif: false,
        exif_to_ztxt: false,
    };
    execute_command(&convert_img, &ctx).expect("jpg -> png Command::execute should succeed");
    assert!(png_out.exists());

    let report_png = ReportOptions {
        input: png_out,
        metadata: true,
    };
    execute_command(&report_png, &ctx).expect("png ReportOptions::execute should succeed");

    let json_in = dir.write_text("in.json", r#"{"k":"v"}"#);
    let yaml_out = dir.child("out.yaml");
    let convert_struct = ConvertOptions {
        input: json_in,
        output: yaml_out.clone(),
        quality: 85,
        metadata: false,
        exif: false,
        exif_to_ztxt: false,
    };
    execute_command(&convert_struct, &ctx).expect("json -> yaml Command::execute should succeed");
    assert!(yaml_out.exists());
}

#[test]
fn command_execute_returns_err_instead_of_panicking_on_failures() {
    let dir = TempDir::new("cmd_errors");
    let ctx = ExecutionContext::new(FormatRegistry::with_default(), true);

    let missing = dir.child("missing.png");
    let valid_png = dir.write_bytes("ok.png", &sample_rgba_png(4, 4));
    let unknown_ext = dir.write_text("bad.xyz", "data");

    let missing_convert = ConvertOptions {
        input: missing.clone(),
        output: dir.child("out.jpg"),
        quality: 85,
        metadata: false,
        exif: false,
        exif_to_ztxt: false,
    };
    assert!(execute_command(&missing_convert, &ctx).is_err());

    let unsupported_pair = ConvertOptions {
        input: valid_png,
        output: dir.child("out.json"),
        quality: 85,
        metadata: false,
        exif: false,
        exif_to_ztxt: false,
    };
    assert!(execute_command(&unsupported_pair, &ctx).is_err());

    let missing_report = ReportOptions {
        input: missing,
        metadata: false,
    };
    assert!(execute_command(&missing_report, &ctx).is_err());

    let bad_ext_report = ReportOptions {
        input: unknown_ext,
        metadata: false,
    };
    assert!(execute_command(&bad_ext_report, &ctx).is_err());
}

#[test]
fn byte_formatter_formats_sizes_accurately() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(1024), "1.00 KB");
    assert_eq!(format_bytes(1536), "1.50 KB");
    assert_eq!(format_bytes(1024 * 1024), "1.00 MB");
    assert_eq!(format_bytes(1024 * 1024 * 1024), "1.00 GB");
}

#[test]
fn logger_formats_levels_correctly() {
    assert_eq!(LogLevel::Info.as_str(), "INFO");
    assert_eq!(LogLevel::Warn.as_str(), "WARN");
    assert_eq!(LogLevel::Error.as_str(), "ERROR");
    assert_eq!(LogLevel::Debug.as_str(), "DEBUG");

    let line = logger::format_log(LogLevel::Warn, format_args!("disk low: {}", 5));
    assert!(line.contains("[WARN]"));
    assert!(line.ends_with("disk low: 5"));
}

#[test]
fn io_read_and_write_file_roundtrip_binary_payload() {
    let dir = TempDir::new("io_roundtrip");
    let path = dir.child("payload.bin");
    let payload: Vec<u8> = (0..=255).cycle().take(20_000).collect();

    io::write_file(&path, payload.clone(), true);
    let read_back = io::read_file(&path, true);
    assert_eq!(read_back, payload);
}
