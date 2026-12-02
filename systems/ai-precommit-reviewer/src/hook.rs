#[allow(unused_imports)]
use crate::{
    DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffParseError, HunkCursor, ParsedDiff,
    PromptOptions, ReviewFinding, RuleBasedReviewer, Severity, build_review_prompt, finding,
    flush_file, normalize_diff_path, parse_hunk_header, parse_hunk_range, parse_unified_diff,
    should_block,
};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use thiserror::Error;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HookConfig {
    pub binary_path: String,
    pub fail_on: Severity,
}
pub fn render_pre_commit_hook(config: &HookConfig) -> String {
    format!(
        r#"#!/bin/sh
set -eu

if git diff --cached --quiet; then
  exit 0
fi

if ! git diff --cached --unified=80 | "{binary}" --stdin --fail-on {threshold}; then
  echo "ai-precommit-reviewer blocked this commit. Fix the findings or raise the threshold intentionally." >&2
  exit 1
fi
"#,
        binary = config.binary_path,
        threshold = config.fail_on.as_cli()
    )
}
