use pulldown_cmark::{
  Options,
  Parser,
  html
};

pub struct Markdown {
  enable_tables: bool,
  enable_footnotes: bool,
  enable_strikethrough: bool,
  enable_tasklists: bool,
  enable_heading_attributes: bool,
  enable_smart_punctuation: bool,
  enable_definition_list: bool,
  enable_gfm: bool,
}

impl Markdown {
  pub fn new() -> Self {
    Self {
      enable_tables: true,
      enable_footnotes: true,
      enable_strikethrough: true,
      enable_tasklists: true,
      enable_heading_attributes: true,
      enable_smart_punctuation: true,
      enable_definition_list: true,
      enable_gfm: true,
    }
  }

  pub fn parse(&self, content: String) -> String {
    let mut opts = Options::empty();

    if self.enable_tables {
      opts.insert(Options::ENABLE_TABLES);
    }

    if self.enable_footnotes {
      opts.insert(Options::ENABLE_FOOTNOTES);
    }

    if self.enable_strikethrough {
      opts.insert(Options::ENABLE_STRIKETHROUGH);
    }

    if self.enable_tasklists {
      opts.insert(Options::ENABLE_TASKLISTS);
    }

    if self.enable_heading_attributes {
      opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    }

    if self.enable_smart_punctuation {
      opts.insert(Options::ENABLE_SMART_PUNCTUATION);
    }

    if self.enable_definition_list {
      opts.insert(Options::ENABLE_DEFINITION_LIST);
    }

    if self.enable_gfm {
      opts.insert(Options::ENABLE_GFM);
    }

    let parser = Parser::new_ext(&content, opts);
    let mut html_output = String::new();
    html::push_html(&mut html_output, parser);

    html_output
  }
}
