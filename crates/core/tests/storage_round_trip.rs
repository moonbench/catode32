//! Verifies the desktop storage backend (the file-backed partition image
//! `./catode32-save.bin`) is created by a save and removed by an erase.
//!
//! Runs the test inside a temp working directory so a real save file in
//! the repo root isn't clobbered. Single-test file so cargo runs it in
//! its own process. The static `FLASH_STORAGE` cell on firmware has no
//! desktop analogue, but cargo's per-binary process isolation keeps
//! multiple test files from racing on the same save files.

#![cfg(feature = "desktop")]

mod common;

use std::fs;

use catode32_core::{save, storage};
use common::{fresh, CwdGuard};

#[test]
fn save_creates_image_and_erase_removes_it() {
    let _g = CwdGuard::enter();
    storage::init();

    assert!(!storage::has_save(), "tmp dir should start clean");

    let mut ctx = fresh();
    assert!(save::save(&mut ctx), "save should succeed");
    assert!(storage::has_save(), "has_save should report the new snapshot");
    assert_eq!(
        fs::metadata(storage::IMAGE_PATH).expect("image").len(),
        6 * 4096,
        "the desktop image stands in for the 24 KB nvs partition"
    );

    assert!(storage::erase_all());
    assert!(!storage::has_save());

    // Erase on an already-clean slot is a success no-op.
    assert!(storage::erase_all());
}
