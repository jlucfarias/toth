use epub_builder::{
  EpubBuilder,
  EpubContent,
  EpubVersion,
  ReferenceType,
  ZipLibrary,
};
use upon::Engine;
use std::{
  borrow::Cow,
  fs,
};

use crate::{
  Book,
  ExportError,
  content::Markdown,
};

const DEFAULT_TITLEPAGE_TEMPLATE: &str = include_str!("../../templates/pages/titlepage.xhtml");
const DEFAULT_FOREWORD_TEMPLATE: &str = include_str!("../../templates/pages/foreword.xhtml");

pub struct Epub {}

const SUPPORTED_COVER_FORMATS: &str = "PNG, JPEG or GIF";

impl Epub {
  pub(crate) fn new() -> Self {
    Self {}
  }

  fn add_metadata(builder: &mut EpubBuilder<ZipLibrary>, book: &Book) -> Result<(), ExportError> {
    builder
      .metadata("title", book.title())?
      .metadata("generator", "Toth Ebook Generator")?;

    if let Some(description) = book.description() {
      builder.add_description(description);
    }

    if let Some(publish_date) = book.publish_date() {
      builder.set_publication_date(publish_date);
    }

    for author in book.author() {
      builder.metadata("author", author)?;
    }

    for subject in book.subject() {
      builder.metadata("subject", subject)?;
    }

    for language in book.language() {
      builder.metadata("lang", language)?;
    }

    Ok(())
  }

  fn add_cover(builder: &mut EpubBuilder<ZipLibrary>, book: &Book) -> Result<(), ExportError> {
    let cover_path = book.root_path().join(book.cover_path());
    let cover_content = fs::read(&cover_path).map_err(|err| ExportError::io(&cover_path, err))?;
    let kind = infer::get(&cover_content).ok_or_else(|| {
      ExportError::invalid_cover(
        &cover_path,
        format!("not a recognized image file (expected {SUPPORTED_COVER_FORMATS})")
      )
    })?;
    let mime = match kind.mime_type() {
      mime @ ("image/png" | "image/jpeg" | "image/gif") => mime,
      other => return Err(ExportError::invalid_cover(
        &cover_path,
        format!("Unsupported cover format: {other} (expected {SUPPORTED_COVER_FORMATS})"),
      )),
    };

    builder.add_cover_image(
      format!("images/cover.{}", kind.extension()),
      cover_content.as_slice(),
      mime,
    )?;

    Ok(())
  }

  fn add_content(builder: &mut EpubBuilder<ZipLibrary>, book: &Book) -> Result<(), ExportError> {
    let mut engine = Engine::new();
    let epub_configs = book.epub_configs();

    if !epub_configs.ignore_titlepage() {
      let template_content: Cow<'static, str> = match epub_configs.titlepage_template() {
        Some(titlepage_template) => {
          let template_path = book.root_path().join(titlepage_template);
          let content = fs::read_to_string(&template_path).map_err(|err| ExportError::io(&template_path, err))?;

          Cow::Owned(content)
        },
        None => Cow::Borrowed(DEFAULT_TITLEPAGE_TEMPLATE),
      };

      engine.add_template("titlepage", template_content)?;

      let titlepage_name = epub_configs.titlepage_name().unwrap_or("Titlepage");
      let titlepage_context = upon::value! {
        lang: book.language().first(),
        titlepage_name: titlepage_name,
        title: book.title(),
        author: book.author().first(),
      };
      let result = engine.template("titlepage").render(&titlepage_context).to_string()?;

      let titlepage_path = epub_configs
        .titlepage_path()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or("text/titlepage.xhtml".to_string());

      builder.add_content(
        EpubContent::new(titlepage_path, result.as_bytes())
          .title(titlepage_name)
          .reftype(ReferenceType::TitlePage),
      )?;
    }

    for content in book.content() {
      if let Some(file) = content.file() {
        if file.file_prefix().is_some_and(|p| p == "foreword") {
          let foreword_template = DEFAULT_FOREWORD_TEMPLATE;

          engine.add_template("foreword", foreword_template)?;

          let foreword_path = book.root_path().join("src").join(file);
          let foreword_content = fs::read_to_string(&foreword_path).map_err(|err| ExportError::io(&foreword_path, err))?;
          let markdown_parser = Markdown::new();

          let foreword_variables = content.foreword_variables();
          let valediction = foreword_variables
            .map(|f| f.valediction())
            .filter(|s| !s.is_empty());
          let signature = foreword_variables
            .map(|f| f.signature())
            .filter(|s| !s.is_empty());

          let foreword_context = upon::value! {
            lang: book.language().first(),
            title: content.title(),
            forewordpage_name: "Foreword",
            content: markdown_parser.parse(foreword_content).trim_end(),
            valediction: valediction,
            signature: signature,
            has_footer: valediction.is_some() || signature.is_some(),
          };
          let result = engine.template("foreword").render(&foreword_context).to_string()?;

          builder.add_content(
            EpubContent::new("text/foreword.xhtml", result.as_bytes())
              .title("Foreword")
              .reftype(ReferenceType::Foreword)
          )?;
        }
      }
    }

    Ok(())
  }

  pub(crate) fn generate(&self, book: &Book) -> Result<Vec<u8>, ExportError> {
    let mut builder = EpubBuilder::new(ZipLibrary::new()?)?;
    builder.epub_version(EpubVersion::V30);

    Self::add_metadata(&mut builder, book)?;
    Self::add_cover(&mut builder, book)?;
    Self::add_content(&mut builder, book)?;

    let mut buffer = Vec::new();
    builder.generate(&mut buffer)?;

    Ok(buffer)
  }
}
