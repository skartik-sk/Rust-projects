mod ast;
mod error;
mod lint;
mod parser;

pub use ast::{DuplicateKey, JsonMember, JsonValue};
pub use error::{JsonError, JsonErrorKind};
pub use lint::lint_duplicate_keys;
pub use parser::{Parser, parse_json};

#[cfg(test)]
mod tests;
