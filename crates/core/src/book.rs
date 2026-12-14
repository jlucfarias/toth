use chrono::{
  DateTime,
  Utc,
};
use std::{
  path::{
    Path,
    PathBuf,
  }
};
use serde::Deserialize;

use crate::{
  CommonError,
  ExportFormat,
  export::epub::Epub,
  utils::serde::{
    date_or_datetime,
    single_or_vec,
  },
};

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct EpubConfig {
  ignore_titlepage: bool,
  titlepage_template: Option<PathBuf>,
  titlepage_name: Option<String>,
  titlepage_path: Option<PathBuf>,
}

impl EpubConfig {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn ignore_titlepage(&self) -> bool {
    self.ignore_titlepage
  }

  pub fn titlepage_template(&self) -> Option<&Path> {
    self.titlepage_template.as_deref()
  }

  pub fn titlepage_name(&self) -> Option<&str> {
    self.titlepage_name.as_deref()
  }

  pub fn titlepage_path(&self) -> Option<&Path> {
    self.titlepage_path.as_deref()
  }
}

#[derive(Debug, Deserialize, Default)]
#[serde(default)]
pub struct Foreword {
  valediction: String,
  signature: String,
}

impl Foreword {
  pub fn valediction(&self) -> &str {
    &self.valediction
  }

  pub fn signature(&self) -> &str {
    &self.signature
  }
}

#[derive(Debug, Deserialize, Default)]
pub struct ContentItem {
  title: String,
  file: Option<PathBuf>,
  foreword_variables: Option<Foreword>,
}

impl ContentItem {
  pub fn title(&self) -> &str {
    &self.title
  }

  pub fn file(&self) -> Option<&PathBuf> {
    self.file.as_ref()
  }

  pub fn foreword_variables(&self) -> Option<&Foreword> {
    self.foreword_variables.as_ref()
  }
}

#[derive(Debug, Deserialize)]
pub struct Book {
  title: String,
  description: Option<String>,
  cover_path: PathBuf,
  content: Vec<ContentItem>,

  #[serde(deserialize_with = "single_or_vec")]
  author: Vec<String>,
  #[serde(deserialize_with = "single_or_vec")]
  subject: Vec<String>,
  #[serde(deserialize_with = "single_or_vec")]
  language: Vec<String>,

  #[serde(default, deserialize_with = "date_or_datetime")]
  publish_date: Option<DateTime<Utc>>,

  #[serde(default)]
  epub: EpubConfig,

  #[serde(skip)]
  root_path: PathBuf,
}

impl Book {
  pub fn new(toml_content: &str, path: &Path) -> Result<Self, CommonError> {
    let mut book: Book = toml::from_str(toml_content)?;
    book.root_path = path.to_path_buf();

    Ok(book)
  }

  pub fn title(&self) -> &str {
    &self.title
  }

  pub fn description(&self) -> &Option<String> {
    &self.description
  }

  pub fn author(&self) -> &Vec<String> {
    &self.author
  }

  pub fn subject(&self) -> &Vec<String> {
    &self.subject
  }

  pub fn language(&self) -> &Vec<String> {
    &self.language
  }

  pub fn publish_date(&self) -> Option<DateTime<Utc>> {
    self.publish_date
  }

  pub fn root_path(&self) -> &Path {
    &self.root_path
  }

  pub fn cover_path(&self) -> &Path {
    &self.cover_path
  }

  pub fn epub_configs(&self) -> &EpubConfig {
    &self.epub
  }

  pub fn content(&self) -> &Vec<ContentItem> {
    &self.content
  }

  pub fn export(&self, format: ExportFormat) -> Result<Vec<u8>, CommonError> {
    match format {
      ExportFormat::Epub => Ok(Epub::new().generate(self)?),
    }
  }
}
