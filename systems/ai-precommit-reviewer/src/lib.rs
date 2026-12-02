mod diff;
mod hook;
mod prompt;
mod review;

pub use diff::{
    DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffParseError, ParsedDiff, parse_unified_diff,
};
pub(crate) use diff::{
    HunkCursor, flush_file, normalize_diff_path, parse_hunk_header, parse_hunk_range,
};
pub use hook::{HookConfig, render_pre_commit_hook};
pub use prompt::{PromptOptions, build_review_prompt};
pub(crate) use review::finding;
pub use review::{ReviewFinding, RuleBasedReviewer, Severity, should_block};

#[cfg(test)]
mod tests;
