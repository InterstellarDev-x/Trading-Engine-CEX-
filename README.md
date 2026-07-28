# Trading Engine (CEX)

A from-scratch central-exchange matching engine: a Rust core implementing a
price-time-priority order book, plus an Express/TypeScript HTTP layer meant
to sit in front of it.

## Layout

- **`engine/`** (Rust) — the actual matching logic.
  - `Orderbook` holds bids and asks as `Decimal`-keyed price levels (`Limit`s), each a FIFO queue of `Order`s.
  - `ask_limits()` / `bid_limits()` return levels sorted by price (cheapest asks first, highest bids first) — the core of price-time priority.
  - `fill_market_order()` walks the opposite side's sorted levels and fills against resting orders until the incoming order is filled or the book is exhausted.
  - `MatchingEngine` wraps one `Orderbook` per `TradingPair` (e.g. `USD_SOL`) and exposes `place_limit_order`.
  - Two unit tests cover partial fills and per-level volume aggregation.
- **`http-backend/`** (Express + TypeScript) — signup/signin (bcrypt + JWT) is implemented; the `/order` route exists but isn't wired to the Rust engine yet.

## Running the engine

```bash
cd engine
cargo run      # runs the demo in main.rs: opens a USD/SOL market and places one order
cargo test     # the two matching-logic tests
```

## Running the HTTP backend

```bash
cd http-backend
bun install
bun run index.ts
```

## Status

The order-matching core (price-sorted book, market-order fills, partial
fills) works and is unit-tested. What's not done yet: limit orders don't
currently match against the resting opposite side automatically, filled
orders aren't removed from the book, and the HTTP layer isn't connected to
the engine — right now they're two separate processes. See the sibling
`OrderBook` repo for a second, Prisma/Postgres-backed attempt at the same
problem from the HTTP side.
