use std::collections::HashSet;

use crate::{DuplicateKey, JsonValue};

pub fn lint_duplicate_keys(value: &JsonValue<'_>) -> Vec<DuplicateKey> {
    let mut duplicates = Vec::new();
    lint_duplicate_keys_at(value, "$", &mut duplicates);
    duplicates
}
pub(crate) fn lint_duplicate_keys_at(
    value: &JsonValue<'_>,
    path: &str,
    duplicates: &mut Vec<DuplicateKey>,
) {
    match value {
        JsonValue::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                lint_duplicate_keys_at(item, &format!("{path}[{index}]"), duplicates);
            }
        }
        JsonValue::Object(members) => {
            let mut seen = HashSet::new();
            let mut reported = HashSet::new();
            for member in members {
                if !seen.insert(member.key) && reported.insert(member.key) {
                    duplicates.push(DuplicateKey {
                        path: path.to_owned(),
                        key: member.key.to_owned(),
                    });
                }
                let child_path = if is_identifier(member.key) {
                    format!("{path}.{}", member.key)
                } else {
                    format!("{path}[{:?}]", member.key)
                };
                lint_duplicate_keys_at(&member.value, &child_path, duplicates);
            }
        }
        JsonValue::Null | JsonValue::Bool(_) | JsonValue::Number(_) | JsonValue::String(_) => {}
    }
}
pub(crate) fn is_identifier(key: &str) -> bool {
    let mut chars = key.chars();
    chars
        .next()
        .is_some_and(|ch| ch == '_' || ch.is_ascii_alphabetic())
        && chars.all(|ch| ch == '_' || ch.is_ascii_alphanumeric())
}
