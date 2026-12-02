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
    pub fn as_str(&self) -> &str {
        match self {
            Token::Word(s) => s,
            Token::QuotedIdent(s) => s,
            Token::StringLiteral(s) => s,
            Token::Number(s) => s,
            Token::Operator(s) => s,
            Token::Punct(c) => &c.to_string(),
            Token::Whitespace(s) => s,
            Token::Comment(s) => s,
        }
    }
}
pub fn lex(input: &str) -> Vec<Token> {
    
}
pub fn render(tokens: &[Token]) -> String {}
