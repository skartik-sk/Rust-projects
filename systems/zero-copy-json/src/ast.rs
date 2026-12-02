#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue<'a> {
    Null,
    Bool(bool),
    Number(&'a str),
    String(&'a str),
    Array(Vec<JsonValue<'a>>),
    Object(Vec<JsonMember<'a>>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct JsonMember<'a> {
    pub key: &'a str,
    pub value: JsonValue<'a>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DuplicateKey {
    pub path: String,
    pub key: String,
}
