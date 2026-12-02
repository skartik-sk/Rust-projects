use crate::*;

#[test]
fn limit_orders_match_by_price_time_priority() {
    let mut book = OrderBook::default();
    let ask1 = book.place_limit(Side::Ask, 100, 5).unwrap();
    let ask2 = book.place_limit(Side::Ask, 100, 7).unwrap();

    let outcome = book.place_limit(Side::Bid, 101, 10).unwrap();

    assert_eq!(
        outcome.trades,
        vec![
            Trade {
                maker_order_id: ask1.order_id,
                taker_order_id: outcome.order_id,
                price: 100,
                quantity: 5
            },
            Trade {
                maker_order_id: ask2.order_id,
                taker_order_id: outcome.order_id,
                price: 100,
                quantity: 5
            },
        ]
    );
    assert_eq!(book.open_quantity(ask2.order_id), Some(2));
    assert!(book.is_not_crossed());
}

#[test]
fn market_order_partially_fills_without_resting() {
    let mut book = OrderBook::default();
    let ask = book.place_limit(Side::Ask, 50, 4).unwrap();

    let outcome = book.place_market(Side::Bid, 10).unwrap();

    assert_eq!(outcome.remaining, 6);
    assert_eq!(
        outcome.trades,
        vec![Trade {
            maker_order_id: ask.order_id,
            taker_order_id: outcome.order_id,
            price: 50,
            quantity: 4
        }]
    );
    assert_eq!(book.open_quantity(outcome.order_id), None);
    assert!(book.is_empty());
}

#[test]
fn cancel_removes_resting_order() {
    let mut book = OrderBook::default();
    let order = book.place_limit(Side::Bid, 10, 8).unwrap();

    assert_eq!(
        book.cancel(order.order_id),
        Some(Order {
            order_id: order.order_id,
            side: Side::Bid,
            price: 10,
            quantity: 8
        })
    );
    assert_eq!(book.cancel(order.order_id), None);
    assert!(book.is_empty());
}

#[test]
fn crossed_book_invariant_holds_after_matching() {
    let mut book = OrderBook::default();
    book.place_limit(Side::Bid, 100, 4).unwrap();
    book.place_limit(Side::Ask, 99, 2).unwrap();

    assert!(book.is_not_crossed());
    assert_eq!(book.best_bid(), Some(100));
    assert_eq!(book.best_ask(), None);
}
