mod matching_engine;
use crate::matching_engine::orderbook::{BidOrAsk, Order, Orderbook};







fn main() {



    let buy_order_from_bob = Order::new(BidOrAsk::Bid, 5.5 );
    let buy_order_from_alice = Order::new(BidOrAsk::Bid, 3.5 );
    let mut orderbook  = Orderbook::new();

    orderbook.add_orders(4.4, buy_order_from_bob );
    orderbook.add_orders(4.4, buy_order_from_alice );

    let sell_order = Order::new(BidOrAsk::Ask, 6.5);
    orderbook.add_orders(20.0, sell_order);


    print!("{:?}" , orderbook);



   
}
