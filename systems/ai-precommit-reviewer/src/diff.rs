#[allow(unused_imports)]
use crate::{
    HookConfig, PromptOptions, ReviewFinding, RuleBasedReviewer, Severity, build_review_prompt,
    finding, render_pre_commit_hook, should_block,
};
#[allow(unused_imports)]
use serde::{Deserialize, Serialize};
#[allow(unused_imports)]
use thiserror::Error;

#[derive(Debug, Error, Eq, PartialEq)]
pub enum DiffParseError {
    #[error("diff line appeared before a file header")]
    MissingFile,
    #[error("hunk line appeared before a hunk header")]
    MissingHunk,
    #[error("invalid hunk header: {0}")]
    InvalidHunkHeader(String),
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ParsedDiff {
    pub files: Vec<DiffFile>,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DiffFile {
    pub old_path: Option<String>,
    pub new_path: Option<String>,
    pub hunks: Vec<DiffHunk>,
}
impl DiffFile {
    pub fn display_path(&self) -> &str {
        self.new_path
            .as_deref()
            .or(self.old_path.as_deref())
            .unwrap_or("<unknown>")
    }

    pub fn added_lines(&self) -> impl Iterator<Item = &DiffLine> {
        self.hunks
            .iter()
            .flat_map(|hunk| hunk.lines.iter())
            .filter(|line| line.kind == DiffLineKind::Added)
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiffHunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub header: String,
    pub lines: Vec<DiffLine>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub content: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct HunkCursor {
    pub(crate) old_line: usize,
    pub(crate) new_line: usize,
}
pub fn parse_unified_diff(input: &str) -> Result<ParsedDiff, DiffParseError> {
    let mut diff = ParsedDiff::default();
    let mut current_file: Option<DiffFile> = None;
    let mut cursor: Option<HunkCursor> = None;

    for raw_line in input.lines() {
        if raw_line.starts_with("diff --git ") {
            flush_file(&mut diff, &mut current_file);
            cursor = None;
            current_file = Some(DiffFile::default());
            continue;
        }

        if let Some(path) = raw_line.strip_prefix("--- ") {
            let file = current_file.get_or_insert_with(DiffFile::default);
            file.old_path = normalize_diff_path(path);
            continue;
        }

        if let Some(path) = raw_line.strip_prefix("+++ ") {
            let file = current_file.get_or_insert_with(DiffFile::default);
            file.new_path = normalize_diff_path(path);
            continue;
        }

        if raw_line.starts_with("@@ ") {
            let file = current_file.as_mut().ok_or(DiffParseError::MissingFile)?;
            let hunk = parse_hunk_header(raw_line)?;
            cursor = Some(HunkCursor {
                old_line: hunk.old_start,
                new_line: hunk.new_start,
            });
            file.hunks.push(hunk);
            continue;
        }

        if raw_line.starts_with("\\ No newline at end of file")
            || raw_line.starts_with("index ")
            || raw_line.starts_with("new file mode ")
            || raw_line.starts_with("deleted file mode ")
            || raw_line.starts_with("similarity index ")
            || raw_line.starts_with("rename from ")
            || raw_line.starts_with("rename to ")
        {
            continue;
        }

        let Some(prefix) = raw_line.as_bytes().first().copied() else {
            continue;
        };
        if !matches!(prefix, b' ' | b'+' | b'-') {
            continue;
        }

        let file = current_file.as_mut().ok_or(DiffParseError::MissingFile)?;
        let hunk = file.hunks.last_mut().ok_or(DiffParseError::MissingHunk)?;
        let cursor = cursor.as_mut().ok_or(DiffParseError::MissingHunk)?;
        let content = raw_line[1..].to_owned();
        match prefix {
            b' ' => {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Context,
                    old_line: Some(cursor.old_line),
                    new_line: Some(cursor.new_line),
                    content,
                });
                cursor.old_line += 1;
                cursor.new_line += 1;
            }
            b'+' => {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(cursor.new_line),
                    content,
                });
                cursor.new_line += 1;
            }
            b'-' => {
                hunk.lines.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(cursor.old_line),
                    new_line: None,
                    content,
                });
                cursor.old_line += 1;
            }
            _ => unreachable!(),
        }
    }

    flush_file(&mut diff, &mut current_file);
    Ok(diff)
}
pub(crate) fn flush_file(diff: &mut ParsedDiff, current_file: &mut Option<DiffFile>) {
    if let Some(file) = current_file.take()
        && (file.old_path.is_some() || file.new_path.is_some() || !file.hunks.is_empty())
    {
        diff.files.push(file);
    }
}
pub(crate) fn normalize_diff_path(path: &str) -> Option<String> {
    let path = path.split_whitespace().next().unwrap_or(path);
    if path == "/dev/null" {
        return None;
    }
    Some(
        path.strip_prefix("a/")
            .or_else(|| path.strip_prefix("b/"))
            .unwrap_or(path)
            .to_owned(),
    )
}
pub(crate) fn parse_hunk_header(line: &str) -> Result<DiffHunk, DiffParseError> {
    let Some(end) = line[3..].find("@@") else {
        return Err(DiffParseError::InvalidHunkHeader(line.to_owned()));
    };
    let header_body = &line[3..3 + end];
    let mut parts = header_body.split_whitespace();
    let old = parts
        .next()
        .ok_or_else(|| DiffParseError::InvalidHunkHeader(line.to_owned()))?;
    let new = parts
        .next()
        .ok_or_else(|| DiffParseError::InvalidHunkHeader(line.to_owned()))?;
    let (old_start, old_count) = parse_hunk_range(old, '-')?;
    let (new_start, new_count) = parse_hunk_range(new, '+')?;

    Ok(DiffHunk {
        old_start,
        old_count,
        new_start,
        new_count,
        header: line.to_owned(),
        lines: Vec::new(),
    })
}
pub(crate) fn parse_hunk_range(
    input: &str,
    prefix: char,
) -> Result<(usize, usize), DiffParseError> {
    let Some(range) = input.strip_prefix(prefix) else {
        return Err(DiffParseError::InvalidHunkHeader(input.to_owned()));
    };
    let (start, count) = range.split_once(',').unwrap_or((range, "1"));
    Ok((
        start
            .parse()
            .map_err(|_| DiffParseError::InvalidHunkHeader(input.to_owned()))?,
        count
            .parse()
            .map_err(|_| DiffParseError::InvalidHunkHeader(input.to_owned()))?,
    ))
}
