use chrono::Local;
use std::fmt;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};

static QUIET: AtomicBool = AtomicBool::new(false);

pub enum LogLevel {
    Info,
    Warn,
    Error,
    Debug,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Info => "INFO",
            LogLevel::Warn => "WARN",
            LogLevel::Error => "ERROR",
            LogLevel::Debug => "DEBUG",
        }
    }
}

pub fn init(quiet: bool) {
    QUIET.store(quiet, Ordering::SeqCst);
}

pub fn is_quiet() -> bool {
    QUIET.load(Ordering::SeqCst)
}

pub fn log(level: LogLevel, args: fmt::Arguments) {
    if is_quiet() {
        return;
    }
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    // Single write to avoid interleaving
    let mut out = io::stdout();
    let _ = writeln!(out, "[{}] [{}] {}", ts, level.as_str(), args);
}

pub fn format_log(level: LogLevel, args: fmt::Arguments) -> String {
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    format!("[{}] [{}] {}", ts, level.as_str(), args)
}

// Logging macros
#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        $crate::cli::logger::log($crate::cli::logger::LogLevel::Info, format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        $crate::cli::logger::log($crate::cli::logger::LogLevel::Debug, format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        $crate::cli::logger::log($crate::cli::logger::LogLevel::Warn, format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        $crate::cli::logger::log($crate::cli::logger::LogLevel::Error, format_args!($($arg)*));
    };
}

// Macros to format log messages as strings
#[macro_export]
macro_rules! format_info {
    ($($arg:tt)*) => {
        $crate::cli::logger::format_log($crate::cli::logger::LogLevel::Info, format_args!($($arg)*)).as_str()
    };
}

#[macro_export]
macro_rules! format_debug {
    ($($arg:tt)*) => {
        $crate::cli::logger::format_log($crate::cli::logger::LogLevel::Debug, format_args!($($arg)*)).as_str()
    };
}

#[macro_export]
macro_rules! format_warn {
    ($($arg:tt)*) => {
        $crate::cli::logger::format_log($crate::cli::logger::LogLevel::Warn, format_args!($($arg)*)).as_str()
    };
}

#[macro_export]
macro_rules! format_error {
    ($($arg:tt)*) => {
        $crate::cli::logger::format_log($crate::cli::logger::LogLevel::Error, format_args!($($arg)*)).as_str()
    };
}
