#[allow(unused_imports)]
use crate::{
    ArbError, DryRunExecution, DryRunPipeline, EventSource, ExecutionAdapter, MempoolEvent,
    OpportunityDetector, RecordedEventSource, RiskGate, TwoHopDetector,
};
#[allow(unused_imports)]
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct AmmPool {
    pub id: String,
    pub reserve_in: f64,
    pub reserve_out: f64,
    pub fee_bps: f64,
}
impl AmmPool {
    pub fn new(id: impl Into<String>, reserve_in: f64, reserve_out: f64, fee_bps: f64) -> Self {
        Self {
            id: id.into(),
            reserve_in,
            reserve_out,
            fee_bps,
        }
    }

    pub fn quote(&self, amount_in: f64) -> Result<f64, ArbError> {
        if amount_in <= 0.0 || !amount_in.is_finite() {
            return Err(ArbError::InvalidAmount);
        }
        let fee_multiplier = 1.0 - (self.fee_bps / 10_000.0);
        let amount_after_fee = amount_in * fee_multiplier;
        Ok((amount_after_fee * self.reserve_out) / (self.reserve_in + amount_after_fee))
    }

    pub(crate) fn fixture(id: &str) -> Option<Self> {
        match id {
            "pool-a" => Some(Self::new(id, 1_000.0, 1_260.0, 30.0)),
            "pool-b" => Some(Self::new(id, 900.0, 1_160.0, 30.0)),
            "pool-c" => Some(Self::new(id, 1_000.0, 980.0, 30.0)),
            "pool-d" => Some(Self::new(id, 1_000.0, 970.0, 30.0)),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Opportunity {
    pub first_pool: String,
    pub second_pool: String,
    pub amount_in: f64,
    pub amount_out: f64,
    pub expected_profit: f64,
}
