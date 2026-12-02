//! ============================================================================
//!  temp.rs — REFERENCE FILE for writing src/lexer.rs
//! ============================================================================
//!  This file is NOT part of the crate. It sits outside src/ and no `mod`
//!  declares it, so cargo never compiles it. Use it only to check yourself
//!  while you write src/lexer.rs by hand. Delete it when you're done.
//!
//!  THE MENTAL MODEL (why there are no nested loops anywhere):
//!
//!      pos = 0
//!      while pos < input.len():
//!          token = next_token(&input[pos..])   // scan ONE token off the front
//!          pos += token_len(&token)            // bytes it consumed
//!          push token
//!
//!  That is the ONLY loop in lex(). Every "scan a run of X" loop you were
//!  tempted to write becomes a call to the one shared helper `take_while`,
//!  or a std method: find / strip_prefix / starts_with. Dispatch stays flat.
//!
//!  BUILD ORDER — write the chunks in this order, they depend top-down:
//!    1. Token enum (you already have it) + the `text()` method
//!    2. take_while helper            (kills most loops)
//!    3. string_end helper            (the one honest loop: '' escapes)
//!    4. small predicate fns          (is_word_start / is_operator_char)
//!    5. next_token                   (the dispatch table)
//!    6. lex + token_len + render     (the single loop + join)
//!    7. tests                        (prove lex+render == input)
//!
//!  DISPATCH ORDER RULES (get these wrong and tokens break):
//!    - `--` and `/*` checks BEFORE the operator arms (else `-` and `/` eat them)
//!    - two-char operators BEFORE single-char ones (else `<=` lexes as `<`,`=`)
//!    - everything else goes through the match on the first char, top to bottom
//!
//!  THE INVARIANT your whole design must keep:
//!      render(&lex(input)) == input        // byte-for-byte, always
//!    Therefore: NOTHING may be skipped. Whitespace and comments are tokens.
//!    Unterminated strings/comments still produce one token running to EOF.
//!    Stored text is always VERBATIM (quotes and doubled quotes included) —
//!    decoding `'it''s'` → `it's` is a separate job, never done at lex time.
//! ============================================================================

use std::borrow::Cow;

// ---------------------------------------------------------------------------
// CHUNK 1 — Token + text()
// ---------------------------------------------------------------------------
// Your enum stays exactly as it is. You only ADD this method. `Cow<str>` =
// "borrowed if I can, owned if I must": the 7 variants that store a String
// return a zero-alloc slice; Punct(char) has no stored string so it converts.
// Cow derefs to &str, so callers use it like a plain string.

pub enum Token {
    Word(String),          // bare word: select, users, COUNT, cnt
    QuotedIdent(String),   // "ident"  `ident`  [ident]  — original text incl. quotes
    StringLiteral(String), // 'text' — original text incl. quotes
    Number(String),        // 42  3.14
    Operator(String),      // = <> <= >= != || ::
    Punct(char),           // ( ) , ; . *
    Whitespace(String),    // spaces, tabs, newlines — kept for exact round-trip
    Comment(String),       // -- line   /* block */ — original text incl. markers
}

impl Token {
    /// The exact source text this token was scanned from.
    /// Joining every token's text() back together reproduces the input.
    pub fn text(&self) -> Cow<'_, str> {
        match self {
            Token::Word(t)
            | Token::QuotedIdent(t)
            | Token::StringLiteral(t)
            | Token::Number(t)
            | Token::Operator(t)
            | Token::Whitespace(t)
            | Token::Comment(t) => Cow::Borrowed(t),
            Token::Punct(c) => Cow::Owned(c.to_string()),
        }
    }
}

// ---------------------------------------------------------------------------
// CHUNK 2 — take_while: THE workhorse (replaces every "consume while..." loop)
// ---------------------------------------------------------------------------
// char_indices() yields (byte_offset, char). find() returns the FIRST pair
// that FAILS the predicate (note the `!`). If nothing fails, map_or falls
// back to end-of-string. Returns a byte offset you can slice with:
//     &input[..take_while(input, some_pred)]

fn take_while(input: &str, pred: impl Fn(char) -> bool) -> usize {
    input
        .char_indices()
        .find(|&(_, c)| !pred(c))
        .map_or(input.len(), |(i, _)| i)
}

// ---------------------------------------------------------------------------
// CHUNK 3 — string_end: the one honest loop ('' is an escaped quote, not end)
// ---------------------------------------------------------------------------
// Byte-compare against ASCII `'` only, so byte-stepping is safe even when
// the string contains non-ASCII text. Unterminated → run to EOF (still one
// token, so round-trip stays exact).
//   'it''s'  → i walks: i=3 quote, next also quote → escape, i+=2 → i=6
//             quote with NO quote after → return 7 (just past the closer)

fn string_end(input: &str) -> usize {
    let bytes = input.as_bytes();
    let mut i = 1; // skip the opening quote
    while i < bytes.len() {
        if bytes[i] == b'\'' {
            if bytes.get(i + 1) == Some(&b'\'') {
                i += 2; // escaped quote, keep scanning
            } else {
                return i + 1; // include the closing quote
            }
        } else {
            i += 1;
        }
    }
    bytes.len() // unterminated
}

// ---------------------------------------------------------------------------
// CHUNK 4 — tiny predicates (the "scan rules" from the table live here)
// ---------------------------------------------------------------------------

fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_' || c == '$'
}

fn is_word_continue(c: char) -> bool {
    is_word_start(c) || c.is_ascii_digit()
}

/// `*` and `.` deliberately stay Punct (more often "select *" / "a.b" than
/// multiply/dot). Two-char combos are handled before this ever runs.
fn is_operator_char(c: char) -> bool {
    matches!(
        c,
        '=' | '<' | '>' | '!' | '|' | ':' | '+' | '-' | '/' | '%' | '^' | '&' | '~'
    )
}

/// Two-char operator table — must be checked before single-char arms,
/// otherwise `a<=b` lexes as `<`, `=` instead of `<=`.
const TWO_CHAR_OPERATORS: [&str; 6] = ["<>", "<=", ">=", "!=", "||", "::"];

// ---------------------------------------------------------------------------
// CHUNK 5 — next_token: the dispatch (one arm per row of your table)
// ---------------------------------------------------------------------------
// input is the NOT-YET-CONSUMED SUFFIX of the source, so all offsets are
// relative to input. Every arm is 1-3 lines and loop-free: they all just
// call take_while / string_end / find.

fn next_token(input: &str) -> Token {
    let first = input.chars().next().expect("called only on non-empty input");

    // ---- pre-checks: comments first (else `--` looks like minus) ----
    if let Some(rest) = input.strip_prefix("--") {
        // to end of line, newline NOT included (it becomes a Whitespace token)
        let end = rest.find(['\r', '\n']).unwrap_or(rest.len());
        return Token::Comment(input[..2 + end].to_string());
    }
    if let Some(rest) = input.strip_prefix("/*") {
        // to the first `*/` (v1: not nested); unterminated → to EOF
        let end = rest.find("*/").map_or(rest.len(), |i| i + 2);
        return Token::Comment(input[..2 + end].to_string());
    }

    // ---- two-char operators before single-char ones ----
    if let Some(op) = TWO_CHAR_OPERATORS.iter().find(|&&op| input.starts_with(op)) {
        return Token::Operator(op.to_string());
    }

    // ---- main dispatch: match with guards, tried top to bottom ----
    match first {
        c if c.is_whitespace() => {
            let end = take_while(input, char::is_whitespace); // whole run = ONE token
            Token::Whitespace(input[..end].into())
        }
        '\'' => Token::StringLiteral(input[..string_end(input)].into()),
        q @ ('"' | '`') => {
            // q binds the matched char ('"' or '`'); v1: no escaping inside
            let end = match input[1..].find(q) {
                Some(i) => 1 + i + q.len_utf8(), // include the closing quote
                None => input.len(),             // unterminated → to EOF
            };
            Token::QuotedIdent(input[..end].into())
        }
        c if c.is_ascii_digit() => {
            // digits, then AT MOST ONE `.` + more digits: `3.14`, and a
            // trailing `1.` too. `.5` does NOT land here → `.` Punct + `5` Number.
            let mut end = take_while(input, |c| c.is_ascii_digit());
            if input[end..].starts_with('.') {
                end += 1 + take_while(&input[end + 1..], |c| c.is_ascii_digit());
            }
            Token::Number(input[..end].into())
        }
        c if is_word_start(c) => Token::Word(input[..take_while(input, is_word_continue)].into()),
        c if is_operator_char(c) => Token::Operator(c.to_string()),
        c => Token::Punct(c), // anything else: single char
    }
}

// ---------------------------------------------------------------------------
// CHUNK 6 — lex / token_len / render
// ---------------------------------------------------------------------------

/// Byte length of a token's original text — how far the lexer advanced.
/// Only Punct needs a special arm (a char can be >1 byte: len_utf8).
fn token_len(token: &Token) -> usize {
    match token {
        Token::Punct(c) => c.len_utf8(),
        _ => token.text().len(),
    }
}

/// The ONLY loop in the lexer. Tokens come out contiguous by construction:
/// each starts exactly where the previous ended, the last ends at input.len().
pub fn lex(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut pos = 0;
    while pos < input.len() {
        let token = next_token(&input[pos..]);
        pos += token_len(&token); // the only bookkeeping
        tokens.push(token);
    }
    tokens
}

/// Join the tokens back into the original source text, exactly.
pub fn render(tokens: &[Token]) -> String {
    tokens.iter().map(|t| t.text()).collect()
}

// ---------------------------------------------------------------------------
// CHUNK 7 — tests: paste into src/lexer.rs, then run `cargo test`
// ---------------------------------------------------------------------------
// The FIRST test is your requirement made executable. The rest pin the
// traps: '' escape, <= before <, newline excluded from --, one dot max.
// matches!(&tokens[..], [A, B, C] if ...) is slice-pattern matching:
// "the token list is exactly this shape".

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_exactly() {
        for input in [
            "select * from users where id = 42;",
            "SELECT 'it''s', \"q id\", `tick`, 3.14 FROM t",
            "a<>b <= >= != x||y ::int",
            "-- line comment\r\nselect 1;",
            "/* block */ select/*inline*/2",
            "/* unterminated block",
            "'unterminated string",
            "  \r\n\t ",
            "",
        ] {
            assert_eq!(render(&lex(input)), input, "round-trip failed for {input:?}");
        }
    }

    #[test]
    fn splits_a_simple_query() {
        let tokens = lex("select id from t where x=1");
        let texts: Vec<&str> = tokens.iter().map(|t| t.text().as_ref()).collect();
        assert_eq!(
            texts,
            ["select", " ", "id", " ", "from", " ", "t", " ", "where", " ", "x", "=", "1"]
        );
    }

    #[test]
    fn escaped_quote_does_not_end_the_string() {
        let tokens = lex("'it''s'");
        assert!(matches!(&tokens[..], [Token::StringLiteral(s)] if s == "'it''s'"));
    }

    #[test]
    fn two_char_operator_wins_over_single() {
        let tokens = lex("1<=2");
        assert!(matches!(
            &tokens[..],
            [Token::Number(_), Token::Operator(op), Token::Number(_)] if op == "<="
        ));
        let tokens = lex("1<2");
        assert!(matches!(
            &tokens[..],
            [Token::Number(_), Token::Operator(op), Token::Number(_)] if op == "<"
        ));
    }

    #[test]
    fn line_comment_stops_before_newline() {
        let tokens = lex("-- hi\n1");
        assert!(matches!(
            &tokens[..],
            [Token::Comment(c), Token::Whitespace(nl), Token::Number(_)]
                if c == "-- hi" && nl == "\n"
        ));
    }

    #[test]
    fn number_takes_at_most_one_dot() {
        let tokens = lex("3.14");
        assert!(matches!(&tokens[..], [Token::Number(n)] if n == "3.14"));
        // `1..2` → number "1.", punct '.', number "2"
        let tokens = lex("1..2");
        assert!(matches!(
            &tokens[..],
            [Token::Number(a), Token::Punct('.'), Token::Number(b)] if a == "1." && b == "2"
        ));
    }
}
