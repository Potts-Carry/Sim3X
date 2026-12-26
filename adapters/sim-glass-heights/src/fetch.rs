// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! How a tile comes over the network.

use std::error::Error;
use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, StatusCode};
use tokio::runtime::{Builder, Runtime};

/// What the server is told is asking: the program, and nothing about who runs it.
const CLIENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
/// How long a connection may take.
const CONNECTS: Duration = Duration::from_secs(10);
/// How long a whole answer may take.
const ANSWERS: Duration = Duration::from_secs(20);
/// No tile is larger than this, bytes: its pixels alone are three quarters of it.
pub(crate) const MOST_BYTES: usize = 256 * 1024;

/// Why a tile did not come.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    /// The server cannot be reached, or broke off.
    #[error("the server cannot be reached")]
    Unreachable(#[source] Box<dyn Error + Send + Sync>),
    /// The server answered with something else.
    #[error("the server answered with status {0}")]
    Refused(u16),
    /// The answer is larger than any tile.
    #[error("the answer is larger than any tile")]
    TooLarge,
    /// This computer has no means to ask with.
    #[error("no client for the network")]
    NoClient(#[source] Box<dyn Error + Send + Sync>),
}

/// Gets tiles from a server. It is only ever asked for one at a time.
pub trait Fetch: Send {
    /// What is at `address`, or `None` when the server says that there is nothing.
    ///
    /// # Errors
    ///
    /// When it is not known what is there. It is asked for again, later and later each time.
    fn fetch_blocking(&mut self, address: &str) -> Result<Option<Vec<u8>>, FetchError>;
}

/// The network. It asks over HTTPS alone, and follows no answer to another place.
#[derive(Debug)]
pub struct Https {
    client: Client,
    runtime: Runtime,
}

impl Https {
    /// A client that has asked for nothing yet.
    ///
    /// # Errors
    ///
    /// When this computer has no means to ask with.
    pub fn new() -> Result<Self, FetchError> {
        let runtime = Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| FetchError::NoClient(error.into()))?;
        let client = Client::builder()
            .user_agent(CLIENT)
            .https_only(true)
            .redirect(Policy::none())
            .connect_timeout(CONNECTS)
            .timeout(ANSWERS)
            .build()
            .map_err(|error| FetchError::NoClient(error.into()))?;
        Ok(Self { client, runtime })
    }
}

impl Fetch for Https {
    fn fetch_blocking(&mut self, address: &str) -> Result<Option<Vec<u8>>, FetchError> {
        self.runtime.block_on(fetch(&self.client, address))
    }
}

async fn fetch(client: &Client, address: &str) -> Result<Option<Vec<u8>>, FetchError> {
    let broke_off = |error: reqwest::Error| FetchError::Unreachable(error.into());
    let mut answer = client.get(address).send().await.map_err(broke_off)?;
    match answer.status() {
        StatusCode::OK => {}
        StatusCode::NOT_FOUND => return Ok(None),
        other => return Err(FetchError::Refused(other.as_u16())),
    }
    let mut bytes = Vec::new();
    while let Some(part) = answer.chunk().await.map_err(broke_off)? {
        if bytes.len() + part.len() > MOST_BYTES {
            return Err(FetchError::TooLarge);
        }
        bytes.extend_from_slice(&part);
    }
    Ok(Some(bytes))
}
