#[allow(unused_imports)]
use crate::{
    AmmPool, ArbError, DryRunExecution, DryRunPipeline, EventSource, ExecutionAdapter,
    MempoolEvent, Opportunity, RecordedEventSource, RiskGate,
};
#[allow(unused_imports)]
use std::collections::HashMap;

pub trait OpportunityDetector {
    fn detect(&self, event: &MempoolEvent) -> Result<Option<Opportunity>, ArbError>;
}
#[derive(Clone, Debug, PartialEq)]
pub struct TwoHopDetector {
    risk_gate: RiskGate,
}
impl TwoHopDetector {
    pub fn new(risk_gate: RiskGate) -> Self {
        Self { risk_gate }
    }
}
impl OpportunityDetector for TwoHopDetector {
    fn detect(&self, event: &MempoolEvent) -> Result<Option<Opportunity>, ArbError> {
        let first = AmmPool::fixture(&event.first_pool)
            .ok_or_else(|| ArbError::UnknownPool(event.first_pool.clone()))?;
        let second = AmmPool::fixture(&event.second_pool)
            .ok_or_else(|| ArbError::UnknownPool(event.second_pool.clone()))?;
        let intermediate = first.quote(event.amount_in)?;
        let amount_out = second.quote(intermediate)?;
        let opportunity = Opportunity {
            first_pool: first.id,
            second_pool: second.id,
            amount_in: event.amount_in,
            amount_out,
            expected_profit: amount_out - event.amount_in,
        };

        Ok(self.risk_gate.allows(&opportunity).then_some(opportunity))
    }
}
