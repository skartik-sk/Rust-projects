#[allow(unused_imports)]
use crate::{
    AmmPool, ArbError, DryRunExecution, EventSource, ExecutionAdapter, MempoolEvent, Opportunity,
    OpportunityDetector, RecordedEventSource, RiskGate, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

pub struct DryRunPipeline<S, D, E = DryRunExecution> {
    source: S,
    detector: D,
    execution: E,
    live_trading_enabled: bool,
}
impl<S, D> DryRunPipeline<S, D> {
    pub fn new(source: S, detector: D) -> Self {
        Self {
            source,
            detector,
            execution: DryRunExecution,
            live_trading_enabled: false,
        }
    }
}
impl<S, D, E> DryRunPipeline<S, D, E>
where
    S: EventSource,
    D: OpportunityDetector,
    E: ExecutionAdapter,
{
    pub fn with_execution(source: S, detector: D, execution: E) -> Self {
        Self {
            source,
            detector,
            execution,
            live_trading_enabled: false,
        }
    }

    pub fn scan(&mut self) -> Result<Vec<Opportunity>, ArbError> {
        let mut opportunities = Vec::new();
        while let Some(event) = self.source.next_event() {
            if let Some(opportunity) = self.detector.detect(&event)? {
                self.execution.submit(&opportunity)?;
                opportunities.push(opportunity);
            }
        }
        Ok(opportunities)
    }

    pub fn live_trading_enabled(&self) -> bool {
        self.live_trading_enabled
    }
}
