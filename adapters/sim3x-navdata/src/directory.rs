//! A directory of airports: hours, services, runways and remarks.
//!
//! `scripts/build-airport-directory.py` compiles it from the tables the FAA publishes, and
//! says how the file is laid out.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::io::Read;
use std::ops::Range;

use flate2::read::GzDecoder;
use serde::Deserialize;
use sim3x_avionics::navdata::{DirectoryEntry, Edition, Holds};

use crate::editions::{self, coverage};
use crate::error::NavDataError;
use crate::published::Published;

const MAGIC: &[u8; 8] = b"S3XADR01";
/// No entry is near this large, bytes.
const MOST_UNPACKED: u64 = 1 << 20;
/// Nor are the tables near this large, bytes.
const MOST_TABLES: u64 = 1 << 25;

/// The directory of a file.
#[derive(Clone)]
pub(crate) struct Directory {
    bytes: Vec<u8>,
    entries: BTreeMap<String, Range<usize>>,
    effective: String,
    published: Option<Published>,
}

#[derive(Deserialize)]
struct Index {
    /// The first day it is effective, `2026/11/26`.
    effective: String,
    /// Identifier, place after the index and length of each airport's entry.
    airports: Vec<(String, usize, usize)>,
    /// Place and length of the tables, which a file may do without.
    tables: Option<(usize, usize)>,
}

fn unpacked(packed: &[u8], most: u64) -> std::io::Result<Vec<u8>> {
    let mut whole = Vec::new();
    GzDecoder::new(packed).take(most).read_to_end(&mut whole)?;
    Ok(whole)
}

fn tables(packed: Option<&[u8]>) -> Result<Published, NavDataError> {
    let packed = packed.ok_or_else(|| damaged("the tables are cut short".to_owned()))?;
    let whole = unpacked(packed, MOST_TABLES);
    let whole = whole.map_err(|error| damaged(format!("tables: {error}")))?;
    Published::read(&whole).map_err(|error| damaged(format!("tables: {error}")))
}

fn damaged(detail: String) -> NavDataError {
    NavDataError::AirportDirectory { detail }
}

impl Directory {
    pub(crate) fn read(bytes: Vec<u8>) -> Result<Self, NavDataError> {
        let body = bytes.strip_prefix(MAGIC);
        let body = body.ok_or_else(|| damaged("it does not start as one".to_owned()))?;
        let short = || damaged("the index is cut short".to_owned());
        let (length, body) = body.split_first_chunk::<4>().ok_or_else(short)?;
        let length = u32::from_le_bytes(*length) as usize;
        let (index, body) = body.split_at_checked(length).ok_or_else(short)?;
        let index: Index =
            serde_json::from_slice(index).map_err(|error| damaged(format!("index: {error}")))?;
        let start = bytes.len() - body.len();
        let mut entries = BTreeMap::new();
        for (ident, offset, length) in index.airports {
            let end = offset.saturating_add(length);
            if end > body.len() {
                return Err(damaged(format!("the entry of {ident} is cut short")));
            }
            entries.insert(ident, start + offset..start + end);
        }
        let published = index
            .tables
            .map(|(offset, length)| tables(body.get(offset..offset.saturating_add(length))));
        Ok(Self {
            published: published.transpose()?,
            entries,
            effective: index.effective,
            bytes,
        })
    }

    /// What the tables of the same day say.
    pub(crate) const fn published(&self) -> Option<&Published> {
        self.published.as_ref()
    }

    /// Its edition, where the manifest it came with names the cycle `beside`.
    pub(crate) fn edition(&self, beside: Option<&str>) -> Edition {
        let day = editions::month_first(&self.effective);
        editions::of_issue(coverage::DIRECTORY, &day, beside).holding(Holds::Directory)
    }

    /// The entry of the airport `ident`. One that cannot be read is left out.
    pub(crate) fn entry(&self, ident: &str) -> Option<DirectoryEntry> {
        let packed = self.bytes.get(self.entries.get(ident)?.clone())?;
        let entry = unpacked(packed, MOST_UNPACKED).map_err(|e| e.to_string());
        let read =
            entry.and_then(|entry| serde_json::from_slice(&entry).map_err(|e| e.to_string()));
        read.inspect_err(|error| tracing::warn!(error, ident, "a directory entry is left out"))
            .ok()
    }
}
