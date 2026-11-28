use atty::Stream;
use indicatif::{ProgressBar, ProgressStyle};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write},
    path::PathBuf,
};

use crate::{format_error, format_info};

pub fn read_file(file_path: &PathBuf, quiet: bool) -> Vec<u8> {
    let file =
        File::open(file_path).expect(format_error!("File path does not exist or inaccessible"));
    let mut reader = BufReader::new(file);
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer = [0u8; 8 * 1024];

    let pb = match std::fs::metadata(file_path) {
        Ok(meta) => {
            if !quiet && atty::is(Stream::Stdout) {
                let pb = ProgressBar::new(meta.len());
                let style = ProgressStyle::with_template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})").unwrap();
                pb.set_style(style);
                pb
            } else {
                ProgressBar::hidden()
            }
        }
        Err(_) => ProgressBar::hidden(),
    };

    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => {
                bytes.extend_from_slice(&buffer[..n]);
                pb.inc(n as u64);
            }
            Err(_) => break,
        }
    }

    pb.finish_and_clear();
    bytes
}

pub fn write_file(file_path: &PathBuf, content: Vec<u8>, quiet: bool) {
    let file = File::create(file_path).expect(format_error!("Could not open to output file"));
    let mut writer = BufWriter::new(file);
    let mut written = 0usize;
    let bytes = content.as_slice();

    let total = content.len() as u64;
    let pb = if !quiet && atty::is(Stream::Stdout) {
        let pb = ProgressBar::new(total);
        let style = ProgressStyle::with_template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})").unwrap();
        pb.set_style(style);
        pb
    } else {
        ProgressBar::hidden()
    };

    while written < content.len() {
        match writer.write(&bytes[written..]) {
            Ok(0) => break,
            Ok(n) => {
                written += n;
                pb.inc(n as u64);
            }
            Err(e) => panic!("{}", format_error!("Could not write to output file: {}", e)),
        }
    }

    writer
        .flush()
        .expect(format_error!("Could not write to output file!"));
    pb.finish_with_message(String::from(format_info!("Write complete")));
}
