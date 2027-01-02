//! Verifies the desktop storage backend (the file-backed partition image
//! `./catode32-save.bin`) is created by a save and removed by an erase.
//! Also that nothing is touched until a save folder is named.

#![cfg(feature = "desktop")]

mod common;

use std::fs;

use catode32_core::{save, storage};
use common::{fresh, CwdGuard};

#[test]
fn save_creates_image_and_erase_removes_it() {
    let _g = CwdGuard::enter();

    assert!(!storage::has_save(), "tmp dir should start clean");

    let mut ctx = fresh();
    assert!(save::save(&mut ctx), "save should succeed");
    assert!(storage::has_save(), "has_save should report the new snapshot");
    assert_eq!(
        fs::metadata(storage::IMAGE_FILE).expect("image").len(),
        6 * 4096,
        "the desktop image stands in for the 24 KB nvs partition"
    );

    assert!(storage::erase_all());
    assert!(!storage::has_save());

    // Erase on an already-clean slot is a success no-op.
    assert!(storage::erase_all());
}

/// A test or tool started next to the player's save must not be able to
/// write to it: only naming the folder opens it.
#[test]
fn nothing_is_saved_until_a_folder_is_named() {
    let _g = CwdGuard::enter();
    storage::close();
    fs::write(storage::IMAGE_FILE, b"someone's cat").unwrap();
    let mut ctx = fresh();
    assert!(!save::save(&mut ctx));
    assert!(!storage::has_save());
    assert!(!storage::erase_all());
    assert_eq!(fs::read(storage::IMAGE_FILE).unwrap(), b"someone's cat");
}
