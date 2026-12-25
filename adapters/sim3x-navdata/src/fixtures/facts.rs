//! A file of the directory of airports.

use std::io::Write;

use flate2::{Compression, write::GzEncoder};

fn packed(text: &str) -> Vec<u8> {
    let mut packed = GzEncoder::new(Vec::new(), Compression::default());
    packed.write_all(text.as_bytes()).expect("it is in memory");
    packed.finish().expect("it is in memory")
}

/// A directory of `entries`, each an identifier and its JSON, with the JSON of the tables if
/// there are any.
pub(crate) fn airport_directory(entries: &[(&str, &str)], tables: Option<&str>) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    let mut member = |text: &str| {
        let packed = packed(text);
        body.extend(&packed);
        (body.len() - packed.len(), packed.len())
    };
    let airports: Vec<_> = entries
        .iter()
        .map(|(ident, entry)| {
            let (offset, length) = member(entry);
            serde_json::json!([ident, offset, length])
        })
        .collect();
    let mut index = serde_json::json!({ "effective": "2026/11/26", "airports": airports });
    if let Some(tables) = tables {
        index["tables"] = serde_json::json!(member(tables));
    }
    let index = index.to_string();
    let mut file = b"S3XADR01".to_vec();
    file.extend((index.len() as u32).to_le_bytes());
    file.extend(index.as_bytes());
    file.extend(body);
    file
}
