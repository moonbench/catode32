//! Back up, inspect and restore a catode32 save over USB.
//!
//! The save is the whole `nvs` flash partition (a ring of snapshots, each
//! with the pet and the world). Export and import copy that partition byte
//! for byte with espflash, so every snapshot and the device's built-in
//! recovery history come along. The file is the same format the desktop
//! simulator uses as `catode32-save.bin`.

mod espflash;
mod image;
mod partition;

use std::fs::{self, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

use espflash::{After, Espflash};
use partition::Entry;

const USAGE: &str = "\
Back up, inspect and restore a catode32 save over USB.

Usage:
  catode32-savetool export <file.bin> [--port PORT] [--force]
  catode32-savetool import <file.bin> [--port PORT] [--yes] [--force]
  catode32-savetool inspect <file.bin>

  export   Copy the device's save to <file.bin>. Refuses to overwrite an
           existing file unless --force.
  import   Replace the device's save with <file.bin>. The device's current
           save is first backed up to catode32-backup-<time>-before-import.bin.
           --yes skips the confirmation; --force allows an image this tool
           can't read a cat from.
  inspect  Show the cat, world and snapshots in a save image.

Exported files also work as the desktop simulator's catode32-save.bin.
Needs espflash (cargo install espflash).";

struct Args {
    cmd: String,
    file: String,
    port: Option<String>,
    yes: bool,
    force: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let mut positional = Vec::new();
    let mut a = Args { cmd: String::new(), file: String::new(), port: None, yes: false, force: false };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => return Err(String::new()),
            "-p" | "--port" => a.port = Some(it.next().ok_or("--port needs a value")?),
            "-y" | "--yes" => a.yes = true,
            "--force" => a.force = true,
            s if s.starts_with("--port=") => a.port = Some(s["--port=".len()..].to_string()),
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            _ => positional.push(arg),
        }
    }
    match positional.as_slice() {
        [cmd, file] => {
            a.cmd = cmd.clone();
            a.file = file.clone();
            Ok(a)
        }
        _ => Err("expected a command and a file".into()),
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("error: {e}\n");
            }
            eprintln!("{USAGE}");
            return if e.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(2) };
        }
    };
    let result = match args.cmd.as_str() {
        "inspect" => inspect(&args),
        "export" => export(&args),
        "import" => import(&args),
        other => Err(format!("unknown command {other:?}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn inspect(args: &Args) -> Result<(), String> {
    let bytes = fs::read(&args.file).map_err(|e| format!("couldn't read {}: {e}", args.file))?;
    image::check_size(&bytes)?;
    image::inspect(&bytes).print();
    Ok(())
}

/// Read the partition table and return the save partition.
fn find_save_partition(esp: &Espflash) -> Result<Entry, String> {
    println!("Reading the partition table...");
    let table = esp.read(partition::TABLE_ADDR, partition::TABLE_LEN, After::Stay)?;
    let entries = partition::parse(&table)?;
    let nvs = partition::find_nvs(&entries)
        .ok_or("the device has no nvs partition (is catode32 flashed on it?)")?
        .clone();
    println!("Save partition '{}' at {:#x}, {} bytes", nvs.label, nvs.offset, nvs.size);
    Ok(nvs)
}

fn export(args: &Args) -> Result<(), String> {
    if Path::new(&args.file).exists() && !args.force {
        return Err(format!("{} already exists (use --force to overwrite)", args.file));
    }
    println!(
        "The device will restart. Anything since its last save is lost, so save first\n\
         (Debug > Save, or Debug > Power > Reboot, which saves).\n"
    );
    let esp = Espflash::new(args.port.clone());
    let nvs = find_save_partition(&esp)?;
    println!("Reading the save...");
    let data = esp.read(nvs.offset, nvs.size, After::Boot)?;

    // Always keep the bytes, readable or not: backing up a save the
    // firmware can't read is exactly when a backup matters.
    write_file(&args.file, &data, args.force)?;
    println!("\nSaved {} bytes to {}\n", data.len(), args.file);
    image::inspect(&data).print();
    Ok(())
}

fn import(args: &Args) -> Result<(), String> {
    let data = fs::read(&args.file).map_err(|e| format!("couldn't read {}: {e}", args.file))?;
    image::check_size(&data)?;
    let incoming = image::inspect(&data);
    if !incoming.report.has_cat() && !args.force {
        incoming.print();
        return Err(format!(
            "{} has {}. Use --force to write it anyway.",
            args.file,
            incoming.describe()
        ));
    }

    let esp = Espflash::new(args.port.clone());
    let nvs = find_save_partition(&esp)?;
    if nvs.size as usize != data.len() {
        let _ = esp.reset();
        return Err(format!(
            "the device's save partition is {} bytes but {} is {} bytes",
            nvs.size,
            args.file,
            data.len()
        ));
    }

    // Never lose a cat: keep what's on the device before touching it.
    println!("Backing up the device's current save...");
    let current = match esp.read(nvs.offset, nvs.size, After::Stay) {
        Ok(c) => c,
        Err(e) => {
            let _ = esp.reset();
            return Err(format!("couldn't back up the device's save, nothing written: {e}"));
        }
    };
    let backup = match write_backup(&current) {
        Ok(path) => path,
        Err(e) => {
            let _ = esp.reset();
            return Err(format!("couldn't write the backup, nothing written: {e}"));
        }
    };
    let existing = image::inspect(&current);
    println!("Backed up to {backup}\n");

    if current == data {
        println!("The device already has this exact save; nothing to do.");
        return esp.reset();
    }

    println!("Replace {} with {}?", existing.describe(), incoming.describe());
    if !args.yes && !confirm()? {
        println!("Cancelled; the device is unchanged.");
        return esp.reset();
    }

    println!("Writing the save...");
    esp.write(nvs.offset, &data, After::Stay)?;
    println!("Verifying...");
    let back = esp.read(nvs.offset, nvs.size, After::Stay)?;
    if back != data {
        return Err(format!(
            "the save read back from the device doesn't match {}. The device is still in its \
             bootloader; re-run the import, or restore the backup {backup}",
            args.file
        ));
    }
    esp.reset()?;
    println!("\nDone: the device now has {}.", incoming.describe());
    Ok(())
}

/// Write a pre-import backup under a fresh name in the current directory,
/// never replacing an earlier backup.
fn write_backup(data: &[u8]) -> Result<String, String> {
    let stem = format!("catode32-backup-{}-before-import", unix_time());
    for n in 1..100 {
        let path = if n == 1 { format!("{stem}.bin") } else { format!("{stem}-{n}.bin") };
        if Path::new(&path).exists() {
            continue;
        }
        return write_file(&path, data, false).map(|()| path);
    }
    Err(format!("too many backups named {stem}*"))
}

fn write_file(path: &str, data: &[u8], overwrite: bool) -> Result<(), String> {
    let mut opts = OpenOptions::new();
    opts.write(true);
    if overwrite {
        opts.create(true).truncate(true);
    } else {
        opts.create_new(true);
    }
    let mut f = opts.open(path).map_err(|e| format!("couldn't create {path}: {e}"))?;
    f.write_all(data)
        .and_then(|()| f.sync_all())
        .map_err(|e| format!("couldn't write {path}: {e}"))
}

fn confirm() -> Result<bool, String> {
    print!("Type y to continue: ");
    io::stdout().flush().ok();
    let mut line = String::new();
    io::stdin()
        .lock()
        .read_line(&mut line)
        .map_err(|e| format!("couldn't read the answer: {e}"))?;
    Ok(matches!(line.trim().to_ascii_lowercase().as_str(), "y" | "yes"))
}

fn unix_time() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
