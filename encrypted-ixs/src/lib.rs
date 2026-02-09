// Blind Auction - Encrypted Instructions
// Arcium RTG Submission
// Author: giwaov
//
// This module contains the encrypted computation logic for a sealed-bid auction.
// Bids are submitted encrypted and only the winner is revealed at auction close.

use arcis::*;

#[encrypted]
mod circuits {
    use arcis::*;

    /// Encrypted bid data
    #[derive(Clone, Copy)]
    pub struct EncryptedBid {
        /// Bidder unique identifier (hash of pubkey)
        pub bidder_id: u64,
        /// Bid amount in lamports
        pub amount: u64,
    }

    /// Auction state (encrypted)
    #[derive(Clone, Copy)]
    pub struct AuctionState {
        /// Current highest bid amount
        pub highest_bid: u64,
        /// Current highest bidder ID
        pub highest_bidder: u64,
        /// Number of bids received
        pub bid_count: u32,
        /// Whether auction is still open
        pub is_open: u8,
    }

    /// Result of placing a bid
    #[derive(Clone, Copy)]
    pub struct BidResult {
        /// Whether this bid is currently winning
        pub is_winning: u8,
        /// Total bids so far
        pub total_bids: u32,
    }

    /// Final auction result (revealed at close)
    #[derive(Clone, Copy)]
    pub struct AuctionResult {
        /// Winning bidder ID
        pub winner_id: u64,
        /// Winning bid amount
        pub winning_amount: u64,
        /// Total number of bids
        pub total_bids: u32,
    }

    /// Initialize a new auction
    #[instruction]
    pub fn init_auction() -> AuctionState {
        AuctionState {
            highest_bid: 0,
            highest_bidder: 0,
            bid_count: 0,
            is_open: 1,
        }
    }

    /// Place an encrypted bid
    #[instruction]
    pub fn place_bid(
        current_state: AuctionState,
        bid_amount: u64,
        bidder_id: u64,
    ) -> (AuctionState, BidResult) {
        let auction_open = current_state.is_open == 1;
        let is_higher = bid_amount > current_state.highest_bid;
        let should_update = auction_open & is_higher;

        let new_highest_bid = if should_update {
            bid_amount
        } else {
            current_state.highest_bid
        };

        let new_highest_bidder = if should_update {
            bidder_id
        } else {
            current_state.highest_bidder
        };

        let new_bid_count = if auction_open {
            current_state.bid_count + 1
        } else {
            current_state.bid_count
        };

        let updated_state = AuctionState {
            highest_bid: new_highest_bid,
            highest_bidder: new_highest_bidder,
            bid_count: new_bid_count,
            is_open: current_state.is_open,
        };

        let is_winning_val: u8 = if should_update { 1 } else { 0 };
        let result = BidResult {
            is_winning: is_winning_val,
            total_bids: new_bid_count,
        };

        (updated_state, result)
    }

    /// Close the auction and reveal winner
    #[instruction]
    pub fn close_auction(current_state: AuctionState) -> AuctionResult {
        AuctionResult {
            winner_id: current_state.highest_bidder,
            winning_amount: current_state.highest_bid,
            total_bids: current_state.bid_count,
        }
    }

    /// Vickrey auction state - tracks second highest bid
    #[derive(Clone, Copy)]
    pub struct VickreyState {
        pub highest_bid: u64,
        pub highest_bidder: u64,
        pub second_bid: u64,
        pub bid_count: u32,
        pub is_open: u8,
    }

    /// Vickrey auction result
    #[derive(Clone, Copy)]
    pub struct VickreyResult {
        pub winner_id: u64,
        pub price_to_pay: u64,
        pub total_bids: u32,
    }

    /// Initialize Vickrey auction
    #[instruction]
    pub fn init_vickrey_auction() -> VickreyState {
        VickreyState {
            highest_bid: 0,
            highest_bidder: 0,
            second_bid: 0,
            bid_count: 0,
            is_open: 1,
        }
    }

    /// Place bid in Vickrey auction
    #[instruction]
    pub fn place_vickrey_bid(
        current_state: VickreyState,
        bid_amount: u64,
        bidder_id: u64,
    ) -> (VickreyState, BidResult) {
        let auction_open = current_state.is_open == 1;
        let is_highest = bid_amount > current_state.highest_bid;
        let is_second = !is_highest & (bid_amount > current_state.second_bid);
        let update_highest = auction_open & is_highest;
        let update_second = auction_open & is_second;

        let new_highest_bid = if update_highest {
            bid_amount
        } else {
            current_state.highest_bid
        };

        let new_highest_bidder = if update_highest {
            bidder_id
        } else {
            current_state.highest_bidder
        };

        let new_second_bid = if update_highest {
            current_state.highest_bid
        } else if update_second {
            bid_amount
        } else {
            current_state.second_bid
        };

        let new_bid_count = if auction_open {
            current_state.bid_count + 1
        } else {
            current_state.bid_count
        };

        let updated_state = VickreyState {
            highest_bid: new_highest_bid,
            highest_bidder: new_highest_bidder,
            second_bid: new_second_bid,
            bid_count: new_bid_count,
            is_open: current_state.is_open,
        };

        let is_winning_val: u8 = if update_highest { 1 } else { 0 };
        let result = BidResult {
            is_winning: is_winning_val,
            total_bids: new_bid_count,
        };

        (updated_state, result)
    }

    /// Close Vickrey auction - winner pays second price
    #[instruction]
    pub fn close_vickrey_auction(current_state: VickreyState) -> VickreyResult {
        VickreyResult {
            winner_id: current_state.highest_bidder,
            price_to_pay: current_state.second_bid,
            total_bids: current_state.bid_count,
        }
    }
}
