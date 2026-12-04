mod common;

use std::fs;

use common::{
    TempDir, build_sample_exif_le, run_cli, sample_jpeg_with_exif, sample_png_with_chunks,
    sample_rgb_jpeg, sample_rgba_png, sample_webp,
};
use img_parts::{ImageEXIF, jpeg::Jpeg, png::Png};
use jpeg_decoder::Decoder as JpegDecoder;
use png::Decoder as PngDecoder;

#[test]
fn cli_help_lists_subcommands_and_global_flags() {
    let out = run_cli(&["--help"]);
    assert!(out.status.success(), "offa --help should succeed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("convert"));
    assert!(stdout.contains("report"));
    assert!(stdout.contains("--quiet"));
}

#[test]
fn cli_convert_help_lists_expected_options() {
    let out = run_cli(&["convert", "--help"]);
    assert!(out.status.success(), "offa convert --help should succeed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    for flag in [
        "--input",
        "--output",
        "--quality",
        "--metadata",
        "--exif",
        "--exif-to-ztxt",
    ] {
        assert!(stdout.contains(flag), "convert --help missing flag {flag}");
    }
}

#[test]
fn cli_report_help_lists_expected_options() {
    let out = run_cli(&["report", "--help"]);
    assert!(out.status.success(), "offa report --help should succeed");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("--input"));
    assert!(stdout.contains("--metadata"));
}

#[test]
fn cli_missing_args_and_unknown_subcommand_fail() {
    assert!(!run_cli(&[]).status.success());
    assert!(!run_cli(&["unknown-subcmd"]).status.success());
    assert!(!run_cli(&["convert"]).status.success());
    assert!(!run_cli(&["report"]).status.success());
}

#[test]
fn cli_convert_json_to_yaml_and_yml() {
    let dir = TempDir::new("cli_json_yaml");
    let json_input = r#"{"name":"offa","version":1,"enabled":true,"tags":["cli","rust"],"meta":{"nested":null}}"#;
    let in_path = dir.write_text("input.json", json_input);

    for ext in ["yaml", "yml"] {
        let out_path = dir.child(&format!("output.{ext}"));
        let out = run_cli(&[
            "convert",
            "-i",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "convert json -> {ext} failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );

        let yaml_text = fs::read_to_string(&out_path).expect("output yaml should exist");
        let parsed: serde_yaml::Value =
            serde_yaml::from_str(&yaml_text).expect("output should be valid YAML");
        assert_eq!(parsed["name"], serde_yaml::Value::String("offa".into()));
        assert_eq!(parsed["version"], serde_yaml::Value::from(1));
        assert_eq!(parsed["enabled"], serde_yaml::Value::Bool(true));
        assert_eq!(parsed["tags"][0], serde_yaml::Value::String("cli".into()));
        assert!(parsed["meta"]["nested"].is_null());
    }
}

#[test]
fn cli_convert_yaml_and_yml_to_json() {
    let dir = TempDir::new("cli_yaml_json");
    let yaml_input = "name: offa\nversion: 2\nactive: false\nitems:\n  - one\n  - two\n";

    for ext in ["yaml", "yml"] {
        let in_path = dir.write_text(&format!("input.{ext}"), yaml_input);
        let out_path = dir.child(&format!("output_from_{ext}.json"));
        let out = run_cli(&[
            "convert",
            "-i",
            in_path.to_str().unwrap(),
            "-o",
            out_path.to_str().unwrap(),
        ]);
        assert!(
            out.status.success(),
            "convert {ext} -> json failed: stdout={} stderr={}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );

        let json_text = fs::read_to_string(&out_path).expect("output json should exist");
        let parsed: serde_json::Value =
            serde_json::from_str(&json_text).expect("output should be valid JSON");
        assert_eq!(parsed["name"], "offa");
        assert_eq!(parsed["version"], 2);
        assert_eq!(parsed["active"], false);
        assert_eq!(parsed["items"], serde_json::json!(["one", "two"]));
    }
}

#[test]
fn cli_convert_jpeg_to_png_preserves_dimensions() {
    let dir = TempDir::new("cli_jpg_png");
    let in_path = dir.write_bytes("sample.jpg", &sample_rgb_jpeg(16, 12));
    let out_path = dir.child("output.png");

    let out = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_path.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "jpg -> png failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );

    let png_bytes = fs::read(&out_path).expect("output png should exist");
    let decoder = PngDecoder::new(std::io::Cursor::new(&png_bytes));
    let reader = decoder.read_info().expect("output should be valid PNG");
    assert_eq!(reader.info().width, 16);
    assert_eq!(reader.info().height, 12);
}

#[test]
fn cli_convert_png_to_jpeg_preserves_dimensions_and_respects_quality() {
    let dir = TempDir::new("cli_png_jpg_quality");
    let in_path = dir.write_bytes("sample.png", &sample_rgba_png(24, 24));
    let out_low = dir.child("low.jpg");
    let out_high = dir.child("high.jpeg");

    let low = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_low.to_str().unwrap(),
        "--quality",
        "10",
    ]);
    assert!(low.status.success(), "png -> jpg low quality failed");

    let high = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_high.to_str().unwrap(),
        "--quality",
        "95",
    ]);
    assert!(high.status.success(), "png -> jpeg high quality failed");

    let low_bytes = fs::read(&out_low).unwrap();
    let high_bytes = fs::read(&out_high).unwrap();
    assert!(
        high_bytes.len() >= low_bytes.len(),
        "higher JPEG quality should not be smaller than very low quality ({} vs {})",
        high_bytes.len(),
        low_bytes.len()
    );

    let mut dec = JpegDecoder::new(std::io::Cursor::new(&high_bytes));
    dec.decode().expect("output should be valid JPEG");
    let info = dec.info().unwrap();
    assert_eq!(info.width, 24);
    assert_eq!(info.height, 24);
}

#[test]
fn cli_convert_rejects_out_of_range_jpeg_quality() {
    let dir = TempDir::new("cli_bad_quality");
    let in_path = dir.write_bytes("sample.png", &sample_rgba_png(8, 8));
    let out_path = dir.child("out.jpg");

    let out = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_path.to_str().unwrap(),
        "--quality",
        "101",
    ]);
    assert!(
        !out.status.success(),
        "quality > 100 should fail when converting to JPEG"
    );
}

#[test]
fn cli_convert_jpeg_exif_to_png_with_exif_and_ztxt_flags() {
    let dir = TempDir::new("cli_exif_flags");
    let exif_tiff = build_sample_exif_le();
    let in_path = dir.write_bytes("with_exif.jpg", &sample_jpeg_with_exif(12, 12, &exif_tiff));

    // 1. Without --metadata / --exif, EXIF and text metadata should be stripped
    let stripped_out = dir.child("stripped.png");
    let res_stripped = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        stripped_out.to_str().unwrap(),
    ]);
    assert!(res_stripped.status.success());
    let stripped_png = Png::from_bytes(fs::read(&stripped_out).unwrap().into()).unwrap();
    assert!(
        stripped_png.exif().is_none(),
        "eXIf chunk should not be present when --metadata/--exif are false"
    );
    let has_text = stripped_png
        .chunks()
        .iter()
        .any(|c| matches!(&c.kind(), b"tEXt" | b"zTXt" | b"iTXt"));
    assert!(
        !has_text,
        "text chunks should not be present when --metadata is false"
    );

    // 2. With --metadata --exif, output PNG should retain EXIF chunk
    let exif_out = dir.child("with_exif.png");
    let res_exif = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        exif_out.to_str().unwrap(),
        "--metadata",
        "--exif",
    ]);
    assert!(res_exif.status.success());
    let exif_png = Png::from_bytes(fs::read(&exif_out).unwrap().into()).unwrap();
    assert!(
        exif_png.exif().is_some(),
        "output PNG should contain eXIf chunk when --metadata --exif is specified"
    );

    // 3. With --metadata --exif-to-ztxt, output PNG should encode EXIF into zTXt chunk
    let ztxt_out = dir.child("with_ztxt.png");
    let res_ztxt = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        ztxt_out.to_str().unwrap(),
        "--metadata",
        "--exif-to-ztxt",
    ]);
    assert!(res_ztxt.status.success());
    let ztxt_png = Png::from_bytes(fs::read(&ztxt_out).unwrap().into()).unwrap();
    let has_ztxt = ztxt_png.chunks().iter().any(|c| &c.kind() == b"zTXt");
    assert!(
        has_ztxt,
        "output PNG should contain zTXt chunk when --exif-to-ztxt is specified"
    );
}

#[test]
fn cli_convert_png_metadata_to_jpeg_respects_metadata_flag() {
    let dir = TempDir::new("cli_png_meta_to_jpg");
    let in_path = dir.write_bytes(
        "meta.png",
        &sample_png_with_chunks(12, 12, &[("Author", "Alice")], &[], &[], None),
    );

    let out_keep = dir.child("keep.jpg");
    let keep = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_keep.to_str().unwrap(),
        "--metadata",
    ]);
    assert!(keep.status.success());
    let keep_jpeg = Jpeg::from_bytes(fs::read(&out_keep).unwrap().into()).unwrap();
    assert!(
        keep_jpeg.exif().is_some(),
        "JPEG output should preserve PNG metadata as EXIF when --metadata is set"
    );

    let out_strip = dir.child("strip.jpg");
    let strip = run_cli(&[
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_strip.to_str().unwrap(),
    ]);
    assert!(strip.status.success());
    let strip_jpeg = Jpeg::from_bytes(fs::read(&out_strip).unwrap().into()).unwrap();
    assert!(
        strip_jpeg.exif().is_none(),
        "JPEG output should not preserve metadata when --metadata is omitted"
    );
}

#[test]
fn cli_quiet_flag_suppresses_log_output_on_convert() {
    let dir = TempDir::new("cli_quiet");
    let in_path = dir.write_bytes("in.jpg", &sample_rgb_jpeg(8, 8));
    let out_before = dir.child("out1.png");
    let out_after = dir.child("out2.png");

    let res1 = run_cli(&[
        "-q",
        "convert",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_before.to_str().unwrap(),
    ]);
    assert!(res1.status.success());
    assert!(
        String::from_utf8_lossy(&res1.stdout).trim().is_empty(),
        "stdout should be empty with -q convert, got: {}",
        String::from_utf8_lossy(&res1.stdout)
    );

    let res2 = run_cli(&[
        "convert",
        "--quiet",
        "-i",
        in_path.to_str().unwrap(),
        "-o",
        out_after.to_str().unwrap(),
    ]);
    assert!(res2.status.success());
    assert!(
        String::from_utf8_lossy(&res2.stdout).trim().is_empty(),
        "stdout should be empty with convert --quiet, got: {}",
        String::from_utf8_lossy(&res2.stdout)
    );
}

#[test]
fn cli_report_supported_formats() {
    let dir = TempDir::new("cli_report");
    let json_path = dir.write_text("sample.json", r#"{"a":1,"b":"two"}"#);
    let yaml_path = dir.write_text("sample.yaml", "a: 1\nb: two\n");
    let jpg_path = dir.write_bytes(
        "sample.jpg",
        &sample_jpeg_with_exif(10, 8, &build_sample_exif_le()),
    );
    let png_path = dir.write_bytes(
        "sample.png",
        &sample_png_with_chunks(14, 10, &[("Title", "Demo")], &[], &[], None),
    );
    let webp_path = dir.write_bytes("sample.webp", &sample_webp(12, 10));

    let r_json = run_cli(&["report", "-i", json_path.to_str().unwrap()]);
    assert!(r_json.status.success());
    assert!(String::from_utf8_lossy(&r_json.stdout).contains("JSON Report"));

    let r_yaml = run_cli(&["report", "-i", yaml_path.to_str().unwrap()]);
    assert!(r_yaml.status.success());
    let yaml_out = String::from_utf8_lossy(&r_yaml.stdout);
    assert!(yaml_out.contains("YAML Report"));
    assert!(yaml_out.contains("Keys: 2"));

    let r_jpg = run_cli(&["report", "-i", jpg_path.to_str().unwrap(), "--metadata"]);
    assert!(r_jpg.status.success());
    let jpg_out = String::from_utf8_lossy(&r_jpg.stdout);
    assert!(jpg_out.contains("JPEG Report"));
    assert!(jpg_out.contains("10 pixels"));
    assert!(jpg_out.contains("8 pixels"));

    let r_png = run_cli(&["report", "-i", png_path.to_str().unwrap(), "--metadata"]);
    assert!(r_png.status.success());
    let png_out = String::from_utf8_lossy(&r_png.stdout);
    assert!(png_out.contains("PNG Report"));
    assert!(png_out.contains("14 pixels"));
    assert!(png_out.contains("10 pixels"));
    assert!(png_out.contains("Title"));

    let r_webp = run_cli(&["report", "-i", webp_path.to_str().unwrap()]);
    assert!(
        r_webp.status.success(),
        "report on webp should succeed, stderr={}",
        String::from_utf8_lossy(&r_webp.stderr)
    );
    let webp_out = String::from_utf8_lossy(&r_webp.stdout);
    assert!(webp_out.to_ascii_lowercase().contains("webp"));
    assert!(webp_out.contains("12"));
    assert!(webp_out.contains("10"));
}

#[test]
fn cli_error_cases_exit_nonzero() {
    let dir = TempDir::new("cli_errors");
    let missing = dir.child("does_not_exist.json");
    let bad_ext = dir.write_text("notes.txt", "hello");
    let no_ext = dir.write_text("noext", "hello");
    let bad_json = dir.write_text("corrupt.json", "{not valid json");
    let valid_json = dir.write_text("ok.json", r#"{"a":1}"#);

    assert!(!run_cli(&["report", "-i", missing.to_str().unwrap()]).status.success());
    assert!(!run_cli(&["report", "-i", bad_ext.to_str().unwrap()]).status.success());
    assert!(!run_cli(&["report", "-i", no_ext.to_str().unwrap()]).status.success());
    assert!(!run_cli(&["report", "-i", bad_json.to_str().unwrap()]).status.success());

    assert!(
        !run_cli(&[
            "convert",
            "-i",
            valid_json.to_str().unwrap(),
            "-o",
            dir.child("out.png").to_str().unwrap(),
        ])
        .status
        .success(),
        "incompatible json -> png conversion should fail"
    );

    assert!(
        !run_cli(&[
            "convert",
            "-i",
            bad_json.to_str().unwrap(),
            "-o",
            dir.child("out.yaml").to_str().unwrap(),
        ])
        .status
        .success(),
        "corrupt json -> yaml conversion should fail"
    );
}
