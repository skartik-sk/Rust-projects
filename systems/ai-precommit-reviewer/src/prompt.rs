#[allow(unused_imports)]
use crate::{
    DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffParseError, HookConfig, HunkCursor, ParsedDiff,
    ReviewFinding, RuleBasedReviewer, Severity, finding, flush_file, normalize_diff_path,
    parse_hunk_header, parse_hunk_range, parse_unified_diff, render_pre_commit_hook, should_block,
};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use thiserror::Error;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PromptOptions {
    pub max_added_lines_per_file: usize,
}
impl Default for PromptOptions {
    fn default() -> Self {
        Self {
            max_added_lines_per_file: 80,
        }
    }
}
pub fn build_review_prompt(diff: &ParsedDiff, options: &PromptOptions) -> String {
    let mut prompt = String::from(
        "Review the staged unified diff offline. Return concise ReviewFinding records with fields: severity, path, line, rule_id, message, snippet.\n\n",
    );
    prompt.push_str("Severity must be one of info, low, medium, high, critical. Focus on correctness, security, data loss, panics, and debugging artifacts.\n\n");

    for file in &diff.files {
        prompt.push_str("File: ");
        prompt.push_str(file.display_path());
        prompt.push('\n');
        for line in file
            .added_lines()
            .take(options.max_added_lines_per_file.max(1))
        {
            let new_line = line.new_line.unwrap_or_default();
            prompt.push_str(&format!("+{new_line}: {}\n", line.content));
        }
        prompt.push('\n');
    }

    prompt
}
