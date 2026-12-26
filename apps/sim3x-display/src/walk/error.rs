//! Why a walk could not be made.

use std::path::{Path, PathBuf};

/// Why a walk could not be made.
#[derive(Debug, thiserror::Error)]
pub enum WalkError {
    /// The lettering could not be read.
    #[error("the display could not be made")]
    Glass(#[from] sim_glass::GlassError),
    /// Nobody answered at the address.
    #[error("no simulator to walk in: {0}")]
    NoAnswer(String),
    /// The simulator went away.
    #[error("the simulator is gone")]
    Lost,
    /// The display has no power, so there is nothing to press.
    #[error("the display in the simulator is dark")]
    Dark,
    /// The aircraft is not parked.
    #[error("the aircraft moves: nobody walks through the menus of a flight in progress")]
    Moving,
    /// Something was changed that did not go back.
    #[error("not put back: {0}")]
    NotPutBack(String),
    /// A file could not be read or written.
    #[error("{path} cannot be read or written")]
    File {
        /// Which.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// The settings of before cannot be read or written.
    #[error("the settings of before cannot be read or written")]
    Settings(#[from] postcard::Error),
    /// A table lacks a column.
    #[error("{path} has no column named {column}")]
    Column {
        /// Which table.
        path: PathBuf,
        /// Which column.
        column: &'static str,
    },
    /// The graphics processor cannot be used.
    #[error("the graphics processor cannot be used")]
    Gpu(#[from] sim_render::RenderError),
    /// A frame could not be drawn.
    #[error("a frame could not be drawn")]
    View(#[from] sim_glass_view::GlassViewError),
    /// A picture could not be written.
    #[error("a picture could not be written")]
    Picture(#[from] image::ImageError),
}

impl WalkError {
    /// What went wrong with the file or folder at `path`.
    pub(super) fn file(path: &Path) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.to_owned();
        move |source| Self::File { path, source }
    }
}
