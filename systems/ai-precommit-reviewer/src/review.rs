#[allow(unused_imports)]
use crate::{
    DiffFile, DiffHunk, DiffLine, DiffLineKind, DiffParseError, HookConfig, HunkCursor, ParsedDiff,
    PromptOptions, build_review_prompt, flush_file, normalize_diff_path, parse_hunk_header,
    parse_hunk_range, parse_unified_diff, render_pre_commit_hook,
};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use thiserror::Error;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}
impl Severity {
    pub fn as_cli(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReviewFinding {
    pub severity: Severity,
    pub path: String,
    pub line: Option<usize>,
    pub rule_id: String,
    pub message: String,
    pub snippet: String,
}
#[derive(Clone, Debug)]
pub struct RuleBasedReviewer {
    pub flag_debug_macros: bool,
    pub flag_panics: bool,
    pub flag_todos: bool,
}
impl Default for RuleBasedReviewer {
    fn default() -> Self {
        Self {
            flag_debug_macros: true,
            flag_panics: true,
            flag_todos: true,
        }
    }
}
impl RuleBasedReviewer {
    pub fn review(&self, diff: &ParsedDiff) -> Vec<ReviewFinding> {
        let mut findings = Vec::new();
        for file in &diff.files {
            for line in file.added_lines() {
                if line.content.contains(".unwrap()") || line.content.contains(".expect(") {
                    findings.push(finding(
                        Severity::High,
                        file,
                        line,
                        "rust.unwrap",
                        "Added fallible operation that can panic; propagate or handle the error instead.",
                    ));
                }
                if self.flag_panics
                    && (line.content.contains("panic!(")
                        || line.content.contains("unimplemented!("))
                {
                    findings.push(finding(
                        Severity::High,
                        file,
                        line,
                        "rust.panic",
                        "Added explicit panic path in staged code.",
                    ));
                }
                if self.flag_debug_macros
                    && (line.content.contains("dbg!(") || line.content.contains("println!("))
                {
                    findings.push(finding(
                        Severity::High,
                        file,
                        line,
                        "rust.dbg",
                        "Added debug output in staged code; remove or use structured logging.",
                    ));
                }
                if self.flag_todos && line.content.to_ascii_lowercase().contains("todo") {
                    findings.push(finding(
                        Severity::Medium,
                        file,
                        line,
                        "review.todo",
                        "Added TODO-style marker in staged code.",
                    ));
                }
            }
        }
        findings
    }
}
pub(crate) fn finding(
    severity: Severity,
    file: &DiffFile,
    line: &DiffLine,
    rule_id: &str,
    message: &str,
) -> ReviewFinding {
    ReviewFinding {
        severity,
        path: file.display_path().to_owned(),
        line: line.new_line,
        rule_id: rule_id.to_owned(),
        message: message.to_owned(),
        snippet: line.content.clone(),
    }
}
pub fn should_block(findings: &[ReviewFinding], fail_on: Severity) -> bool {
    findings.iter().any(|finding| finding.severity >= fail_on)
}
