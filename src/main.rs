#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-pv — monitor data through a pipe.
//!
//! usage: sigmaos-pv [options] [file]
//!   file                 read FILE instead of stdin
//!   -N, --name NAME      label shown in the status line
//!   -s, --size BYTES     expected total (suffixes K/M/G/T allowed)
//!   -i, --interval MS    status refresh interval (default 200)
//!   -q, --quiet          suppress the status line
//!   -h, --help           show help
//!
//! Example: sigmaos-pv -s 1G disk.img | dd of=/dev/sdX bs=4M

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

use sigmaos_pv::{status_line, Progress};

const CHUNK: usize = 128 * 1024;

const USAGE: &str = "usage: sigmaos-pv [options] [file]\n\
         \n\
         options:\n\
         \x20 -N, --name NAME     status label (default: stdin or file name)\n\
         \x20 -s, --size BYTES    expected total size (K/M/G/T suffixes ok)\n\
         \x20 -i, --interval MS   status refresh ms (default 200)\n\
         \x20 -q, --quiet         no status output\n\
         \x20 -h, --help          this help";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn parse_size(s: &str) -> Result<u64, String> {
    let s = s.trim();
    let (num, mult) = match s.chars().last() {
        Some(c @ ('K' | 'k' | 'M' | 'm' | 'G' | 'g' | 'T' | 't')) => (
            &s[..s.len() - 1],
            match c.to_ascii_uppercase() {
                'K' => 1024u64,
                'M' => 1024u64.pow(2),
                'G' => 1024u64.pow(3),
                'T' => 1024u64.pow(4),
                _ => unreachable!(),
            },
        ),
        _ => (s, 1u64),
    };
    let base: f64 = num.parse().map_err(|_| format!("bad size: {s}"))?;
    Ok((base * mult as f64) as u64)
}

fn opt_value(args: &[String], shorts: &[&str], longs: &[&str]) -> Option<String> {
    for i in 0..args.len() {
        for f in shorts.iter().chain(longs.iter()) {
            if args[i] == *f {
                return args.get(i + 1).cloned();
            }
            if let Some(eq) = args[i].strip_prefix(&format!("{f}=")) {
                return Some(eq.to_string());
            }
        }
    }
    None
}

fn has_flag(args: &[String], shorts: &[&str], longs: &[&str]) -> bool {
    args.iter()
        .any(|a| shorts.contains(&a.as_str()) || longs.contains(&a.as_str()))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || has_flag(&args, &["-h"], &["--help"]) {
        help();
    }

    let name = opt_value(&args, &["-N"], &["--name"]);
    let size = match opt_value(&args, &["-s"], &["--size"]) {
        Some(s) => match parse_size(&s) {
            Ok(v) => Some(v),
            Err(e) => {
                eprintln!("sigmaos-pv: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let interval_ms: u64 = opt_value(&args, &["-i"], &["--interval"])
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let quiet = has_flag(&args, &["-q"], &["--quiet"]);

    // Positional: optional input file (first non-flag arg not consumed
    // as a flag value).
    let mut positional: Vec<&String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if ["-N", "--name", "-s", "--size", "-i", "--interval"].contains(&a.as_str()) {
            i += 2;
            continue;
        }
        if a.starts_with("-N=")
            || a.starts_with("--name=")
            || a.starts_with("-s=")
            || a.starts_with("--size=")
            || a.starts_with("-i=")
            || a.starts_with("--interval=")
        {
            i += 1;
            continue;
        }
        if a == "-q" || a == "--quiet" || a == "-h" || a == "--help" {
            i += 1;
            continue;
        }
        positional.push(a);
        i += 1;
    }
    if positional.len() > 1 {
        eprintln!("sigmaos-pv: too many arguments");
        return ExitCode::FAILURE;
    }

    // Open input: file arg or stdin.
    let mut input: Box<dyn Read> = match positional.first() {
        Some(path) => match File::open(path.as_str()) {
            Ok(f) => {
                if size.is_none() {
                    // auto-size from metadata
                    let _ = f.metadata().map(|m| m.len());
                }
                Box::new(f)
            }
            Err(e) => {
                eprintln!("sigmaos-pv: cannot open {}: {e}", path);
                return ExitCode::FAILURE;
            }
        },
        None => Box::new(io::stdin()),
    };

    // Effective total: explicit -s, else file size.
    let effective_size = size.or_else(|| {
        positional
            .first()
            .and_then(|p| std::fs::metadata(p.as_str()).ok())
            .map(|m| m.len())
    });

    let label = name.unwrap_or_else(|| {
        positional
            .first()
            .map(|p| p.to_string())
            .unwrap_or_else(|| "stdin".to_string())
    });

    let mut prog = Progress::new(label, effective_size);
    let mut out = io::stdout().lock();
    let mut buf = vec![0u8; CHUNK];
    let mut last_draw = std::time::Instant::now() - Duration::from_millis(interval_ms + 1);
    let mut draw = |prog: &Progress, force: bool, quiet: bool| {
        if quiet {
            return;
        }
        if force || last_draw.elapsed() >= Duration::from_millis(interval_ms) {
            eprint!("\r{}", status_line(prog));
            let _ = io::stderr().flush();
            last_draw = std::time::Instant::now();
        }
    };

    loop {
        match input.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if let Err(e) = out.write_all(&buf[..n]) {
                    eprintln!("\rsigmaos-pv: stdout write failed: {e}");
                    return ExitCode::FAILURE;
                }
                let _ = out.flush();
                prog.advance(n as u64);
                draw(&prog, false, quiet);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                eprintln!("\rsigmaos-pv: read failed: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    draw(&prog, true, quiet);
    if !quiet {
        eprintln!();
    }
    ExitCode::SUCCESS
}
