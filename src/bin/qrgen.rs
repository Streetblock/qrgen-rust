use std::env;
use std::process;

use qrgen_core::{ByteEncoding, ErrorCorrectionLevel, QrMode, QrOptions, encode_text_qr};

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        eprintln!();
        print_usage();
        process::exit(2);
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let mut options = QrOptions::default();
    let mut quiet_zone = 2usize;
    let mut invert = false;
    let mut text_parts = Vec::new();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                process::exit(0);
            }
            "--ecl" => {
                options.error_correction_level = parse_ecl(&take_value(&mut args, "--ecl")?)?;
            }
            "--mode" => {
                options.mode = parse_mode(&take_value(&mut args, "--mode")?)?;
            }
            "--encoding" => {
                options.encoding = parse_encoding(&take_value(&mut args, "--encoding")?)?;
            }
            "--min-version" => {
                options.min_version = parse_u8(&take_value(&mut args, "--min-version")?)?;
            }
            "--max-version" => {
                options.max_version = parse_u8(&take_value(&mut args, "--max-version")?)?;
            }
            "--mask" => {
                options.mask = Some(parse_u8(&take_value(&mut args, "--mask")?)?);
            }
            "--no-eci" => {
                options.eci = false;
            }
            "--quiet-zone" => {
                quiet_zone = take_value(&mut args, "--quiet-zone")?
                    .parse()
                    .map_err(|_| "quiet zone must be a non-negative integer".to_string())?;
            }
            "--invert" => {
                invert = true;
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option: {arg}")),
            _ => text_parts.push(arg),
        }
    }

    if text_parts.is_empty() {
        return Err("missing text payload".to_string());
    }

    let text = text_parts.join(" ");
    let qr = encode_text_qr(&text, options).map_err(|error| error.to_string())?;
    eprintln!(
        "version {}, size {}x{}, ecl {:?}",
        qr.version, qr.size, qr.size, qr.error_correction_level
    );
    print_terminal_qr(&qr, quiet_zone, invert);
    Ok(())
}

fn print_terminal_qr(qr: &qrgen_core::QrCode, quiet_zone: usize, invert: bool) {
    let total = qr.size + quiet_zone * 2;
    let dark = if invert { "  " } else { "\u{2588}\u{2588}" };
    let light = if invert { "\u{2588}\u{2588}" } else { "  " };

    for y in 0..total {
        for x in 0..total {
            let in_qr = x >= quiet_zone
                && y >= quiet_zone
                && x < quiet_zone + qr.size
                && y < quiet_zone + qr.size;
            let module = in_qr && qr.module(x - quiet_zone, y - quiet_zone).unwrap_or(false);
            print!("{}", if module { dark } else { light });
        }
        println!();
    }
}

fn take_value(args: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    args.next()
        .ok_or_else(|| format!("{flag} requires a value"))
}

fn parse_ecl(value: &str) -> Result<ErrorCorrectionLevel, String> {
    match value.to_ascii_uppercase().as_str() {
        "L" => Ok(ErrorCorrectionLevel::L),
        "M" => Ok(ErrorCorrectionLevel::M),
        "Q" => Ok(ErrorCorrectionLevel::Q),
        "H" => Ok(ErrorCorrectionLevel::H),
        _ => Err("error correction level must be L, M, Q, or H".to_string()),
    }
}

fn parse_mode(value: &str) -> Result<QrMode, String> {
    match value.to_ascii_lowercase().as_str() {
        "auto" => Ok(QrMode::Auto),
        "numeric" => Ok(QrMode::Numeric),
        "alphanumeric" => Ok(QrMode::Alphanumeric),
        "byte" => Ok(QrMode::Byte),
        _ => Err("mode must be auto, numeric, alphanumeric, or byte".to_string()),
    }
}

fn parse_encoding(value: &str) -> Result<ByteEncoding, String> {
    match value.to_ascii_lowercase().replace('_', "-").as_str() {
        "utf-8" | "utf8" => Ok(ByteEncoding::Utf8),
        "iso-8859-1" | "iso8859-1" | "latin1" | "latin-1" => Ok(ByteEncoding::Iso8859_1),
        "windows-1252" | "windows1252" | "cp1252" => Ok(ByteEncoding::Windows1252),
        _ => Err("encoding must be utf-8, iso-8859-1, or windows-1252".to_string()),
    }
}

fn parse_u8(value: &str) -> Result<u8, String> {
    value
        .parse()
        .map_err(|_| format!("expected integer, got {value:?}"))
}

fn print_usage() {
    eprintln!(
        "Usage: qrgen [options] <text>

Options:
  --ecl L|M|Q|H             Error correction level (default: Q)
  --mode auto|numeric|alphanumeric|byte
                            Encoding mode (default: auto)
  --encoding utf-8|iso-8859-1|windows-1252
                            Byte mode encoding (default: utf-8)
  --no-eci                  Do not emit ECI segments for byte encodings
  --min-version N           Minimum QR version 1..40
  --max-version N           Maximum QR version 1..40
  --mask N                  Force mask pattern 0..7
  --quiet-zone N            Terminal quiet zone in modules (default: 2)
  --invert                  Invert terminal colors
  -h, --help                Show this help

Examples:
  cargo run --bin qrgen -- \"HELLO 123\"
  cargo run --bin qrgen -- --mode byte --encoding iso-8859-1 \"ÄÄÄ\"
"
    );
}
