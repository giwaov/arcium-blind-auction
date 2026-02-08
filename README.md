# Blind Auction - Arcium RTG Submission

**Author:** giwaov  
**Bounty:** Dev Bounty: Blind Auctions  
**Repository:** https://github.com/giwaov/blind-auction

## Overview

A privacy-preserving sealed-bid auction system built on Solana using Arcium's Multi-Party Computation (MPC) network. Bidders submit encrypted bids that are compared securely - no one, not even the auction operator, can see bid amounts until the auction closes.

## Features

### Core Functionality
- **Sealed Bids**: All bid amounts are encrypted using Arcium's MPC
- **Secure Comparison**: Bids are compared without revealing values
- **Winner-Only Reveal**: Only the winning bid is decrypted at auction close
- **On-Chain Transparency**: Auction metadata and bid events are on-chain

### Auction Types
1. **Standard Auction**: Highest bid wins, pays their bid amount
2. **Vickrey Auction**: Highest bid wins, pays second-highest price

## Architecture

```
┌─────────────────────┐     ┌─────────────────────┐
│   Solana Program    │────▶│   Arcium MPC        │
│   (blind_auction)   │◀────│   (encrypted-ixs)   │
└─────────────────────┘     └─────────────────────┘
         │                           │
         ▼                           ▼
┌─────────────────────┐     ┌─────────────────────┐
│  On-Chain State     │     │  Encrypted State    │
│  - Auction metadata │     │  - Highest bid      │
│  - End time         │     │  - Highest bidder   │
│  - Finalized flag   │     │  - Bid count        │
└─────────────────────┘     └─────────────────────┘
```

## Privacy Guarantees

1. **Bid Privacy**: Individual bid amounts are never revealed
2. **Bidder Privacy**: Only winning bidder is revealed
3. **Collusion Resistance**: Even auction operator can't see bids
4. **Timing Attack Protection**: All bids processed identically

## Technical Implementation

### Encrypted Instructions (`encrypted-ixs/src/lib.rs`)

- `init_auction`: Creates encrypted auction state
- `place_bid`: Securely compares new bid with current highest
- `close_auction`: Reveals winner and winning amount

### Solana Program (`programs/blind_auction/src/lib.rs`)

- Manages auction lifecycle on Solana
- Queues computations to Arcium MPC network
- Handles callbacks with verified computation outputs

## Getting Started

### Prerequisites
- Rust 1.93+
- Solana CLI 2.3+
- Anchor 0.32.1
- Arcium CLI 0.8.0
- Docker (for local MPC testing)

### Build

```bash
arcium build
```

### Test (Local)

```bash
arcium test
```

### Deploy (Devnet)

```bash
arcium deploy --network devnet
```

## Use Cases

- **NFT Auctions**: Fair price discovery without front-running
- **Treasury Auctions**: Government bond sales with sealed bids
- **Procurement**: Corporate bidding without price manipulation
- **Real Estate**: Property auctions with bid confidentiality
- **Art Market**: High-value art sales with sealed bidding

## Security Considerations

- MPC network requires threshold of honest nodes
- Time-based auction close prevents indefinite bidding
- On-chain verification of MPC computation outputs
- No single point of failure for bid confidentiality

## License

MIT

## Acknowledgments

Built for [Arcium RTG](https://rtg.arcium.com/) - The Road To Genesis developer program.
