#[allow(unused_imports)]
use crate::{OrderBook, crosses};
#[allow(unused_imports)]
use std::collections::{BTreeMap, HashMap, VecDeque};

pub type OrderId = u64;
pub type Price = u64;
pub type Quantity = u64;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    Bid,
    Ask,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Order {
    pub order_id: OrderId,
    pub side: Side,
    pub price: Price,
    pub quantity: Quantity,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trade {
    pub maker_order_id: OrderId,
    pub taker_order_id: OrderId,
    pub price: Price,
    pub quantity: Quantity,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderOutcome {
    pub order_id: OrderId,
    pub trades: Vec<Trade>,
    pub remaining: Quantity,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderError {
    ZeroQuantity,
    ZeroPrice,
}
