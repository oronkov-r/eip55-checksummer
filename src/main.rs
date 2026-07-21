use std::process::ExitCode;

use eip55::checksum;

const USAGE: &str = "\
eip55 - apply EIP-55 checksum casing to hex addresses

usage:
  eip55 <address>...
  eip55 --check <address>...
  eip55 --help
  eip55 --version

exit codes:
  0  every address was accepted
  1  an address was rejected or did not match its checksum
  2  the command line itself was wrong
";

fn main() -> ExitCode {
    let mut check_only = false;
    let mut addresses: Vec<String> = Vec::new();

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--version" | "-V" => {
                println!("eip55 {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--check" => check_only = true,
            other if other.starts_with('-') => {
                eprintln!("unknown flag: {other}");
                return ExitCode::from(2);
            }
            other => addresses.push(other.to_string()),
        }
    }

    if addresses.is_empty() {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }

    let mut failed = false;
    for address in &addresses {
        match checksum(address) {
            Ok(expected) => {
                if !check_only {
                    println!("{expected}");
                } else if address.trim() == expected {
                    println!("ok       {expected}");
                } else {
                    failed = true;
                    println!("mismatch {expected}");
                }
            }
            Err(err) => {
                failed = true;
                eprintln!("error: {err}");
            }
        }
    }

    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}
