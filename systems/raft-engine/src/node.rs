#[allow(unused_imports)]
use crate::{
    AppendEntries, AppendEntriesResponse, LogEntry, LogIndex, NodeId, RequestVote,
    RequestVoteResponse, Role, Term,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaftNode {
    id: NodeId,
    role: Role,
    current_term: Term,
    voted_for: Option<NodeId>,
    log: Vec<LogEntry>,
    commit_index: LogIndex,
}
impl RaftNode {
    pub fn new(id: NodeId) -> Self {
        Self {
            id,
            role: Role::Follower,
            current_term: 0,
            voted_for: None,
            log: Vec::new(),
            commit_index: 0,
        }
    }

    pub fn id(&self) -> NodeId {
        self.id
    }

    pub fn role(&self) -> Role {
        self.role
    }

    pub fn current_term(&self) -> Term {
        self.current_term
    }

    pub fn voted_for(&self) -> Option<NodeId> {
        self.voted_for
    }

    pub fn commit_index(&self) -> LogIndex {
        self.commit_index
    }

    pub fn log_terms(&self) -> Vec<Term> {
        self.log.iter().map(|entry| entry.term).collect()
    }

    pub fn request_vote(&mut self, request: RequestVote) -> RequestVoteResponse {
        if request.term < self.current_term {
            return RequestVoteResponse {
                term: self.current_term,
                vote_granted: false,
            };
        }

        if request.term > self.current_term {
            self.become_follower(request.term);
        }

        let can_vote = self.voted_for.is_none() || self.voted_for == Some(request.candidate_id);
        let vote_granted = can_vote && self.candidate_log_is_up_to_date(&request);
        if vote_granted {
            self.voted_for = Some(request.candidate_id);
        }

        RequestVoteResponse {
            term: self.current_term,
            vote_granted,
        }
    }

    pub fn append_entries(&mut self, request: AppendEntries) -> AppendEntriesResponse {
        if request.term < self.current_term {
            return self.append_response(false);
        }

        if request.term > self.current_term || self.role != Role::Follower {
            self.become_follower(request.term);
        }

        if !self.has_entry_at(request.prev_log_index, request.prev_log_term) {
            return self.append_response(false);
        }

        self.merge_entries(request.prev_log_index, request.entries);

        let last_log_index = self.last_log_index();
        if request.leader_commit > self.commit_index {
            self.commit_index = request.leader_commit.min(last_log_index);
        }

        self.append_response(true)
    }

    pub(crate) fn become_follower(&mut self, term: Term) {
        self.role = Role::Follower;
        self.current_term = term;
        self.voted_for = None;
    }

    pub(crate) fn candidate_log_is_up_to_date(&self, request: &RequestVote) -> bool {
        let last_term = self.last_log_term();
        request.last_log_term > last_term
            || (request.last_log_term == last_term
                && request.last_log_index >= self.last_log_index())
    }

    pub(crate) fn has_entry_at(&self, index: LogIndex, term: Term) -> bool {
        if index == 0 {
            return term == 0;
        }
        self.log
            .get((index - 1) as usize)
            .is_some_and(|entry| entry.term == term)
    }

    pub(crate) fn merge_entries(&mut self, prev_log_index: LogIndex, entries: Vec<LogEntry>) {
        let mut index = prev_log_index + 1;
        for entry in entries {
            let position = (index - 1) as usize;
            match self.log.get(position) {
                Some(existing) if existing.term == entry.term => {}
                Some(_) => {
                    self.log.truncate(position);
                    self.log.push(entry);
                }
                None => self.log.push(entry),
            }
            index += 1;
        }
    }

    pub(crate) fn append_response(&self, success: bool) -> AppendEntriesResponse {
        AppendEntriesResponse {
            term: self.current_term,
            success,
            last_log_index: self.last_log_index(),
        }
    }

    pub(crate) fn last_log_index(&self) -> LogIndex {
        self.log.len() as LogIndex
    }

    pub(crate) fn last_log_term(&self) -> Term {
        self.log.last().map_or(0, |entry| entry.term)
    }
}
