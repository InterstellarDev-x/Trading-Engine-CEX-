use std::{clone, collections::HashMap};

use rust_decimal::Decimal;

use crate::matching_engine::orderbook::{self, Order, Orderbook};


// BTCUSD

// BTC => BASE
// USD => QUOTE

// quote is amount you gonna sell in return of base


#[derive(PartialEq, Eq , Hash , Debug  ,Clone)]
pub struct TradingPair {
    base : String,
    quote : String
}





impl  TradingPair {
    pub fn new(base : String , quote : String) -> TradingPair {
        TradingPair { 
            base,
            quote
         }
    }

    pub fn to_string(self) -> String {
        format!("{}_{}", self.base , self.quote)
    }
}

#[derive(Debug)]
pub struct MatchingEngine {
    orderbooks : HashMap<TradingPair , Orderbook>
}


impl MatchingEngine {
    pub fn new() -> MatchingEngine {
        MatchingEngine { orderbooks: HashMap::new() }
    }

    pub fn  add_new_market(&mut self , pair : TradingPair) {
        self.orderbooks.insert(pair.clone() , Orderbook::new());
        println!("adding new market for {:?}", pair.to_string());
    }

    pub fn place_limit_order(&mut self, pair : TradingPair , price : Decimal , order : Order) -> Result<() , String> {
        match self.orderbooks.get_mut(&pair) {
            Some(orderbook) => {
                orderbook.add_orders(price, order);
                Ok(())
            }

            None => {
                Err(format!("the orderbook for giving trading pair ({}) does not exist", pair.to_string() ))
            }
        }
    }
}


#[cfg(test)]
pub mod tests {
    

use crate::matching_engine::orderbook::{BidOrAsk, Limit};

use super::*;
  use rust_decimal::dec;

    #[test]
  

    fn limit_order_fill(){
        let price = Decimal::new(1000 , 0);
        let p = dec!(100.00);
        let mut limit = Limit::new(price);
        let buy_order = Order::new(BidOrAsk::Bid, 100.0);

        limit.add_order(buy_order);

        let mut market_sell_order = Order::new(BidOrAsk::Ask, 99.0);

        limit.fill_order(&mut market_sell_order);

        assert_eq!(market_sell_order.is_filled(), true);
    }



      #[test]

    fn total_volumes(){
        let price = Decimal::new(1000 , 0);

        let mut limit = Limit::new(price);
        let buy_order_a = Order::new(BidOrAsk::Bid, 100.0);
        let buy_order_b = Order::new(BidOrAsk::Bid, 100.0);
        let buy_order_c = Order::new(BidOrAsk::Bid, 100.0);


        limit.add_order(buy_order_a);
        limit.add_order(buy_order_b);
        limit.add_order(buy_order_c);


        assert_eq!(limit.total_volume(), 300.0);
    }

}