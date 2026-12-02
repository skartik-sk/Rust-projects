#[allow(unused_imports)]
use crate::{Order, OrderError, OrderId, OrderOutcome, Price, Quantity, Side, Trade, crosses};
#[allow(unused_imports)]
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug)]
pub struct OrderBook {
    bids: BTreeMap<Price, VecDeque<Order>>,
    asks: BTreeMap<Price, VecDeque<Order>>,
    order_index: HashMap<OrderId, (Side, Price)>,
    next_order_id: OrderId,
}
impl Default for OrderBook {
    fn default() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            order_index: HashMap::new(),
            next_order_id: 1,
        }
    }
}
impl OrderBook {
    pub fn place_limit(
        &mut self,
        side: Side,
        price: Price,
        quantity: Quantity,
    ) -> Result<OrderOutcome, OrderError> {
        if price == 0 {
            return Err(OrderError::ZeroPrice);
        }
        self.validate_quantity(quantity)?;

        let order_id = self.allocate_order_id();
        let mut remaining = quantity;
        let mut trades = self.match_order(order_id, side, price, &mut remaining);

        if remaining > 0 {
            let order = Order {
                order_id,
                side,
                price,
                quantity: remaining,
            };
            self.rest_order(order);
        }

        trades.shrink_to_fit();
        Ok(OrderOutcome {
            order_id,
            trades,
            remaining,
        })
    }

    pub fn place_market(
        &mut self,
        side: Side,
        quantity: Quantity,
    ) -> Result<OrderOutcome, OrderError> {
        self.validate_quantity(quantity)?;

        let order_id = self.allocate_order_id();
        let mut remaining = quantity;
        let limit_price = match side {
            Side::Bid => Price::MAX,
            Side::Ask => 0,
        };
        let trades = self.match_order(order_id, side, limit_price, &mut remaining);

        Ok(OrderOutcome {
            order_id,
            trades,
            remaining,
        })
    }

    pub fn cancel(&mut self, order_id: OrderId) -> Option<Order> {
        let (side, price) = self.order_index.remove(&order_id)?;
        let levels = self.levels_mut(side);
        let queue = levels.get_mut(&price)?;
        let pos = queue.iter().position(|order| order.order_id == order_id)?;
        let order = queue.remove(pos)?;
        if queue.is_empty() {
            levels.remove(&price);
        }
        Some(order)
    }

    pub fn open_quantity(&self, order_id: OrderId) -> Option<Quantity> {
        let (side, price) = self.order_index.get(&order_id).copied()?;
        self.levels(side)
            .get(&price)?
            .iter()
            .find(|order| order.order_id == order_id)
            .map(|order| order.quantity)
    }

    pub fn best_bid(&self) -> Option<Price> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<Price> {
        self.asks.keys().next().copied()
    }

    pub fn is_not_crossed(&self) -> bool {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => bid < ask,
            _ => true,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.order_index.is_empty()
    }

    pub(crate) fn validate_quantity(&self, quantity: Quantity) -> Result<(), OrderError> {
        if quantity == 0 {
            Err(OrderError::ZeroQuantity)
        } else {
            Ok(())
        }
    }

    pub(crate) fn allocate_order_id(&mut self) -> OrderId {
        let order_id = self.next_order_id;
        self.next_order_id += 1;
        order_id
    }

    pub(crate) fn match_order(
        &mut self,
        taker_order_id: OrderId,
        side: Side,
        limit_price: Price,
        remaining: &mut Quantity,
    ) -> Vec<Trade> {
        let mut trades = Vec::new();

        while *remaining > 0 {
            let Some(best_price) = self.best_opposite_price(side) else {
                break;
            };
            if !crosses(side, limit_price, best_price) {
                break;
            }

            let (filled_order_id, remove_level);
            {
                let queue = self
                    .opposite_levels_mut(side)
                    .get_mut(&best_price)
                    .expect("best price must have a queue");
                let maker = queue
                    .front_mut()
                    .expect("best price queue must not be empty");
                let fill = (*remaining).min(maker.quantity);
                maker.quantity -= fill;
                *remaining -= fill;

                trades.push(Trade {
                    maker_order_id: maker.order_id,
                    taker_order_id,
                    price: best_price,
                    quantity: fill,
                });

                filled_order_id = if maker.quantity == 0 {
                    let filled = queue.pop_front().expect("front maker exists");
                    Some(filled.order_id)
                } else {
                    None
                };
                remove_level = queue.is_empty();
            }

            if let Some(order_id) = filled_order_id {
                self.order_index.remove(&order_id);
            }
            if remove_level {
                self.opposite_levels_mut(side).remove(&best_price);
            }
        }

        trades
    }

    pub(crate) fn rest_order(&mut self, order: Order) {
        self.order_index
            .insert(order.order_id, (order.side, order.price));
        self.levels_mut(order.side)
            .entry(order.price)
            .or_default()
            .push_back(order);
    }

    pub(crate) fn best_opposite_price(&self, side: Side) -> Option<Price> {
        match side {
            Side::Bid => self.best_ask(),
            Side::Ask => self.best_bid(),
        }
    }

    pub(crate) fn levels(&self, side: Side) -> &BTreeMap<Price, VecDeque<Order>> {
        match side {
            Side::Bid => &self.bids,
            Side::Ask => &self.asks,
        }
    }

    pub(crate) fn levels_mut(&mut self, side: Side) -> &mut BTreeMap<Price, VecDeque<Order>> {
        match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        }
    }

    pub(crate) fn opposite_levels_mut(
        &mut self,
        side: Side,
    ) -> &mut BTreeMap<Price, VecDeque<Order>> {
        match side {
            Side::Bid => &mut self.asks,
            Side::Ask => &mut self.bids,
        }
    }
}
