mod detector;
mod error;
mod events;
mod execution;
mod market;
mod pipeline;
mod risk;

pub use detector::{OpportunityDetector, TwoHopDetector};
pub use error::ArbError;
pub use events::{EventSource, MempoolEvent, RecordedEventSource};
#[cfg(feature = "live-trading")]
pub use execution::LiveExecutionAdapter;
pub use execution::{DryRunExecution, ExecutionAdapter};
pub use market::{AmmPool, Opportunity};
pub use pipeline::DryRunPipeline;
pub use risk::RiskGate;

#[cfg(test)]
mod tests;
