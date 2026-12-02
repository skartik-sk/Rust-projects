#[allow(unused_imports)]
use crate::{Order, OrderBook, OrderError, OrderId, OrderOutcome, Price, Quantity, Side, Trade};
#[allow(unused_imports)]
use std::collections::{BTreeMap, HashMap, VecDeque};

pub(crate) fn crosses(side: Side, limit_price: Price, maker_price: Price) -> bool {
    match side {
        Side::Bid => limit_price >= maker_price,
        Side::Ask => limit_price <= maker_price,
    }
}
