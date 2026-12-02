pub(crate) fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    needle.len() <= haystack.len()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

pub(crate) fn find_key_value<'a>(line: &'a [u8], key: &[u8]) -> Option<&'a [u8]> {
    for field in line.split(|byte| byte.is_ascii_whitespace()) {
        let Some((field_key, value)) = field.split_once_byte(b'=') else {
            continue;
        };
        if field_key == key && !value.is_empty() {
            return Some(value);
        }
    }
    None
}

pub(crate) trait SplitOnceByte {
    fn split_once_byte(&self, delimiter: u8) -> Option<(&[u8], &[u8])>;
}

impl SplitOnceByte for [u8] {
    fn split_once_byte(&self, delimiter: u8) -> Option<(&[u8], &[u8])> {
        let index = self.iter().position(|byte| *byte == delimiter)?;
        Some((&self[..index], &self[index + 1..]))
    }
}
