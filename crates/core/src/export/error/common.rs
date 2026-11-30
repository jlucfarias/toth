use std::{
  io,
  path::{
    Path,
    PathBuf,
  },
};

use thiserror::Error;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
  #[error("could not access `{}`", .path.display())]
  Io { path: PathBuf, source: io::Error },

  #[error("invalid cover image `{}`: {reason}", .path.display())]
  InvalidCover { path: PathBuf, reason: String },

  #[error("invalid titlepage template")]
  Template(#[from] upon::Error),

  #[error("could not generate the epub")]
  Epub(#[from] epub_builder::Error),
}

impl Error {
  pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
    Self::Io { path: path.into(), source }
  }

  pub(crate) fn invalid_cover(path: &Path, reason: impl Into<String>) -> Self {
    Self::InvalidCover { path: path.to_path_buf(), reason: reason.into() }
  }
}
