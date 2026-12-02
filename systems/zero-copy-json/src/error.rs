use std::{error::Error, fmt};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct JsonError {
    pub kind: JsonErrorKind,
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?} at {}:{}: {}",
            self.kind, self.line, self.column, self.message
        )
    }
}

impl Error for JsonError {}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JsonErrorKind {
    UnexpectedEof,
    UnexpectedToken,
    InvalidLiteral,
    InvalidNumber,
    InvalidString,
    InvalidEscape,
    TrailingCharacters,
    DepthLimitExceeded,
}
