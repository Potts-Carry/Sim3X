//! A made-up folder of packages.

use std::collections::BTreeMap;

use super::*;
use crate::package::{DISPLAY, NAME, PackageError, naming, write_into};

fn put(folder: &Path, path: &str, text: &str) {
    let path = folder.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn plugin(display: &str) -> String {
    format!("<Plugins><Plugin target=\"{display}\">coui://html_ui/x.js</Plugin></Plugins>")
}

/// Every file under `folder` with what is in it, and every folder.
fn all(folder: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut found = BTreeMap::new();
    for path in entries(folder) {
        if path.is_dir() {
            found.extend(all(&path));
            found.insert(path, None);
        } else {
            let bytes = fs::read(&path).unwrap();
            found.insert(path, Some(bytes));
        }
    }
    found
}

#[test]
fn a_display_that_another_package_covers_is_left_to_it() {
    let loosely = DISPLAY.folder.to_uppercase().replace('/', "\\");
    for claim in [
        format!("{}\n", DISPLAY.folder),
        format!("html_ui/other\r\n{loosely}\\\r\n"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path();
        put(folder, "another-panel/covers-displays.txt", &claim);
        let before = all(folder);
        let error = write_into(folder).unwrap_err();
        let PackageError::Taken { package, .. } = &error else {
            panic!("{error}");
        };
        assert_eq!(package, "another-panel");
        assert!(error.to_string().contains("another-panel"), "{error}");
        assert_eq!(all(folder), before, "nothing is written or changed");
    }
}

#[test]
fn packages_that_only_name_the_display_are_told_of_and_left_as_they_are() {
    let folder = tempfile::tempdir().unwrap();
    let folder = folder.path();
    let xml = plugin(DISPLAY.name);
    put(folder, "charts/html_ui/Plugins/charts.xml", &xml);
    put(folder, "page/layout.json", "{}");
    put(
        folder,
        &format!("page/{}/p.html", DISPLAY.folder),
        "<html></html>",
    );
    // These have nothing to do with it, or say what they cover.
    put(
        folder,
        "maps/html_ui/Plugins/m.xml",
        &plugin("AS1000v2_MFD"),
    );
    put(folder, "old/html_ui/Plugins/o.xml", &plugin("AS1000_PFD"));
    put(folder, "second/html_ui/Plugins/s.xml", &xml);
    put(folder, "second/covers-displays.txt", "html_ui/other\n");
    put(folder, "a file.txt", DISPLAY.name);
    // A list that cannot be read is none.
    put(folder, "torn/html_ui/Plugins/t.xml", &xml);
    fs::write(folder.join("torn/covers-displays.txt"), [0xFF, 0xFE]).unwrap();
    let before = all(folder);
    assert_eq!(naming(folder), ["charts", "page", "torn"]);
    let package = write_into(folder).unwrap();
    let mut after = all(folder);
    after.retain(|path, _| !path.starts_with(&package));
    assert_eq!(after, before);
}

#[test]
fn our_own_package_says_what_it_covers() {
    let folder = tempfile::tempdir().unwrap();
    let package = write_into(folder.path()).unwrap();
    assert_eq!(write_into(folder.path()).unwrap(), package, "once more");
    let claim = fs::read_to_string(package.join(CLAIM)).unwrap();
    assert_eq!(claim, format!("{}\n", DISPLAY.folder));
    assert_eq!(claim, claim.to_lowercase());
    let found = find(folder.path(), "another-panel", DISPLAY);
    assert_eq!(found.covering, [NAME]);
}
