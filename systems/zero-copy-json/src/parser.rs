use crate::{JsonError, JsonErrorKind, JsonMember, JsonValue};

pub fn parse_json(input: &[u8]) -> Result<JsonValue<'_>, JsonError> {
    Parser::new(input).parse()
}

#[derive(Clone, Debug)]
pub struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
    depth_limit: usize,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a [u8]) -> Self {
        Self {
            input,
            pos: 0,
            depth_limit: 128,
        }
    }

    pub fn with_depth_limit(mut self, depth_limit: usize) -> Self {
        self.depth_limit = depth_limit;
        self
    }

    pub fn parse(mut self) -> Result<JsonValue<'a>, JsonError> {
        self.skip_ws();
        let value = self.parse_value(0)?;
        self.skip_ws();
        if self.pos != self.input.len() {
            return Err(self.error_at(
                self.pos,
                JsonErrorKind::TrailingCharacters,
                "expected end of JSON input",
            ));
        }
        Ok(value)
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.consume_literal(b"null")?;
                Ok(JsonValue::Null)
            }
            Some(b't') => {
                self.consume_literal(b"true")?;
                Ok(JsonValue::Bool(true))
            }
            Some(b'f') => {
                self.consume_literal(b"false")?;
                Ok(JsonValue::Bool(false))
            }
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth),
            Some(b'{') => self.parse_object(depth),
            Some(b'-' | b'0'..=b'9') => self.parse_number().map(JsonValue::Number),
            Some(_) => Err(self.error_at(
                self.pos,
                JsonErrorKind::UnexpectedToken,
                "expected a JSON value",
            )),
            None => Err(self.error_at(
                self.pos,
                JsonErrorKind::UnexpectedEof,
                "expected a JSON value",
            )),
        }
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        if depth >= self.depth_limit {
            return Err(self.error_at(
                self.pos,
                JsonErrorKind::DepthLimitExceeded,
                "JSON nesting depth exceeded configured limit",
            ));
        }
        self.expect_byte(b'[')?;
        self.skip_ws();

        let mut items = Vec::new();
        if self.try_consume(b']') {
            return Ok(JsonValue::Array(items));
        }

        loop {
            items.push(self.parse_value(depth + 1)?);
            self.skip_ws();
            if self.try_consume(b']') {
                break;
            }
            self.expect_byte(b',')?;
            self.skip_ws();
            if self.peek() == Some(b']') {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::UnexpectedToken,
                    "trailing commas are not valid JSON",
                ));
            }
        }

        Ok(JsonValue::Array(items))
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue<'a>, JsonError> {
        if depth >= self.depth_limit {
            return Err(self.error_at(
                self.pos,
                JsonErrorKind::DepthLimitExceeded,
                "JSON nesting depth exceeded configured limit",
            ));
        }
        self.expect_byte(b'{')?;
        self.skip_ws();

        let mut members = Vec::new();
        if self.try_consume(b'}') {
            return Ok(JsonValue::Object(members));
        }

        loop {
            if self.peek() != Some(b'"') {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::UnexpectedToken,
                    "object keys must be strings",
                ));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            self.expect_byte(b':')?;
            let value = self.parse_value(depth + 1)?;
            members.push(JsonMember { key, value });
            self.skip_ws();
            if self.try_consume(b'}') {
                break;
            }
            self.expect_byte(b',')?;
            self.skip_ws();
            if self.peek() == Some(b'}') {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::UnexpectedToken,
                    "trailing commas are not valid JSON",
                ));
            }
        }

        Ok(JsonValue::Object(members))
    }

    fn parse_string(&mut self) -> Result<&'a str, JsonError> {
        self.expect_byte(b'"')?;
        let start = self.pos;
        while let Some(byte) = self.peek() {
            match byte {
                b'"' => {
                    let end = self.pos;
                    self.pos += 1;
                    return std::str::from_utf8(&self.input[start..end]).map_err(|_| {
                        self.error_at(start, JsonErrorKind::InvalidString, "string is not UTF-8")
                    });
                }
                b'\\' => {
                    self.pos += 1;
                    self.validate_escape()?;
                }
                0x00..=0x1f => {
                    return Err(self.error_at(
                        self.pos,
                        JsonErrorKind::InvalidString,
                        "control character in string",
                    ));
                }
                _ => self.pos += 1,
            }
        }

        Err(self.error_at(
            self.pos,
            JsonErrorKind::UnexpectedEof,
            "unterminated string",
        ))
    }

    fn validate_escape(&mut self) -> Result<(), JsonError> {
        match self.peek() {
            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                self.pos += 1;
                Ok(())
            }
            Some(b'u') => {
                self.pos += 1;
                for _ in 0..4 {
                    match self.peek() {
                        Some(byte) if byte.is_ascii_hexdigit() => self.pos += 1,
                        Some(_) => {
                            return Err(self.error_at(
                                self.pos,
                                JsonErrorKind::InvalidEscape,
                                "unicode escape must contain four hex digits",
                            ));
                        }
                        None => {
                            return Err(self.error_at(
                                self.pos,
                                JsonErrorKind::UnexpectedEof,
                                "unterminated unicode escape",
                            ));
                        }
                    }
                }
                Ok(())
            }
            Some(_) => Err(self.error_at(
                self.pos,
                JsonErrorKind::InvalidEscape,
                "unsupported string escape",
            )),
            None => Err(self.error_at(
                self.pos,
                JsonErrorKind::UnexpectedEof,
                "unterminated string escape",
            )),
        }
    }

    fn parse_number(&mut self) -> Result<&'a str, JsonError> {
        let start = self.pos;
        if self.try_consume(b'-') && !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Err(self.error_at(self.pos, JsonErrorKind::InvalidNumber, "missing digit"));
        }

        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
                if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    return Err(self.error_at(
                        self.pos,
                        JsonErrorKind::InvalidNumber,
                        "leading zero is not allowed",
                    ));
                }
            }
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
            _ => {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::InvalidNumber,
                    "expected integer digits",
                ));
            }
        }

        if self.try_consume(b'.') {
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::InvalidNumber,
                    "fraction must contain at least one digit",
                ));
            }
            while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.pos += 1;
            }
        }

        if self.peek().is_some_and(|byte| matches!(byte, b'e' | b'E')) {
            self.pos += 1;
            if self.peek().is_some_and(|byte| matches!(byte, b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(self.error_at(
                    self.pos,
                    JsonErrorKind::InvalidNumber,
                    "exponent must contain at least one digit",
                ));
            }
            while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                self.pos += 1;
            }
        }

        std::str::from_utf8(&self.input[start..self.pos])
            .map_err(|_| self.error_at(start, JsonErrorKind::InvalidNumber, "number is not UTF-8"))
    }

    fn consume_literal(&mut self, literal: &[u8]) -> Result<(), JsonError> {
        if self.input[self.pos..].starts_with(literal) {
            self.pos += literal.len();
            Ok(())
        } else {
            Err(self.error_at(
                self.pos,
                JsonErrorKind::InvalidLiteral,
                "invalid JSON literal",
            ))
        }
    }

    fn expect_byte(&mut self, expected: u8) -> Result<(), JsonError> {
        match self.peek() {
            Some(byte) if byte == expected => {
                self.pos += 1;
                Ok(())
            }
            Some(_) => {
                Err(self.error_at(self.pos, JsonErrorKind::UnexpectedToken, "unexpected token"))
            }
            None => Err(self.error_at(
                self.pos,
                JsonErrorKind::UnexpectedEof,
                "unexpected end of JSON input",
            )),
        }
    }

    fn try_consume(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn skip_ws(&mut self) {
        while self
            .peek()
            .is_some_and(|byte| matches!(byte, b' ' | b'\n' | b'\r' | b'\t'))
        {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn error_at(&self, pos: usize, kind: JsonErrorKind, message: &str) -> JsonError {
        let (line, column) = line_column(self.input, pos);
        JsonError {
            kind,
            line,
            column,
            message: message.to_owned(),
        }
    }
}

pub(crate) fn line_column(input: &[u8], pos: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    for byte in input.iter().take(pos) {
        if *byte == b'\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}
