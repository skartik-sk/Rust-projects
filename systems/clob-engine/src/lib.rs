mod book;
mod matching;
mod types;

pub use book::OrderBook;
pub(crate) use matching::crosses;
pub use types::{Order, OrderError, OrderId, OrderOutcome, Price, Quantity, Side, Trade};

#[cfg(test)]
mod tests;
