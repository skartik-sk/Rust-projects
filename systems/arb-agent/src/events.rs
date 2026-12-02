#[allow(unused_imports)]
use crate::{
    AmmPool, ArbError, DryRunExecution, DryRunPipeline, ExecutionAdapter, Opportunity,
    OpportunityDetector, RiskGate, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct MempoolEvent {
    pub first_pool: String,
    pub second_pool: String,
    pub amount_in: f64,
}
impl MempoolEvent {
    pub fn swap_hint(
        first_pool: impl Into<String>,
        second_pool: impl Into<String>,
        amount_in: f64,
    ) -> Self {
        Self {
            first_pool: first_pool.into(),
            second_pool: second_pool.into(),
            amount_in,
        }
    }
}
pub trait EventSource {
    fn next_event(&mut self) -> Option<MempoolEvent>;
}
#[derive(Clone, Debug)]
pub struct RecordedEventSource {
    events: Vec<MempoolEvent>,
    cursor: usize,
}
impl RecordedEventSource {
    pub fn new(events: Vec<MempoolEvent>) -> Self {
        Self { events, cursor: 0 }
    }
}
impl EventSource for RecordedEventSource {
    fn next_event(&mut self) -> Option<MempoolEvent> {
        let event = self.events.get(self.cursor).cloned();
        if event.is_some() {
            self.cursor += 1;
        }
        event
    }
}
