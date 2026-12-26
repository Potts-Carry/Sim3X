// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;

const fn tile(x: u32) -> TileId {
    TileId { zoom: 11, x, y: 5 }
}

fn put_back(folder: &Path, x: u32, days: u64) {
    let path = folder.join(format!("11-{x}-5.{KEPT}"));
    let then = SystemTime::now() - Duration::from_secs(days * 24 * 3_600);
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(then).unwrap();
}

#[test]
fn what_was_not_used_for_longest_goes_and_nothing_of_others() {
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path();
    fs::write(folder.join("notes.txt"), [0; 5_000]).unwrap();
    let mut store = Store::with_most_blocking(folder.into(), 1_000);
    for x in 0..10 {
        store.keep_blocking(tile(x), &[1; 100]);
        put_back(folder, x, 20 - u64::from(x));
    }
    // It is used, and so is as good as new.
    assert_eq!(store.read_blocking(tile(0)), Some(vec![1; 100]));
    store.keep_blocking(tile(10), &[1; 100]);
    let is_here = |x| store.read_blocking(tile(x)).is_some();
    let here: Vec<u32> = (0..=10).filter(|x| is_here(*x)).collect();
    assert_eq!(here, [0, 5, 6, 7, 8, 9, 10]);
    assert!(folder.join("notes.txt").exists());
    assert_eq!(store.bytes, 700);
}

#[test]
fn the_limit_holds_for_what_was_there_before() {
    let folder = tempfile::tempdir().unwrap();
    let mut store = Store::with_most_blocking(folder.path().into(), 10_000);
    for x in 0..10 {
        store.keep_blocking(tile(x), &[1; 100]);
    }
    assert_eq!(
        Store::with_most_blocking(folder.path().into(), 10_000).bytes,
        1_000
    );
    assert_eq!(
        Store::with_most_blocking(folder.path().into(), 400).bytes,
        300
    );
}

#[test]
fn a_folder_that_cannot_be_is_no_end() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("file");
    fs::write(&file, "x").unwrap();
    let mut store = Store::open_blocking(file);
    store.keep_blocking(tile(1), &[1; 100]);
    assert_eq!(store.read_blocking(tile(1)), None);
    assert!(store.is_full);
}
