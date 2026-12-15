//! Thin wrapper over the `espflash` CLI. Every command talks to the chip's
//! ROM bootloader, so the firmware isn't running (and can't write the save)
//! while we read or write flash.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

/// What the chip does after an espflash command.
#[derive(Clone, Copy)]
pub enum After {
    /// Reboot into the firmware.
    Boot,
    /// Stay in the bootloader, for a follow-up command.
    Stay,
}

impl After {
    fn arg(self) -> &'static str {
        match self {
            After::Boot => "hard-reset",
            After::Stay => "no-reset",
        }
    }
}

pub struct Espflash {
    bin: String,
    port: Option<String>,
}

impl Espflash {
    /// Uses `$ESPFLASH` if set, else `espflash` from PATH.
    pub fn new(port: Option<String>) -> Self {
        let bin = std::env::var("ESPFLASH").unwrap_or_else(|_| "espflash".into());
        Self { bin, port }
    }

    fn run(&self, sub: &str, after: Option<After>, args: &[&str]) -> Result<(), String> {
        let mut cmd = Command::new(&self.bin);
        cmd.arg(sub).env("ESPFLASH_SKIP_UPDATE_CHECK", "true");
        if let Some(port) = &self.port {
            cmd.args(["--port", port]);
        }
        if let Some(after) = after {
            cmd.args(["--after", after.arg()]);
        }
        cmd.args(args);
        // stdio is inherited: espflash shows progress, and may ask which
        // serial port to use.
        match cmd.status() {
            Ok(s) if s.success() => Ok(()),
            Ok(s) => Err(format!("espflash {sub} failed ({s})")),
            Err(e) if e.kind() == ErrorKind::NotFound => Err(format!(
                "`{}` not found. Install it with `cargo install espflash`, or set ESPFLASH to its path.",
                self.bin
            )),
            Err(e) => Err(format!("couldn't run {}: {e}", self.bin)),
        }
    }

    /// Read `size` bytes of flash from `addr`.
    pub fn read(&self, addr: u32, size: u32, after: After) -> Result<Vec<u8>, String> {
        let tmp = TempFile::new();
        self.run(
            "read-flash",
            Some(after),
            &[&hex(addr), &hex(size), &tmp.path.to_string_lossy()],
        )?;
        let data = fs::read(&tmp.path).map_err(|e| format!("couldn't read espflash output: {e}"))?;
        if data.len() != size as usize {
            return Err(format!("espflash read {} bytes, expected {size}", data.len()));
        }
        Ok(data)
    }

    /// Write `data` to flash at `addr`.
    pub fn write(&self, addr: u32, data: &[u8], after: After) -> Result<(), String> {
        let tmp = TempFile::new();
        fs::write(&tmp.path, data).map_err(|e| format!("couldn't write temp file: {e}"))?;
        self.run("write-bin", Some(after), &[&hex(addr), &tmp.path.to_string_lossy()])
    }

    /// Reboot the chip into the firmware.
    pub fn reset(&self) -> Result<(), String> {
        self.run("reset", None, &[])
    }
}

fn hex(v: u32) -> String {
    format!("{v:#x}")
}

/// A scratch file in the system temp dir, removed on drop.
struct TempFile {
    path: PathBuf,
}

impl TempFile {
    fn new() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "catode32-savetool-{}-{}.bin",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        );
        Self { path: std::env::temp_dir().join(name) }
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        if Path::new(&self.path).exists() {
            let _ = fs::remove_file(&self.path);
        }
    }
}
