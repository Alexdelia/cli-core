mod ansi;
#[cfg(test)]
mod ansi_test;
mod line;
mod markup;
#[cfg(test)]
mod markup_test;
mod paint;
#[cfg(test)]
mod paint_test;
mod plain;
mod plain_text;
#[cfg(test)]
mod plain_text_test;

pub use ansi::Ansi;
pub use line::Serializer;
pub use markup::Markup;
pub use plain::Plain;
pub(crate) use plain_text::plain_text;
