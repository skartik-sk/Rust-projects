use crate::*;

#[test]
fn grants_only_one_vote_per_term() {
    let mut node = RaftNode::new(1);

    assert!(
        node.request_vote(RequestVote {
            term: 2,
            candidate_id: 7,
            last_log_index: 0,
            last_log_term: 0
        })
        .vote_granted
    );
    assert!(
        !node
            .request_vote(RequestVote {
                term: 2,
                candidate_id: 8,
                last_log_index: 0,
                last_log_term: 0
            })
            .vote_granted
    );
    assert_eq!(node.voted_for(), Some(7));
}

#[test]
fn append_entries_truncates_conflicting_suffix() {
    let mut node = RaftNode::new(1);
    assert!(
        node.append_entries(AppendEntries {
            term: 1,
            leader_id: 2,
            prev_log_index: 0,
            prev_log_term: 0,
            entries: vec![
                LogEntry::new(1, b"a".to_vec()),
                LogEntry::new(1, b"b".to_vec()),
                LogEntry::new(2, b"c".to_vec()),
            ],
            leader_commit: 0,
        })
        .success
    );

    assert!(
        node.append_entries(AppendEntries {
            term: 3,
            leader_id: 3,
            prev_log_index: 1,
            prev_log_term: 1,
            entries: vec![LogEntry::new(3, b"x".to_vec())],
            leader_commit: 2,
        })
        .success
    );

    assert_eq!(node.log_terms(), vec![1, 3]);
    assert_eq!(node.commit_index(), 2);
}

#[test]
fn append_entries_rejects_inconsistent_previous_entry() {
    let mut node = RaftNode::new(1);

    let response = node.append_entries(AppendEntries {
        term: 1,
        leader_id: 2,
        prev_log_index: 3,
        prev_log_term: 1,
        entries: vec![LogEntry::new(1, b"a".to_vec())],
        leader_commit: 0,
    });

    assert!(!response.success);
    assert!(node.log_terms().is_empty());
}

#[test]
fn commit_index_never_exceeds_last_log_index() {
    let mut node = RaftNode::new(1);

    node.append_entries(AppendEntries {
        term: 4,
        leader_id: 2,
        prev_log_index: 0,
        prev_log_term: 0,
        entries: vec![LogEntry::new(4, b"a".to_vec())],
        leader_commit: 9,
    });

    assert_eq!(node.commit_index(), 1);
}
