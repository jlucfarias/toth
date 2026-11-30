use std::{
  io,
  path::{
    PathBuf,
  },
};
use thiserror::Error;

use crate::export::error::common::Error as ExportError;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
  #[error("invalid book configuration")]
  Config(#[from] toml::de::Error),

  #[error("could not access `{}`", .path.display())]
  Io { path: PathBuf, source: io::Error },

  #[error(transparent)]
  Export(#[from] ExportError),
}

impl Error {
  pub fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
    Self::Io { path: path.into(), source }
  }
}
