mod matching_engine;
use crate::matching_engine::{engine::{MatchingEngine, TradingPair}, orderbook::{BidOrAsk, Order, Orderbook}};
use rust_decimal::dec;

fn main() {
    // let buy_order_from_bob = Order::new(BidOrAsk::Bid, 5.5);
    // let buy_order_from_alice = Order::new(BidOrAsk::Bid, 3.5);
    // let mut orderbook = Orderbook::new();

    // orderbook.add_orders(4.4, buy_order_from_bob);
    // orderbook.add_orders(4.4, buy_order_from_alice);

    // let sell_order = Order::new(BidOrAsk::Ask, 6.5);
    // orderbook.add_orders(20.0, sell_order);

    let mut  engine = MatchingEngine::new();

    let new_market = TradingPair::new("USD".to_string(), "SOL".to_string());

    engine.add_new_market(new_market.clone());

    let buy_order = Order::new(BidOrAsk::Bid, 5.5);

    
    
    
    engine.place_limit_order(new_market, dec!(3.72), buy_order ).unwrap();


    print!("{:?}", engine);
}
