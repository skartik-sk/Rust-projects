use crate::*;

const DIFF: &str = r#"diff --git a/src/lib.rs b/src/lib.rs
index 1111111..2222222 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,5 @@
 pub fn demo() {
-    println!("old");
+    dbg!("new");
+    let value = maybe().unwrap();
 }
"#;

#[test]
fn parses_unified_diff_files_hunks_and_line_numbers() {
    let parsed = parse_unified_diff(DIFF).unwrap();

    assert_eq!(parsed.files.len(), 1);
    assert_eq!(parsed.files[0].old_path.as_deref(), Some("src/lib.rs"));
    assert_eq!(parsed.files[0].new_path.as_deref(), Some("src/lib.rs"));
    assert_eq!(parsed.files[0].hunks.len(), 1);

    let added = parsed.files[0].added_lines().collect::<Vec<_>>();
    assert_eq!(added.len(), 2);
    assert_eq!(added[0].new_line, Some(2));
    assert_eq!(added[0].content, r#"    dbg!("new");"#);
    assert_eq!(added[1].new_line, Some(3));
}

#[test]
fn builds_prompt_with_diff_context_and_review_contract() {
    let parsed = parse_unified_diff(DIFF).unwrap();
    let prompt = build_review_prompt(&parsed, &PromptOptions::default());

    assert!(prompt.contains("Review the staged unified diff"));
    assert!(prompt.contains("src/lib.rs"));
    assert!(prompt.contains(r#"dbg!("new")"#));
    assert!(prompt.contains("ReviewFinding"));
    assert!(prompt.contains("severity"));
}

#[test]
fn rule_based_reviewer_and_hook_threshold_blocking_work_offline() {
    let parsed = parse_unified_diff(DIFF).unwrap();
    let findings = RuleBasedReviewer::default().review(&parsed);

    assert!(
        findings
            .iter()
            .any(|finding| finding.rule_id == "rust.unwrap")
    );
    assert!(findings.iter().any(|finding| finding.rule_id == "rust.dbg"));
    assert!(should_block(&findings, Severity::High));
    assert!(!should_block(&findings, Severity::Critical));

    let hook = render_pre_commit_hook(&HookConfig {
        binary_path: "ai-precommit-reviewer".to_owned(),
        fail_on: Severity::High,
    });
    assert!(hook.contains("git diff --cached --unified=80"));
    assert!(hook.contains("--fail-on high"));
    assert!(hook.contains("exit 1"));
}
